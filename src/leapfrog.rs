//! The second-order symplectic leapfrog integrators: kick-drift-kick (velocity Verlet) and
//! drift-kick-drift.
//!
//! Status: planned. Row `LEAPFROG-KDK-AND-DKD` writes this module and its test file
//! `tests/leapfrog.rs`, and sets `status: implemented` in `spec/leapfrog.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn leapfrog_kdk<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], acc: &mut [[T; 3]], softening: T, dt: T, steps: u32) -> Result<(), Error>
//! pub fn leapfrog_dkd<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], acc: &mut [[T; 3]], softening: T, dt: T, steps: u32) -> Result<(), Error>
//! ```
//!
//! Both advance the system in place by `steps` steps of size `dt` (`dt` may be 0 or negative:
//! a negative step runs the system back in time). `acc` is work memory with one entry for each
//! body; on return it holds the accelerations of the last force evaluation.
//!
//! Inputs, checked first in this order, with the crate-internal helpers of `src/error.rs`:
//! `crate::error::check_mu(mu)`; `check_vectors("pos", pos, n)`; `check_vectors("vel", vel,
//! n)`; `check_len("acc", acc.len(), n)`; `check_softening(softening)`; `check_finite("dt",
//! dt)` (`n = mu.len()`). An error of `crate::gravity::accelerations` (two bodies at the same
//! position with softening 0) passes through as `Error::NoValue`.
//!
//! Method (design point N7 of `PLAN.md`; the fixtures were measured with exactly this operation
//! order, so keep it): `half = dt * T::HALF`; `crate::stages::kick(vel, acc, h)` is
//! `v = v + h a` and `crate::stages::drift(pos, vel, h)` is `x = x + h v`;
//! `crate::gravity::accelerations(mu, pos, softening, acc)` is one force evaluation.
//!
//! 1. `leapfrog_kdk`: one force evaluation first; then each step is `kick(half)`,
//!    `drift(dt)`, force evaluation, `kick(half)`. `steps + 1` force evaluations.
//! 2. `leapfrog_dkd`: each step is `drift(half)`, force evaluation, `kick(dt)`,
//!    `drift(half)`. `steps` force evaluations (with `steps = 0` the function only checks).
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, functions `leapfrog_kdk` and
//! `leapfrog_dkd`; `args` = `softening,dt,steps`; the result vector is the state after the run,
//! per body `[x, y, z, vx, vy, vz]` (`tests/common/mod.rs`, `flat`). The tolerance factor `k` of
//! each case comes from a float model of this operation order (the fixture header).
