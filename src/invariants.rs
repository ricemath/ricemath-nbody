//! The conserved quantities and the center of mass of the system: momentum, angular momentum,
//! the center of mass (position and velocity) and the move to the center-of-mass frame.
//!
//! Status: planned. Row `INVARIANTS-AND-CENTER-OF-MASS` writes this module and its test file
//! `tests/invariants.rs`, and sets `status: implemented` in `spec/invariants.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn momentum<T: Float>(mu: &[T], vel: &[[T; 3]]) -> Result<[T; 3], Error>
//! pub fn angular_momentum<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<[T; 3], Error>
//! pub fn center_of_mass<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<[[T; 3]; 2], Error>
//! pub fn to_center_of_mass_frame<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]]) -> Result<(), Error>
//! ```
//!
//! With `mu_i = G m_i` the results are `G` times the momentum and the angular momentum; the
//! center of mass has no factor `G`.
//!
//! Inputs, checked first in this order, with the crate-internal helpers of `src/error.rs`:
//! `crate::error::check_mu(mu)`; then `check_vectors("pos", pos, n)` where the function has
//! `pos`; then `check_vectors("vel", vel, n)` (`n = mu.len()`).
//!
//! Method (design point N9 of `PLAN.md`; the fixtures were measured with this operation
//! order): sums in body order, starting at 0, `s = s + mu[i] * x[i]` for each part.
//!
//! 1. `momentum`: `p = p + mu[i] * vel[i][c]`.
//! 2. `angular_momentum`: `h = h + mu[i] * x[c]` with `x = crate::vector::cross(pos[i],
//!    vel[i])`.
//! 3. `center_of_mass`: `total = total + mu[i]` in body order; `total == 0` (all bodies are
//!    test particles) gives `Error::NoValue`. `s` = the sum of `mu[i] * pos[i][c]` and `p` =
//!    the sum of `mu[i] * vel[i][c]` (as in 1), then `[s / total, p / total]` (each part
//!    divided once, at the end).
//! 4. `to_center_of_mass_frame`: `[r, v] = center_of_mass(..)` on the input, then
//!    `pos[i][c] = pos[i][c] - r[c]` and `vel[i][c] = vel[i][c] - v[c]`. On an error the slices
//!    are not changed.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, the functions of the same names;
//! no `args`; result vectors: `momentum` and `angular_momentum` the 3 parts,
//! `center_of_mass` `[rx, ry, rz, vx, vy, vz]`, `to_center_of_mass_frame` per body
//! `[x, y, z, vx, vy, vz]` (`tests/common/mod.rs`, `flat`).
