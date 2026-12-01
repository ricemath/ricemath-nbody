//! Higher-order symplectic integrators made as compositions of drift-kick-drift leapfrog
//! sub-steps: the fourth-order method of Yoshida (the triple jump of the leapfrog), and the
//! sixth- and eighth-order triple jumps of it.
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

use crate::error::{Error, check_finite, check_len, check_mu, check_softening, check_vectors};
use crate::float::Float;
use crate::gravity::accelerations;
use crate::stages::{drift, kick};

const W4: [f64; 3] = [
    1.351_207_191_959_657_5,
    -1.702_414_383_919_315_3,
    1.351_207_191_959_657_5,
];
const W6: [f64; 9] = [
    1.587_224_927_722_243,
    -1.999_778_097_355_122_5,
    1.587_224_927_722_243,
    -1.823_242_663_484_828_2,
    2.297_141_810_790_93,
    -1.823_242_663_484_828_2,
    1.587_224_927_722_243,
    -1.999_778_097_355_122_5,
    1.587_224_927_722_243,
];
const W8: [f64; 27] = [
    1.771_633_385_195_536_1,
    -2.232_118_194_704_368,
    1.771_633_385_195_536_1,
    -2.035_072_355_231_940_7,
    2.564_030_498_415_859,
    -2.035_072_355_231_940_7,
    1.771_633_385_195_536_1,
    -2.232_118_194_704_368,
    1.771_633_385_195_536_1,
    -1.956_041_842_668_829_3,
    2.464_458_292_053_613_8,
    -1.956_041_842_668_829_3,
    2.246_902_046_979_053_5,
    -2.830_919_186_040_788_7,
    2.246_902_046_979_053_5,
    -1.956_041_842_668_829_3,
    2.464_458_292_053_613_8,
    -1.956_041_842_668_829_3,
    1.771_633_385_195_536_1,
    -2.232_118_194_704_368,
    1.771_633_385_195_536_1,
    -2.035_072_355_231_940_7,
    2.564_030_498_415_859,
    -2.035_072_355_231_940_7,
    1.771_633_385_195_536_1,
    -2.232_118_194_704_368,
    1.771_633_385_195_536_1,
];

/// Checks inputs, then applies DKD compositions with merged inner drifts.
fn compose<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
    weights: &[f64],
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("acc", acc.len(), n)?;
    check_softening(softening)?;
    check_finite("dt", dt)?;
    if dt == T::ZERO || steps == 0 {
        return Ok(());
    }
    let Some((&first, _)) = weights.split_first() else {
        return Ok(());
    };
    for _ in 0..steps {
        drift(pos, vel, (T::from_f64(first) * T::HALF) * dt);
        let mut remaining = weights.iter().copied().map(T::from_f64).peekable();
        while let Some(w) = remaining.next() {
            accelerations(mu, pos, softening, acc)?;
            kick(vel, acc, w * dt);
            let h = if let Some(&next) = remaining.peek() {
                ((w + next) * T::HALF) * dt
            } else {
                (w * T::HALF) * dt
            };
            drift(pos, vel, h);
        }
    }
    Ok(())
}

/// Advances by the order-4 triple jump of the DKD leapfrog.
///
/// Uses `S(h) = S_p(w1 h) S_p(w0 h) S_p(w1 h)`, with
/// `w1 = 1 / (2 - 2^(1/3))` and `w0 = -2^(1/3) w1`.
/// The module documents the weights and merged drift operation order.
/// All slices must have the same nonzero length; `mu` must be finite and nonnegative,
/// positions and velocities finite, and softening finite and nonnegative.
/// `dt` must be finite; zero and negative steps in time are allowed.
/// No allocation is performed; `acc` is caller-provided work memory.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in the order
/// `mu`, `pos`, `vel`, `acc` (length only), `softening`, `dt`.
/// Errors from [`accelerations`] pass through. State and work memory may be partially
/// advanced on an error during integration. Zero `dt` or zero `steps` leaves state
/// and work memory untouched after validating inputs.
///
/// # Example
///
/// ```
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[1.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// ricemath_nbody::composition::yoshida4(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// // A free body coasts to x = 1.25 within rounding error.
/// assert!((pos[0][0] - 1.25).abs() < 1e-13);
/// ```
pub fn yoshida4<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    compose(mu, pos, vel, acc, softening, dt, steps, &W4)
}

/// Advances by the order-6 triple jump of the fourth-order composition.
///
/// Uses `S(h) = S_p(w1 h) S_p(w0 h) S_p(w1 h)`, with
/// `w1 = 1 / (2 - 2^(1/5))` and `w0 = -2^(1/5) w1`.
/// The module documents the weights and merged drift operation order.
/// All slices must have the same nonzero length; `mu` must be finite and nonnegative,
/// positions and velocities finite, and softening finite and nonnegative.
/// `dt` must be finite; zero and negative steps in time are allowed.
/// No allocation is performed; `acc` is caller-provided work memory.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in the order
/// `mu`, `pos`, `vel`, `acc` (length only), `softening`, `dt`.
/// Errors from [`accelerations`] pass through. State and work memory may be partially
/// advanced on an error during integration. Zero `dt` or zero `steps` leaves state
/// and work memory untouched after validating inputs.
///
/// # Example
///
/// ```
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[1.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// ricemath_nbody::composition::triple_jump6(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// // A free body coasts to x = 1.25 within rounding error.
/// assert!((pos[0][0] - 1.25).abs() < 1e-13);
/// ```
pub fn triple_jump6<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    compose(mu, pos, vel, acc, softening, dt, steps, &W6)
}

/// Advances by the order-8 triple jump of the sixth-order composition.
///
/// Uses `S(h) = S_p(w1 h) S_p(w0 h) S_p(w1 h)`, with
/// `w1 = 1 / (2 - 2^(1/7))` and `w0 = -2^(1/7) w1`.
/// The module documents the weights and merged drift operation order.
/// All slices must have the same nonzero length; `mu` must be finite and nonnegative,
/// positions and velocities finite, and softening finite and nonnegative.
/// `dt` must be finite; zero and negative steps in time are allowed.
/// No allocation is performed; `acc` is caller-provided work memory.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, checked in the order
/// `mu`, `pos`, `vel`, `acc` (length only), `softening`, `dt`.
/// Errors from [`accelerations`] pass through. State and work memory may be partially
/// advanced on an error during integration. Zero `dt` or zero `steps` leaves state
/// and work memory untouched after validating inputs.
///
/// # Example
///
/// ```
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[1.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// ricemath_nbody::composition::triple_jump8(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// // A free body coasts to x = 1.25 within rounding error.
/// assert!((pos[0][0] - 1.25).abs() < 1e-13);
/// ```
pub fn triple_jump8<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    compose(mu, pos, vel, acc, softening, dt, steps, &W8)
}
