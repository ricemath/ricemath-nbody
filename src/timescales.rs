//! Time and length scales of a system: the shortest free-fall time and crossing time of a pair
//! (for the choice of a step size), the Hill radius, and the virial ratio.
//!
//! Status: planned. Row `TIMESCALES-AND-VIRIAL-RATIO` writes this module and its test file
//! `tests/timescales.rs`, and sets `status: implemented` in `spec/timescales.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn min_free_fall_time<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error>
//! pub fn min_crossing_time<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error>
//! pub fn hill_radius<T: Float>(a: T, e: T, mu_body: T, mu_central: T) -> Result<T, Error>
//! pub fn virial_ratio<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]], softening: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `src/error.rs`):
//! `min_free_fall_time`: `check_mu(mu)`, `check_vectors("pos", pos, n)`.
//! `min_crossing_time`: `pos` not empty and each part finite (`invalid("pos", ..)`), then
//! `check_vectors("vel", vel, pos.len())`.
//! `hill_radius`: `a` finite and > 0 (`"a"`); `e` finite, `0 <= e < 1` (`"e"`); `mu_body`
//! finite and >= 0 (`"mu_body"`); `mu_central` finite and > 0 (`"mu_central"`).
//! `virial_ratio`: `check_mu`, `check_vectors("pos", ..)`, `check_vectors("vel", ..)`,
//! `check_softening`.
//!
//! Method (design point N12 of `PLAN.md`; the fixtures were measured with this operation
//! order; pairs `(i, j > i)` in order, `dot` and `sub` of `crate::vector`):
//!
//! 1. `min_free_fall_time`: for each pair with `m = mu[i] + mu[j] > 0`: `d = sub(pos[j],
//!    pos[i])`, `r = sqrt(dot(d, d))`, `t = r * sqrt(r / m)` (that is `sqrt(r^3 / m)` without
//!    the overflow of `r^3`); the smallest `t`. No such pair (fewer than 2 bodies, or only test
//!    particles): `Error::NoValue`.
//! 2. `min_crossing_time`: for each pair: `dv = sub(vel[j], vel[i])`, `w = dot(dv, dv)`; when
//!    `w > 0`: `dr = sub(pos[j], pos[i])`, `t = sqrt(dot(dr, dr) / w)`; the smallest `t`. No
//!    pair with `w > 0`: `Error::NoValue`.
//! 3. `hill_radius`: `q = mu_body / (T::from(3) * mu_central)`, `(a * (1 - e)) * cbrt(q)` (the
//!    Hill radius at the periapsis distance).
//! 4. `virial_ratio`: `2 K / |W|` = `k2 / pot` with `k2 = k2 + mu[i] * dot(v, v)` in body order
//!    and `pot = pot + (mu[i] * mu[j]) / sqrt(d2)` as in `crate::gravity::energy` (same `d2`
//!    with the softening; `d2` not above 0 gives `Error::NoValue`). `pot == 0` (test with
//!    `!(pot > 0)`) gives `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, the functions of the same
//! names; result vector `[value]`. `hill_radius`: no system, `args` = `a,e,mu_body,mu_central`.
//! `virial_ratio`: `args` = `softening`.
