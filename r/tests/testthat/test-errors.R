# Input that the C library rejects gives an R error that the caller can catch; R keeps running.

mu <- c(2, 1)
pos <- c(0, 0, 0, 1, 0, 0)
vel <- c(0, 0, 0, 0, 1, 0)

test_that("a list of the wrong length is an error and not a stop of the process", {
  err <- tryCatch(nbody_energy(mu, pos[1:5], vel), error = function(e) e)
  expect_s3_class(err, "nbody_error")
  expect_s3_class(err, "error")
  expect_true(nzchar(conditionMessage(err)))
  expect_true(err$status != 0L)
})

test_that("a number that is not finite is an error", {
  expect_error(nbody_energy(mu, c(NaN, 0, 0, 1, 0, 0), vel), class = "nbody_error")
  expect_error(nbody_accelerations(mu, pos, softening = Inf), class = "nbody_error")
})

test_that("a vector of the wrong size for a fixed size function is an error", {
  expect_error(nbody_add(c(1, 2), c(1, 2, 3)), class = "nbody_error")
  expect_error(nbody_hill_radius(1, 0, 1), "unused argument|argument")
})

test_that("an unknown name and a text input are errors", {
  expect_error(ricemathnbody:::.nb("no_such_function", 1), class = "nbody_error")
  expect_error(nbody_norm("a"), class = "nbody_error")
})

test_that("a call after an error still works", {
  try(nbody_energy(mu, pos[1:4], vel), silent = TRUE)
  expect_equal(nbody_norm(c(3, 4, 0)), 5)
  expect_equal(nbody_dot(c(1, 2, 3), c(4, 5, 6)), 32)
  expect_equal(nbody_cross(c(1, 0, 0), c(0, 1, 0)), c(0, 0, 1))
  expect_type(nbody_version(), "character")
})

test_that("a pair that never touches gives NA", {
  t <- nbody_linear_collision_time(c(0, 0, 0), c(0, 0, 0), c(10, 0, 0), c(0, 1, 0), 1, 5)
  expect_true(is.na(t))
})

test_that("a step count that is not a whole number from 0 up is an error", {
  for (steps in list(-1, 1.5, NaN, 2^32)) {
    expect_error(nbody_leapfrog_kdk(mu, pos, vel, dt = 0.01, steps = steps), class = "nbody_error")
  }
})

test_that("closest_pair numbers the bodies from 1", {
  near <- nbody_closest_pair(c(0, 0, 0, 5, 0, 0, 6, 0, 0))
  expect_equal(c(near$i, near$j, near$distance), c(2, 3, 1))
})

test_that("an integrator returns the new state", {
  out <- nbody_leapfrog_kdk(mu, pos, vel, dt = 0.01, steps = 10L)
  expect_named(out, c("pos", "vel", "acc"))
  expect_length(out$pos, 6L)
})
