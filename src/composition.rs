//! Higher-order symplectic integrators made as compositions of drift-kick-drift leapfrog
//! sub-steps: the fourth-order method of Yoshida (the triple jump of the leapfrog), and the
//! sixth- and eighth-order triple jumps of it.
//!
//! Status: planned. Row `COMPOSITION-4-6-8` writes this module and its test file
//! `tests/composition.rs`, and sets `status: implemented` in `spec/composition.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn yoshida4<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], acc: &mut [[T; 3]], softening: T, dt: T, steps: u32) -> Result<(), Error>
//! pub fn triple_jump6<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], acc: &mut [[T; 3]], softening: T, dt: T, steps: u32) -> Result<(), Error>
//! pub fn triple_jump8<T: Float>(mu: &[T], pos: &mut [[T; 3]], vel: &mut [[T; 3]], acc: &mut [[T; 3]], softening: T, dt: T, steps: u32) -> Result<(), Error>
//! ```
//!
//! Each advances the system in place by `steps` steps of size `dt` (0 or negative allowed).
//! `acc` is work memory with one entry for each body. Inputs, checked first in this order:
//! `crate::error::check_mu(mu)`; `check_vectors("pos", pos, n)`; `check_vectors("vel", vel,
//! n)`; `check_len("acc", acc.len(), n)`; `check_softening(softening)`; `check_finite("dt",
//! dt)`. An error of `crate::gravity::accelerations` passes through as `Error::NoValue`.
//!
//! Method (design point N8 of `PLAN.md`; the fixtures were measured with exactly this order):
//! the weights `W` below are `f64` constants (keep the digits exactly; each is the shortest
//! text of the `f64` nearest to the 60-digit value, and `T::from_f64` rounds it to the type).
//! With `w[k] = T::from_f64(W[k])`, `m = W.len()`, one step is:
//!
//! ```text
//! drift((w[0] * HALF) * dt)
//! for k in 0 .. m:
//!     force evaluation (crate::gravity::accelerations)
//!     kick(w[k] * dt)
//!     if k + 1 < m: drift(((w[k] + w[k + 1]) * HALF) * dt)  else: drift((w[k] * HALF) * dt)
//! ```
//!
//! (`kick` and `drift` of `crate::stages`.) So a step makes `m` force evaluations: 3, 9 and 27.
//! The weights are the triple jump `w1 = 1 / (2 - 2^(1/(p+1)))`, `w0 = -2^(1/(p+1)) w1` applied
//! to the method of order `p` (`p = 2`: the leapfrog; `p = 4`: `yoshida4`; `p = 6`:
//! `triple_jump6`); their sum is 1.
//!
//! ```text
//! yoshida4 (3):  1.3512071919596575, -1.7024143839193153, 1.3512071919596575
//! triple_jump6 (9): 1.587224927722243, -1.9997780973551225, 1.587224927722243,
//!   -1.8232426634848282, 2.29714181079093, -1.8232426634848282,
//!   1.587224927722243, -1.9997780973551225, 1.587224927722243
//! triple_jump8 (27): 1.7716333851955361, -2.232118194704368, 1.7716333851955361,
//!   -2.0350723552319407, 2.564030498415859, -2.0350723552319407,
//!   1.7716333851955361, -2.232118194704368, 1.7716333851955361,
//!   -1.9560418426688293, 2.4644582920536138, -1.9560418426688293,
//!   2.2469020469790535, -2.8309191860407887, 2.2469020469790535,
//!   -1.9560418426688293, 2.4644582920536138, -1.9560418426688293,
//!   1.7716333851955361, -2.232118194704368, 1.7716333851955361,
//!   -2.0350723552319407, 2.564030498415859, -2.0350723552319407,
//!   1.7716333851955361, -2.232118194704368, 1.7716333851955361
//! ```
//!
//! In the code, group the digits after the point by three with `_` (clippy `unreadable_literal`),
//! for example `1.351_207_191_959_657_5`; the value stays the same.
//!
//! Write one private function for the step loop that takes the weights as `&[f64]`, and three
//! public functions that call it with `const` arrays of the weights.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, functions `yoshida4`,
//! `triple_jump6` and `triple_jump8`; `args` = `softening,dt,steps`; result vector per body
//! `[x, y, z, vx, vy, vz]`. The fixture header repeats the weights.
