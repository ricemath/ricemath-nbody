# The functions of the C library that the package got late: tiled and tree forces, Henon units,
# physical units and the hybrid integrators. The reference files are read in place from tests/data.

data_file <- function(name) {
  for (d in c("../../../tests/data", "../../tests/data", "tests/data")) {
    p <- file.path(d, name)
    if (file.exists(p)) return(p)
  }
  skip(paste("reference file not found:", name))
}

table_of <- function(name) {
  lines <- readLines(data_file(name))
  lines <- lines[!startsWith(lines, "#")]
  rows <- lapply(strsplit(lines, "\t", fixed = TRUE), as.numeric)
  width <- max(lengths(rows))
  do.call(rbind, lapply(rows, function(r) c(r, rep(NA_real_, width - length(r)))))
}

rel <- function(a, b) sqrt(sum((a - b)^2)) / sqrt(sum(b^2))

test_that("tiled forces match the reference field for every tile", {
  t <- table_of("tree.tsv")
  mu <- t[, 1]; pos <- t[, 2:4]; ref <- t[, 5:7]
  for (tile in c(1, 5, 16, 48, 1000)) {
    got <- matrix(nbody_accelerations_tiled_nhp07(mu, pos, 0.05, tile), ncol = 3, byrow = TRUE)
    expect_lt(max(sapply(seq_len(nrow(ref)), function(i) rel(got[i, ], ref[i, ]))), 1e-12)
  }
})

test_that("tiled forces reject a tile of zero", {
  err <- tryCatch(nbody_accelerations_tiled_nhp07(c(1, 1), c(0, 0, 0, 1, 0, 0), 0, 0),
                  nbody_error = function(e) e)
  expect_s3_class(err, "nbody_invalid_input")
})

test_that("tree forces match the reference within the monopole error", {
  t <- table_of("tree.tsv")
  mu <- t[, 1]; pos <- t[, 2:4]; ref <- t[, 5:7]
  worst <- function(theta) {
    got <- matrix(nbody_accelerations_tree_bh86(mu, pos, 0.05, theta), ncol = 3, byrow = TRUE)
    max(sapply(seq_len(nrow(ref)), function(i) rel(got[i, ], ref[i, ])))
  }
  expect_lt(worst(0), 1e-12)
  expect_lt(worst(0.3), 1e-2)
})

test_that("tree forces reject a negative softening", {
  err <- tryCatch(nbody_accelerations_tree_bh86(1, c(0, 0, 0), -1, 0.5),
                  nbody_error = function(e) e)
  expect_s3_class(err, "nbody_invalid_input")
  expect_equal(err$field, "softening")
})

test_that("Henon units, to_physical and from_physical match the reference", {
  t <- table_of("units.tsv")
  body <- t[-nrow(t), ]
  unit <- t[nrow(t), 1:3]  # mass, length, time
  mu <- body[, 1]; pos <- body[, 2:4]; vel <- body[, 5:7]
  res <- nbody_to_henon_hm86(mu, pos, vel)
  expect_equal(res$units$mass, unit[1], tolerance = 1e-12)
  expect_equal(res$units$length, unit[2], tolerance = 1e-12)
  expect_equal(res$units$time, unit[3], tolerance = 1e-12)
  expect_equal(res$mu, body[, 8], tolerance = 1e-12)
  expect_equal(res$pos, as.vector(t(body[, 9:11])), tolerance = 1e-12)
  expect_equal(res$vel, as.vector(t(body[, 12:14])), tolerance = 1e-12)
  # Back to caller units, then to system units again.
  u <- res$units
  phys <- nbody_to_physical(u$length, u$mass, u$time, res$pos, res$vel)
  expect_equal(phys$pos[1:3], res$pos[1:3] * u$length, tolerance = 1e-14)
  back <- nbody_from_physical(u$length, u$mass, u$time, phys$pos, phys$vel)
  expect_equal(back$pos, res$pos, tolerance = 1e-13)
  expect_equal(back$vel, res$vel, tolerance = 1e-13)
})

test_that("henon_units_hm86 gives the time of the definition", {
  u <- nbody_henon_units_hm86(2e30, 1.5e11, 6.6743e-11)
  expect_equal(u$time, sqrt(1.5e11^3 / (6.6743e-11 * 2e30)), tolerance = 1e-14)
  expect_identical(c(u$length, u$mass), c(1.5e11, 2e30))
  expect_equal(nbody_henon_units_hm86(1, 4, 1)$time, 8)
})

test_that("unit functions reject invalid input", {
  err <- tryCatch(nbody_henon_units_hm86(0, 1, 1), nbody_error = function(e) e)
  expect_equal(err$field, "total_mass")
  err <- tryCatch(nbody_to_physical(0, 1, 1, c(0, 0, 0), c(0, 0, 0)), nbody_error = function(e) e)
  expect_s3_class(err, "nbody_invalid_input")
  err <- tryCatch(nbody_from_physical(1, -1, 1, c(0, 0, 0), c(0, 0, 0)), nbody_error = function(e) e)
  expect_s3_class(err, "nbody_invalid_input")
  err <- tryCatch(nbody_to_henon_hm86(c(0, 0), c(-1, 0, 0, 1, 0, 0), numeric(6)),
                  nbody_error = function(e) e)
  expect_equal(err$field, "mu")
})

hybrid_case <- function() {
  t <- table_of("hybrid.tsv")
  list(mu = t[, 2], pos = as.vector(t(cbind(t[, 3:4], 0))), vel = as.vector(t(cbind(t[, 5:6], 0))),
       want = t[, 7:10])
}

hybrid_error <- function(f, steps, ...) {
  h <- hybrid_case()
  r <- f(h$mu, h$pos, h$vel, rep(0.08, length(h$mu)), 6 / steps, steps, ...)
  p <- matrix(r$pos, ncol = 3, byrow = TRUE); v <- matrix(r$vel, ncol = 3, byrow = TRUE)
  max(abs(cbind(p[, 1:2], v[, 1:2]) - h$want))
}

test_that("the hybrid integrators match the reference of the encounter", {
  c99 <- hybrid_error(nbody_hybrid_c99, 60, 8)
  dll <- hybrid_error(nbody_hybrid_dll98, 60, 4, 3, 0.5)
  expect_lt(c99, 5e-5)
  expect_lt(dll, 5e-5)
  expect_lt(hybrid_error(nbody_hybrid_c99, 240, 8), 3e-6)
  expect_lt(hybrid_error(nbody_hybrid_dll98, 240, 4, 3, 0.5), 3e-6)
})

test_that("the hybrid integrators reject invalid input and keep the state for no steps", {
  mu <- c(1, 1e-5); pos <- c(0, 0, 0, 1, 0, 0); vel <- c(0, 0, 0, 0, 1, 0)
  err <- tryCatch(nbody_hybrid_c99(mu, pos, vel, c(0, 0), 0.1, 1, 8), nbody_error = function(e) e)
  expect_s3_class(err, "nbody_invalid_input")
  err <- tryCatch(nbody_hybrid_c99(mu, pos, vel, c(0.1, 0.1), NaN, 1, 8),
                  nbody_error = function(e) e)
  expect_equal(err$field, "dt")
  same <- nbody_hybrid_dll98(mu, pos, vel, c(0.1, 0.1), 0.1, 0)
  expect_identical(same$pos, pos)
})
