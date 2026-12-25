# Replays every float64 row of the repository fixtures through the R package.
# RICEMATH_NBODY_RESULTS names the results file of the C library for those rows
# (one tab separated line per row: R, type, function, case, arguments, results, status, detail).

hex_to_num <- function(s) {
  if (s == "-") return(numeric(0))
  h <- strsplit(s, ",", fixed = TRUE)[[1L]]
  vapply(h, function(x) {
    b <- as.raw(strtoi(substring(x, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
    readBin(rev(b), "double")
  }, numeric(1), USE.NAMES = FALSE)
}

bits <- function(x) {
  vapply(x, function(v) {
    if (is.na(v)) return("nan")
    paste(sprintf("%02x", rev(as.integer(writeBin(v, raw())))), collapse = "")
  }, character(1), USE.NAMES = FALSE)
}

# Layout of the argument list of a row: number of scalars before the lists, the lists used
# (m mu, p pos, v vel), and the number of work lists after them.
LAYOUT <- list(
  accelerations = list(1, "mp", 0), energy = list(1, "mpv", 0), virial_ratio = list(1, "mpv", 0),
  leapfrog_kdk = list(3, "mpv", 1), leapfrog_dkd = list(3, "mpv", 1), yoshida4 = list(3, "mpv", 1),
  yoshida6 = list(3, "mpv", 1), triple_jump6 = list(3, "mpv", 1), triple_jump8 = list(3, "mpv", 1),
  suzuki4 = list(3, "mpv", 1), suzuki6 = list(3, "mpv", 1),
  leapfrog_kdk_compensated = list(3, "mpv", 3), wisdom_holman = list(2, "mpv", 3),
  angular_momentum = list(0, "mpv", 0), center_of_mass = list(0, "mpv", 0),
  to_center_of_mass_frame = list(0, "mpv", 0), to_jacobi = list(0, "mpv", 0),
  from_jacobi = list(0, "mpv", 0), moment_of_inertia_rate = list(0, "mpv", 0),
  min_pair_period = list(0, "mpv", 0), momentum = list(0, "mv", 0),
  min_free_fall_time = list(0, "mp", 0), moment_of_inertia = list(0, "mp", 0),
  inertia_tensor = list(0, "mp", 0), min_crossing_time = list(0, "pv", 0),
  closest_pair = list(0, "p", 0)
)

# The argument list of the C function (in the order of the C header) from a row.
c_args <- function(f, a) {
  direct <- c("hill_radius", "linear_closest_approach", "linear_collision_time",
              "changeover_weight", "changeover_weight_derivative", "mutual_hill_radius",
              "pair_semi_major_axis", "pair_eccentricity", "add", "sub", "cross", "dot",
              "norm", "scale")
  as_list <- function(v, sizes) {
    ends <- cumsum(sizes)
    Map(function(s, e) v[s:e], ends - sizes + 1, ends)
  }
  if (f %in% direct) {
    sizes <- switch(f, hill_radius = rep(1, 4), mutual_hill_radius = rep(1, 5),
      changeover_weight = , changeover_weight_derivative = c(1, 1),
      linear_closest_approach = c(3, 3, 3, 3, 1), linear_collision_time = c(3, 3, 3, 3, 1, 1),
      pair_semi_major_axis = , pair_eccentricity = c(1, 3, 3),
      add = , sub = , cross = , dot = c(3, 3), norm = 3, scale = c(1, 3))
    return(as_list(a, sizes))
  }
  if (f == "merge_pair") return(as_list(a[1:14], c(1, 3, 3, 1, 3, 3)))
  if (f == "kepler_drift") return(list(a[1], a[3:5], a[6:8], a[2]))
  if (f %in% c("kick", "drift")) return(list(a[3:5], a[6:8], a[2]))
  lay <- LAYOUT[[f]]
  n <- a[1L]
  scalars <- a[seq_len(lay[[1L]]) + 1L]
  pos <- 1L + lay[[1L]]
  lists <- list()
  for (ch in strsplit(lay[[2L]], "")[[1L]]) {
    len <- if (ch == "m") n else 3 * n
    lists[[ch]] <- a[pos + seq_len(len)]
    pos <- pos + len
  }
  work <- lapply(seq_len(lay[[3L]]), function(k) a[pos + (k - 1L) * 3 * n + seq_len(3 * n)])
  c(unname(lists), work, as.list(scalars))
}

# The scalars of the integrators are softening, dt, steps in the row; the C order is the same.
# wisdom_holman has dt and steps; the work lists come before them in the C order, as built above.

results_path <- Sys.getenv("RICEMATH_NBODY_RESULTS", unset = "")

test_that("every float64 fixture row gives the result of the C library", {
  skip_if(results_path == "", "RICEMATH_NBODY_RESULTS is not set")
  rows <- strsplit(readLines(results_path), "\t", fixed = TRUE)
  rows <- Filter(function(r) r[1L] == "R" && r[2L] == "f64", rows)
  expect_gt(length(rows), 1000L)
  differences <- character(0)
  called <- character(0)
  for (r in rows) {
    f <- r[3L]
    a <- hex_to_num(r[5L])
    expected <- hex_to_num(r[6L])
    status <- as.integer(r[7L])
    res <- do.call(ricemathnbody:::.nb_raw, c(list(f), c_args(f, a)))
    called <- union(called, f)
    got <- res$values
    if (f == "linear_collision_time" && status == 0L) {
      got <- if (got[1L] == 1) got[2L] else numeric(0)
    }
    ok <- if (status == 0L) {
      res$status == 0L && identical(bits(got), bits(expected))
    } else {
      res$status != 0L && res$kind == status %% 256L
    }
    if (!ok) differences <- c(differences, paste(f, r[4L], "status", res$status, "want", status))
  }
  expect_equal(head(differences, 10L), character(0))
  expect_true(all(c("energy", "leapfrog_kdk", "wisdom_holman", "kepler_drift", "kick") %in% called))
})
