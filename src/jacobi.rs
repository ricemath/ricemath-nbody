//! Jacobi coordinates of an N-body system: each body relative to the center of mass of the
//! bodies before it, and the center of mass of all bodies (the coordinates of hierarchical
//! systems and of Wisdom-Holman integrators).
//!
//! Status: planned. Row `JACOBI-COORDINATES` writes this module and its test file
//! `tests/jacobi.rs`, and sets `status: implemented` in `spec/jacobi.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn to_jacobi<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]], out_pos: &mut [[T; 3]], out_vel: &mut [[T; 3]]) -> Result<(), Error>
//! pub fn from_jacobi<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]], out_pos: &mut [[T; 3]], out_vel: &mut [[T; 3]]) -> Result<(), Error>
//! ```
//!
//! Definition, bodies in the order of the slices: `M_k = mu_0 + .. + mu_k`; `R_k` = the center
//! of mass of the bodies `0 ..= k`; Jacobi coordinate `rho_k = r_k - R_{k-1}` for `k >= 1` and
//! `rho_0 = R_{n-1}`. The velocities are mapped in the same way. `from_jacobi` gets the Jacobi
//! coordinates in `pos` and `vel` and writes the body coordinates.
//!
//! Inputs, checked first in this order, with the helpers of `src/error.rs`:
//! `crate::error::check_mu(mu)`; then `mu[0] > 0` (else `invalid("mu", ..)`: `M_0` divides);
//! `check_vectors("pos", pos, n)`; `check_vectors("vel", vel, n)`; `check_len("out_pos",
//! out_pos.len(), n)`; `check_len("out_vel", out_vel.len(), n)`.
//!
//! Method (design point N11 of `PLAN.md`; the fixtures were measured with this operation
//! order; each line is done for each part `c`, positions and velocities in the same way):
//!
//! ```text
//! to_jacobi:   s = mu[0] * x[0]; m = mu[0]
//!              for k in 1 .. n: out[k] = x[k] - s / m; s = s + mu[k] * x[k]; m = m + mu[k]
//!              out[0] = s / m
//! from_jacobi: m = mu[0]; t = 0
//!              for j in 1 .. n: m = m + mu[j]; q = mu[j] / m; t = t + q * rho[j]
//!              big = rho[0] - t; out[0] = big; m = mu[0]
//!              for k in 1 .. n: out[k] = rho[k] + big; m = m + mu[k]; q = mu[k] / m;
//!                               big = big + q * rho[k]
//! ```
//!
//! (`from_jacobi` uses the forward sum `R_k = R_{k-1} + (mu_k / M_k) rho_k`, so no step
//! divides a difference.)
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, functions `to_jacobi` and
//! `from_jacobi`; no `args`; result vector per body `[x, y, z, vx, vy, vz]` of the output
//! (`tests/common/mod.rs`, `flat`). The case `short_out` passes an `out_pos` one entry short.
