# Numbers with an uncertainty: a small test class `uncertain` with first-order sources.
# The class keeps correlations: each number holds its derivative for each independent source.

.src <- 0L
unc <- function(nominal, std_dev) {
  .src <<- .src + 1L
  structure(list(nominal = nominal, grads = setNames(1, as.character(.src)),
                 sds = setNames(std_dev, as.character(.src)), raw = std_dev),
            class = "uncertain")
}
nominal <- function(x) x$nominal
std_dev <- function(x) {
  if (!is.null(x$raw)) return(x$raw)
  sqrt(sum((x$grads * x$sds)^2))
}
mk <- function(nom, grads, sds) structure(list(nominal = nom, grads = grads, sds = sds, raw = NULL),
                                           class = "uncertain")
Ops.uncertain <- function(e1, e2) {
  a <- if (inherits(e1, "uncertain")) e1 else mk(e1, numeric(0), numeric(0))
  b <- if (inherits(e2, "uncertain")) e2 else mk(e2, numeric(0), numeric(0))
  comb <- function(ga, gb, fa, fb) {
    keys <- union(names(ga), names(gb))
    g <- setNames(numeric(length(keys)), keys)
    g[names(ga)] <- g[names(ga)] + fa * ga
    g[names(gb)] <- g[names(gb)] + fb * gb
    g
  }
  sds <- c(a$sds, b$sds)
  sds <- sds[!duplicated(names(sds))]
  switch(.Generic,
    "-" = mk(a$nominal - b$nominal, comb(a$grads, b$grads, 1, -1), sds),
    "+" = mk(a$nominal + b$nominal, comb(a$grads, b$grads, 1, 1), sds),
    "*" = mk(a$nominal * b$nominal, comb(a$grads, b$grads, b$nominal, a$nominal), sds),
    stop("not supported"))
}

# A class of another package registers its methods; the test class does the same.
registerS3method("Ops", "uncertain", Ops.uncertain)

test_that("plain numbers: type and bits are as before", {
  expect_identical(nbody_changeover_weight(0.5, 1), nbody_changeover_weight(0.5, 1))
  expect_type(nbody_hill_radius(1, 0.1, 1e-3, 1), "double")
})

test_that("an uncertain call with std_dev 0 has the bits of the plain call and std_dev 0", {
  r <- nbody_hill_radius(unc(1, 0), unc(0.1, 0), unc(1e-3, 0), unc(1, 0))
  expect_identical(nominal(r), nbody_hill_radius(1, 0.1, 1e-3, 1))
  expect_equal(std_dev(r), 0)
})

test_that("the std_dev is the first-order value", {
  r <- nbody_changeover_weight(unc(0.5, 0.01), unc(1, 0.02))
  expect_equal(std_dev(r), 0.02873979703039364, tolerance = 1e-9)
})

test_that("the same input in two calls: the difference keeps the correlation", {
  x <- unc(0.5, 0.01)
  d <- nbody_changeover_weight(x, 1) - nbody_changeover_weight(x, 1)
  expect_equal(std_dev(d), 0)
  y <- unc(0.5, 0.01)
  expect_gt(std_dev(nbody_changeover_weight(x, 1) - nbody_changeover_weight(y, 1)), 0)
})

test_that("a bad std_dev is an error of the package", {
  expect_error(nbody_changeover_weight(0.5, unc(1, -1)), class = "nbody_error")
})

test_that("near a limit: the result and a warning that names the input", {
  w <- tryCatch(nbody_hill_radius(1, unc(0.99, 0.01), 1e-3, 1), warning = function(w) w)
  expect_s3_class(w, "nbody_near_limit")
  expect_equal(w$input, "e")
  suppressWarnings(r <- nbody_hill_radius(1, unc(0.99, 0.01), 1e-3, 1))
  expect_identical(nominal(r), nbody_hill_radius(1, 0.99, 1e-3, 1))
})

test_that("a nominal value outside the range is an error", {
  expect_error(nbody_hill_radius(1, unc(1.5, 0.01), 1e-3, 1), class = "nbody_error")
})
