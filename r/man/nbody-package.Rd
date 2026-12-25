\name{ricemathnbody-package}
\alias{ricemathnbody-package}
\alias{ricemathnbody}
\alias{nbody_version}
\alias{nbody_accelerations}
\alias{nbody_energy}
\alias{nbody_virial_ratio}
\alias{nbody_momentum}
\alias{nbody_angular_momentum}
\alias{nbody_center_of_mass}
\alias{nbody_to_center_of_mass_frame}
\alias{nbody_min_free_fall_time}
\alias{nbody_min_crossing_time}
\alias{nbody_moment_of_inertia}
\alias{nbody_moment_of_inertia_rate}
\alias{nbody_inertia_tensor}
\alias{nbody_min_pair_period}
\alias{nbody_hill_radius}
\alias{nbody_mutual_hill_radius}
\alias{nbody_changeover_weight}
\alias{nbody_changeover_weight_derivative}
\alias{nbody_leapfrog_kdk}
\alias{nbody_leapfrog_dkd}
\alias{nbody_yoshida4}
\alias{nbody_yoshida6}
\alias{nbody_triple_jump6}
\alias{nbody_triple_jump8}
\alias{nbody_suzuki4}
\alias{nbody_suzuki6}
\alias{nbody_leapfrog_kdk_compensated}
\alias{nbody_wisdom_holman}
\alias{nbody_to_jacobi}
\alias{nbody_from_jacobi}
\alias{nbody_closest_pair}
\alias{nbody_linear_closest_approach}
\alias{nbody_linear_collision_time}
\alias{nbody_merge_pair}
\alias{nbody_pair_semi_major_axis}
\alias{nbody_pair_eccentricity}
\alias{nbody_kepler_drift}
\alias{nbody_add}
\alias{nbody_sub}
\alias{nbody_scale}
\alias{nbody_dot}
\alias{nbody_cross}
\alias{nbody_norm}
\alias{nbody_kick}
\alias{nbody_drift}
\title{N-body gravity functions}
\description{
Works out how bodies move when they pull on each other with gravity.
Each function calls the C library of ricemath-nbody.
A list of bodies is one numeric vector: x1, y1, z1, x2, y2, z2, and so on.
A matrix with three columns (one row per body) is also accepted.
}
\usage{
nbody_version()
nbody_accelerations(mu, pos, softening = 0)
nbody_energy(mu, pos, vel, softening = 0)
nbody_virial_ratio(mu, pos, vel, softening = 0)
nbody_momentum(mu, vel)
nbody_angular_momentum(mu, pos, vel)
nbody_center_of_mass(mu, pos, vel)
nbody_to_center_of_mass_frame(mu, pos, vel)
nbody_min_free_fall_time(mu, pos)
nbody_min_crossing_time(pos, vel)
nbody_moment_of_inertia(mu, pos)
nbody_moment_of_inertia_rate(mu, pos, vel)
nbody_inertia_tensor(mu, pos)
nbody_min_pair_period(mu, pos, vel)
nbody_hill_radius(a, e, mu_body, mu_central)
nbody_mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
nbody_changeover_weight(r, r_crit)
nbody_changeover_weight_derivative(r, r_crit)
nbody_leapfrog_kdk(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_leapfrog_dkd(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_yoshida4(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_yoshida6(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_triple_jump6(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_triple_jump8(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_suzuki4(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_suzuki6(mu, pos, vel, dt, steps, softening = 0, acc = NULL)
nbody_leapfrog_kdk_compensated(mu, pos, vel, dt, steps, softening = 0,
  acc = NULL, pos_c = NULL, vel_c = NULL)
nbody_wisdom_holman(mu, pos, vel, dt, steps, acc = NULL, jpos = NULL, jvel = NULL)
nbody_to_jacobi(mu, pos, vel)
nbody_from_jacobi(mu, pos, vel)
nbody_closest_pair(pos)
nbody_linear_closest_approach(r1, v1, r2, v2, dt)
nbody_linear_collision_time(r1, v1, r2, v2, radius_sum, dt)
nbody_merge_pair(mu1, r1, v1, mu2, r2, v2)
nbody_pair_semi_major_axis(mu_pair, dr, dv)
nbody_pair_eccentricity(mu_pair, dr, dv)
nbody_kepler_drift(gm, pos, vel, dt)
nbody_add(a, b)
nbody_sub(a, b)
nbody_scale(s, a)
nbody_dot(a, b)
nbody_cross(a, b)
nbody_norm(a)
nbody_kick(vel, acc, h)
nbody_drift(pos, vel, h)
}
\arguments{
  \item{mu}{Gravitational parameter (G times mass) of each body.}
  \item{pos, vel, acc}{Positions, velocities and accelerations, three numbers per body.}
  \item{softening}{Softening length, zero or more.}
  \item{dt, h}{Time step.}
  \item{steps}{Number of steps, a whole number from 0 up. \code{nbody_closest_pair}
    counts the bodies from 1.}
  \item{a, b, e, s, r, r1, r2, v1, v2, gm, dr, dv, mu1, mu2, a1, a2, r_crit, radius_sum,
    mu_body, mu_central, mu_pair, pos_c, vel_c, jpos, jvel}{Numbers or vectors of three numbers,
    as the function name says.}
}
\value{
A number, a numeric vector, or a named list of vectors (for example \code{pos}, \code{vel}).
When the C library rejects the input, the function stops with an error of class
\code{nbody_error}. The error has the fields \code{status}, \code{kind}, \code{field} and
\code{reason}. A \code{tryCatch} call can catch it.
}
\examples{
\dontrun{
mu <- c(1, 1e-3)
pos <- c(0, 0, 0, 1, 0, 0)
vel <- c(0, 0, 0, 0, 1, 0)
nbody_energy(mu, pos, vel)
}
}
