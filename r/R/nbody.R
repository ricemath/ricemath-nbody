# Functions of the package ricemathnbody. Each one calls a function of the C library.
# A list of bodies is one numeric vector: x1, y1, z1, x2, y2, z2, and so on.

#' @useDynLib ricemathnbody, .registration = TRUE
NULL

.num <- function(x) {
  if (is.matrix(x) && ncol(x) == 3L) x <- as.vector(t(x))
  if (is.integer(x) || is.logical(x)) x <- as.numeric(x)
  if (!is.numeric(x)) x <- as.numeric(NA)[0L]
  x
}

# Run one C function; the raw answer: a list with status, kind, kind_name, values, field, reason.
.nb_raw <- function(name, ...) {
  args <- lapply(list(...), .num)
  .Call(nb_run, name, args)
}

# Run one C function and turn a failure into an R error that the caller can catch.
.nb <- function(name, ...) {
  res <- .nb_raw(name, ...)
  if (res$status != 0L) {
    msg <- sprintf("%s: %s (%s)%s", name, res$kind_name, res$status,
                   if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(
      class = c(paste0("nbody_", res$kind_name), "nbody_error", "error", "condition"),
      list(message = msg, call = sys.call(-1L), status = res$status,
           kind = res$kind_name, field = res$field, reason = res$reason)
    ))
  }
  res$values
}

# Split a flat answer into pieces of the given lengths.
.split <- function(v, lens, names) {
  ends <- cumsum(lens)
  out <- Map(function(a, b) v[a:b], ends - lens + 1, ends)
  names(out) <- names
  out
}

.zeros <- function(x, acc) if (is.null(acc)) numeric(length(x)) else acc

#' Version of the C library
#' @return A character string.
#' @export
nbody_version <- function() .Call(nb_version)

#' @export
nbody_accelerations <- function(mu, pos, softening = 0) .nb("accelerations", mu, pos, softening)
#' @export
nbody_energy <- function(mu, pos, vel, softening = 0) .nb("energy", mu, pos, vel, softening)
#' @export
nbody_virial_ratio <- function(mu, pos, vel, softening = 0) .nb("virial_ratio", mu, pos, vel, softening)
#' @export
nbody_momentum <- function(mu, vel) .nb("momentum", mu, vel)
#' @export
nbody_angular_momentum <- function(mu, pos, vel) .nb("angular_momentum", mu, pos, vel)
#' @export
nbody_center_of_mass <- function(mu, pos, vel) {
  .split(.nb("center_of_mass", mu, pos, vel), c(3, 3), c("pos", "vel"))
}
#' @export
nbody_to_center_of_mass_frame <- function(mu, pos, vel) {
  .split(.nb("to_center_of_mass_frame", mu, pos, vel), c(length(pos), length(vel)), c("pos", "vel"))
}
#' @export
nbody_min_free_fall_time <- function(mu, pos) .nb("min_free_fall_time", mu, pos)
#' @export
nbody_min_crossing_time <- function(pos, vel) .nb("min_crossing_time", pos, vel)
#' @export
nbody_moment_of_inertia <- function(mu, pos) .nb("moment_of_inertia", mu, pos)
#' @export
nbody_moment_of_inertia_rate <- function(mu, pos, vel) .nb("moment_of_inertia_rate", mu, pos, vel)
#' @export
nbody_inertia_tensor <- function(mu, pos) matrix(.nb("inertia_tensor", mu, pos), 3L, 3L, byrow = TRUE)
#' @export
nbody_min_pair_period <- function(mu, pos, vel) .nb("min_pair_period", mu, pos, vel)
#' @export
nbody_hill_radius <- function(a, e, mu_body, mu_central) {
  if (.any_unc(a, e, mu_body, mu_central)) {
    return(.nb_u("hill_radius", c("a", "e", "mu_body", "mu_central"),
                 list(a, e, mu_body, mu_central), parent.frame(), sys.call()))
  }
  .nb("hill_radius", a, e, mu_body, mu_central)
}
#' @export
nbody_mutual_hill_radius <- function(a1, a2, mu1, mu2, mu_central) {
  if (.any_unc(a1, a2, mu1, mu2, mu_central)) {
    return(.nb_u("mutual_hill_radius", c("a1", "a2", "mu1", "mu2", "mu_central"),
                 list(a1, a2, mu1, mu2, mu_central), parent.frame(), sys.call()))
  }
  .nb("mutual_hill_radius", a1, a2, mu1, mu2, mu_central)
}
#' @export
nbody_changeover_weight <- function(r, r_crit) {
  if (.any_unc(r, r_crit)) {
    return(.nb_u("changeover_weight", c("r", "r_crit"), list(r, r_crit), parent.frame(), sys.call()))
  }
  .nb("changeover_weight", r, r_crit)
}
#' @export
nbody_changeover_weight_derivative <- function(r, r_crit) {
  if (.any_unc(r, r_crit)) {
    return(.nb_u("changeover_weight_derivative", c("r", "r_crit"), list(r, r_crit),
                 parent.frame(), sys.call()))
  }
  .nb("changeover_weight_derivative", r, r_crit)
}

.integrator <- function(name, mu, pos, vel, softening, dt, steps, acc) {
  v <- .nb(name, mu, pos, vel, .zeros(pos, acc), softening, dt, steps)
  .split(v, c(length(pos), length(vel), length(pos)), c("pos", "vel", "acc"))
}
#' @export
nbody_leapfrog_kdk <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("leapfrog_kdk", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_leapfrog_dkd <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("leapfrog_dkd", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_yoshida4 <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("yoshida4", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_yoshida6 <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("yoshida6", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_triple_jump6 <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("triple_jump6", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_triple_jump8 <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("triple_jump8", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_suzuki4 <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("suzuki4", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_suzuki6 <- function(mu, pos, vel, dt, steps, softening = 0, acc = NULL) {
  .integrator("suzuki6", mu, pos, vel, softening, dt, steps, acc)
}
#' @export
nbody_leapfrog_kdk_compensated <- function(mu, pos, vel, dt, steps, softening = 0,
                                           acc = NULL, pos_c = NULL, vel_c = NULL) {
  v <- .nb("leapfrog_kdk_compensated", mu, pos, vel, .zeros(pos, acc), .zeros(pos, pos_c),
           .zeros(vel, vel_c), softening, dt, steps)
  n <- length(pos)
  .split(v, c(n, length(vel), n, n, length(vel)), c("pos", "vel", "acc", "pos_c", "vel_c"))
}
#' @export
nbody_wisdom_holman <- function(mu, pos, vel, dt, steps, acc = NULL, jpos = NULL, jvel = NULL) {
  v <- .nb("wisdom_holman", mu, pos, vel, .zeros(pos, acc), .zeros(pos, jpos), .zeros(vel, jvel),
           dt, steps)
  n <- length(pos)
  .split(v, c(n, length(vel), n, n, length(vel)), c("pos", "vel", "acc", "jpos", "jvel"))
}
#' @export
nbody_to_jacobi <- function(mu, pos, vel) {
  .split(.nb("to_jacobi", mu, pos, vel), c(length(pos), length(vel)), c("pos", "vel"))
}
#' @export
nbody_from_jacobi <- function(mu, pos, vel) {
  .split(.nb("from_jacobi", mu, pos, vel), c(length(pos), length(vel)), c("pos", "vel"))
}
#' @export
nbody_closest_pair <- function(pos) {
  v <- .nb("closest_pair", pos)
  # R counts from 1; the C library counts from 0.
  list(i = v[1L] + 1, j = v[2L] + 1, distance = v[3L])
}
#' @export
nbody_linear_closest_approach <- function(r1, v1, r2, v2, dt) {
  v <- .nb("linear_closest_approach", r1, v1, r2, v2, dt)
  list(time = v[1L], distance = v[2L])
}
#' @export
nbody_linear_collision_time <- function(r1, v1, r2, v2, radius_sum, dt) {
  res <- .nb_raw("linear_collision_time", r1, v1, r2, v2, radius_sum, dt)
  if (res$kind_name == "NoValue") return(NA_real_)
  if (res$status != 0L) .nb("linear_collision_time", r1, v1, r2, v2, radius_sum, dt)
  if (res$values[1L] == 0) NA_real_ else res$values[2L]
}
#' @export
nbody_merge_pair <- function(mu1, r1, v1, mu2, r2, v2) {
  v <- .nb("merge_pair", mu1, r1, v1, mu2, r2, v2)
  list(mu = v[1L], pos = v[2:4], vel = v[5:7])
}
#' @export
nbody_pair_semi_major_axis <- function(mu_pair, dr, dv) .nb("pair_semi_major_axis", mu_pair, dr, dv)
#' @export
nbody_pair_eccentricity <- function(mu_pair, dr, dv) .nb("pair_eccentricity", mu_pair, dr, dv)
#' @export
nbody_kepler_drift <- function(gm, pos, vel, dt) {
  .split(.nb("kepler_drift", gm, pos, vel, dt), c(3, 3), c("pos", "vel"))
}
#' @export
nbody_add <- function(a, b) .nb("add", a, b)
#' @export
nbody_sub <- function(a, b) .nb("sub", a, b)
#' @export
nbody_scale <- function(s, a) .nb("scale", s, a)
#' @export
nbody_dot <- function(a, b) .nb("dot", a, b)
#' @export
nbody_cross <- function(a, b) .nb("cross", a, b)
#' @export
nbody_norm <- function(a) .nb("norm", a)
#' @export
nbody_kick <- function(vel, acc, h) .nb("kick", vel, acc, h)
#' @export
nbody_drift <- function(pos, vel, h) .nb("drift", pos, vel, h)

#' @export
nbody_accelerations_tiled_nhp07 <- function(mu, pos, softening = 0, tile = 64) {
  .nb("accelerations_tiled_nhp07", mu, pos, softening, tile)
}
#' @export
nbody_accelerations_tree_bh86 <- function(mu, pos, softening = 0, theta = 0.5) {
  .nb("accelerations_tree_bh86", mu, pos, softening, theta)
}
# The three unit sizes of a system: a list with length, mass and time.
.units <- function(v) list(length = v[1L], mass = v[2L], time = v[3L])
#' @export
nbody_henon_units_hm86 <- function(total_mass, virial_radius, g = 1) {
  .units(.nb("henon_units_hm86", total_mass, virial_radius, g))
}
#' @export
nbody_to_henon_hm86 <- function(mu, pos, vel) {
  v <- .nb("to_henon_hm86", mu, pos, vel)
  rest <- .split(v[-(1:3)], c(length(mu), length(pos), length(vel)), c("mu", "pos", "vel"))
  c(list(units = .units(v[1:3])), rest)
}
#' @export
nbody_to_physical <- function(length, mass, time, pos, vel) {
  .split(.nb("to_physical", length, mass, time, pos, vel), c(length(pos), length(vel)),
         c("pos", "vel"))
}
#' @export
nbody_from_physical <- function(length, mass, time, pos, vel) {
  .split(.nb("from_physical", length, mass, time, pos, vel), c(length(pos), length(vel)),
         c("pos", "vel"))
}
#' @export
nbody_hybrid_c99 <- function(mu, pos, vel, r_crit, dt, steps, substeps = 8) {
  .split(.nb("hybrid_c99", mu, pos, vel, r_crit, dt, steps, substeps),
         c(length(pos), length(vel)), c("pos", "vel"))
}
#' @export
nbody_hybrid_dll98 <- function(mu, pos, vel, r_crit, dt, steps, levels = 4, substeps = 3,
                               ratio = 0.5) {
  .split(.nb("hybrid_dll98", mu, pos, vel, r_crit, dt, steps, levels, substeps, ratio),
         c(length(pos), length(vel)), c("pos", "vel"))
}

# ---- Numbers with an uncertainty (S3 class `uncertain`) ----
# Used only when an argument has the class `uncertain`; a plain call never reaches this code.
# The package knows only the class name and the accessors nominal() and std_dev(), which it looks
# up in the calling environment (no import and no new entry in Imports).

.any_unc <- function(...) {
  for (x in list(...)) if (is.object(x) && inherits(x, "uncertain")) return(TRUE)
  FALSE
}

.accessor <- function(name, env) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (is.null(f)) {
    stop(sprintf("an object of class 'uncertain' needs the function %s()", name), call. = FALSE)
  }
  f
}

.warn_near_limit <- function(input, call) {
  warning(structure(
    class = c("nbody_near_limit", "warning", "condition"),
    list(message = sprintf("near_limit: input %s is within 2 standard deviations of a limit", input),
         call = call, input = input)
  ))
}

# The uncertain form: value + sum of g[i] * (x[i] - nominal(x[i])), with the operators of the class.
.nb_u <- function(name, inputs, args, env, call) {
  nominal <- .accessor("nominal", env)
  std_dev <- .accessor("std_dev", env)
  unc <- vapply(args, function(x) inherits(x, "uncertain"), NA)
  value <- vapply(seq_along(args),
                  function(i) as.numeric(if (unc[i]) nominal(args[[i]]) else args[[i]]), 0)
  sds <- vapply(seq_along(args), function(i) if (unc[i]) as.numeric(std_dev(args[[i]])) else 0, 0)
  res <- .Call(nb_propagate, name, value, sds, NULL)
  if (res$status != 0L) {
    msg <- sprintf("%s: %s (%s)%s", name, res$kind_name, res$status,
                   if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(
      class = c(paste0("nbody_", res$kind_name), "nbody_error", "error", "condition"),
      list(message = msg, call = call, status = res$status, kind = res$kind_name,
           field = res$field, reason = res$reason)
    ))
  }
  if (bitwAnd(res$note, 255L) == 1L) .warn_near_limit(inputs[bitwShiftR(res$note, 8L)], call)
  out <- res$value
  for (i in which(unc & res$grad != 0)) out <- out + res$grad[i] * (args[[i]] - value[i])
  out
}
