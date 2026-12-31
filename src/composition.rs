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

//! Suzuki fractal compositions use `p = 1 / (4 - 4^(1/(2k+1)))` to raise
//! order `2k` by the five stages `(p, p, 1-4p, p, p)`. The flattened DKD weights
//! below are the nearest f64 values to the 60-digit weights (5 and 25 forces).
//! ```text
//! suzuki4: 0.4144907717943757, 0.4144907717943757, -0.657963087177503, 0.4144907717943757, 0.4144907717943757
//! suzuki6: 0.15463234286727187, 0.15463234286727187, -0.2454635437358147, 0.15463234286727187, 0.15463234286727187, 0.15463234286727187, 0.15463234286727187, -0.2454635437358147, 0.15463234286727187, 0.15463234286727187, -0.20403859967471177, -0.20403859967471177, 0.3238910877657558, -0.20403859967471177, -0.20403859967471177, 0.15463234286727187, 0.15463234286727187, -0.2454635437358147, 0.15463234286727187, 0.15463234286727187, 0.15463234286727187, 0.15463234286727187, -0.2454635437358147, 0.15463234286727187, 0.15463234286727187
//! ```
//!

use crate::error::{Error, check_finite, check_len, check_mu, check_softening, check_vectors};
use crate::float::Float;
use crate::gravity::accelerations;
use crate::leapfrog::{save, settle};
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
// Yoshida (1990), solution A of the seven-stage sixth-order composition, in the order
// w3, w2, w1, w0, w1, w2, w3; w0 = 1 - 2 (w1 + w2 + w3). The digits are kept as printed
// (the order conditions hold to about 1e-14, see the expansion note).
const W7_W1: f64 = -1.177_679_984_178_87;
const W7_W2: f64 = 0.235_573_213_359_357;
const W7_W3: f64 = 0.784_513_610_477_56;
const W7_W0: f64 = 1.315_186_320_683_906;
const W7: [f64; 7] = [W7_W3, W7_W2, W7_W1, W7_W0, W7_W1, W7_W2, W7_W3];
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

// Each unique flattened weight is rounded once from the 60-digit value.
const S4_P: f64 = 0.414_490_771_794_375_7;
const S4: [f64; 5] = [S4_P, S4_P, -0.657_963_087_177_503, S4_P, S4_P];
const A: f64 = 0.154_632_342_867_271_87;
const B: f64 = -0.245_463_543_735_814_7;
const C: f64 = -0.204_038_599_674_711_77;
const D: f64 = 0.323_891_087_765_755_8;
const S6: [f64; 25] = [
    A, A, B, A, A, A, A, B, A, A, C, C, D, C, C, A, A, B, A, A, A, A, B, A, A,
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
    let saved = save(&[pos, vel, acc]);
    let run = (|| {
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
    })();
    settle(run, saved, &mut [pos, vel, acc])
}

/// Moves the bodies forward with the seven-stage sixth-order composition of Yoshida (1990).
///
/// Advances by the seven-stage composition of the DKD leapfrog, solution A of the paper.
///
/// # Usage
///
/// Use for fixed-step sixth-order integration with 7 force calculations per step; use
/// [`crate::triple_jump6`] for the nine-stage triple jump of the same order.
/// All slices have the same nonzero length; `mu = G m` is finite and nonnegative
/// in `L^3/t^2` (0 for a test particle). Positions and softening use `L`, velocities
/// use `L/t`, and finite `dt` uses `t`; softening is finite and nonnegative.
/// `acc` is scratch space in `L/t^2`; its initial contents are ignored.
/// `steps` is any `u32`; zero `steps` or zero `dt` only validates inputs, and negative
/// `dt` runs backward. Substeps have both signs (the weight `w1` is negative); do not
/// assume they stay within `dt`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, mismatched slice
/// lengths, nonfinite positions or velocities, negative or nonfinite softening,
/// or nonfinite `dt`, checked in argument order (`acc`: length only).
/// [`Error::NoValue`] from a force evaluation for coincident unsoftened bodies,
/// squared-distance underflow to zero, or nonfinite accelerations.
/// An overflow of a valid input is `Error::NoValue`. After `NoValue`, with `std` (the default) `pos`, `vel` and `acc` are unchanged; without `std` they are not restored and hold the values reached before the error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::yoshida6;
/// let mut pos = [[1.0_f64, 0.0, 0.0]];
/// let mut vel = [[0.0, 1.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// yoshida6(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// ```
///
/// # See also
///
/// [`crate::triple_jump6`]: sixth order with more force evaluations (9 per step).
/// [`crate::yoshida4`]: fourth order with fewer force evaluations.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
///
/// # References
///
/// Kind: constants. Method: `docs/methods/composition.md#yoshida6`
/// - Yoshida, H. (1990), Construction of higher order symplectic integrators: locator missing; read: none; role: constants.
/// - Open gap: constants of a paper that nobody read; no derivation of the digits
pub fn yoshida6<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    compose(mu, pos, vel, acc, softening, dt, steps, &W7)
}

/// Moves the bodies forward with a more exact method. You need it when the simple method needs
/// too small a step.
///
/// Advances by the order-4 triple jump of the DKD leapfrog.
///
/// # Usage
///
/// Use for fixed-step fourth-order integration; use [`crate::leapfrog_dkd`] for fewer forces.
/// All slices have the same nonzero length; `mu = G m` is finite and nonnegative
/// in `L^3/t^2` (0 for a test particle). Positions and softening use `L`, velocities
/// use `L/t`, and finite `dt` uses `t`; softening is finite and nonnegative.
/// `acc` is scratch space in `L/t^2`; its initial contents are ignored.
/// `steps` is any `u32`; zero `steps` or zero `dt` only validates inputs, and negative
/// `dt` runs backward. Substeps have both signs; do not assume they stay within `dt`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, mismatched slice
/// lengths, nonfinite positions or velocities, negative or nonfinite softening,
/// or nonfinite `dt`, checked in argument order (`acc`: length only).
/// [`Error::NoValue`] from a force evaluation for coincident unsoftened bodies,
/// squared-distance underflow to zero, or nonfinite accelerations.
/// An overflow of a valid input is `Error::NoValue`. After `NoValue`, with `std` (the default) `pos`, `vel` and `acc` are unchanged; without `std` they are not restored and hold the values reached before the error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::yoshida4;
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[1.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// yoshida4(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// assert!(pos[0][0] > 0.0);
/// assert_eq!(vel, [[1.0, 0.0, 0.0]]); // Exactly unchanged without forces.
/// ```
///
/// # How it fits
///
/// It builds on [`crate::leapfrog_dkd`]. [`crate::triple_jump6`] and [`crate::triple_jump8`]
/// apply the same trick again. [`crate::suzuki4`] is another method of fourth order.
/// Background: [Symplectic integrator](https://en.wikipedia.org/wiki/Symplectic_integrator).
///
/// # See also
///
/// [`crate::leapfrog_dkd`]: second order with fewer force evaluations.
/// [`crate::triple_jump6`]: sixth order with more force evaluations.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/composition.md#yoshida4`
/// - Yoshida, H. (1990), Construction of higher order symplectic integrators: locator missing; read: none; role: see-also.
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

/// Moves the bodies forward with a still more exact method, at more work for each step.
///
/// Advances by the order-6 triple jump of the fourth-order composition.
///
/// # Usage
///
/// Use for fixed-step sixth-order integration; use [`crate::yoshida4`] for fewer forces.
/// All slices have the same nonzero length; `mu = G m` is finite and nonnegative
/// in `L^3/t^2` (0 for a test particle). Positions and softening use `L`, velocities
/// use `L/t`, and finite `dt` uses `t`; softening is finite and nonnegative.
/// `acc` is scratch space in `L/t^2`; its initial contents are ignored.
/// `steps` is any `u32`; zero `steps` or zero `dt` only validates inputs, and negative
/// `dt` runs backward. Substeps have both signs; do not assume they stay within `dt`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, mismatched slice
/// lengths, nonfinite positions or velocities, negative or nonfinite softening,
/// or nonfinite `dt`, checked in argument order (`acc`: length only).
/// [`Error::NoValue`] from a force evaluation for coincident unsoftened bodies,
/// squared-distance underflow to zero, or nonfinite accelerations.
/// An overflow of a valid input is `Error::NoValue`. After `NoValue`, with `std` (the default) `pos`, `vel` and `acc` are unchanged; without `std` they are not restored and hold the values reached before the error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::triple_jump6;
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[1.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// triple_jump6(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// assert!(pos[0][0] > 0.0);
/// assert_eq!(vel, [[1.0, 0.0, 0.0]]); // Exactly unchanged without forces.
/// ```
///
/// # How it fits
///
/// It builds on [`crate::yoshida4`]. [`crate::triple_jump8`] is the next step up.
/// [`crate::suzuki6`] is another method of sixth order. Background: [Symplectic
/// integrator](https://en.wikipedia.org/wiki/Symplectic_integrator).
///
/// # See also
///
/// [`crate::yoshida4`]: fourth order with fewer force evaluations.
/// [`crate::triple_jump8`]: eighth order with more force evaluations.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/composition.md#triple_jump6`
/// - Yoshida, H. (1990), Construction of higher order symplectic integrators: locator missing; read: none; role: see-also.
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

/// Moves the bodies forward with the most exact method of the triple-jump family, at the most
/// work for each step.
///
/// Advances by the order-8 triple jump of the sixth-order composition.
///
/// # Usage
///
/// Use for fixed-step eighth-order integration; use [`crate::triple_jump6`] for fewer forces.
/// All slices have the same nonzero length; `mu = G m` is finite and nonnegative
/// in `L^3/t^2` (0 for a test particle). Positions and softening use `L`, velocities
/// use `L/t`, and finite `dt` uses `t`; softening is finite and nonnegative.
/// `acc` is scratch space in `L/t^2`; its initial contents are ignored.
/// `steps` is any `u32`; zero `steps` or zero `dt` only validates inputs, and negative
/// `dt` runs backward. Substeps have both signs; do not assume they stay within `dt`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, mismatched slice
/// lengths, nonfinite positions or velocities, negative or nonfinite softening,
/// or nonfinite `dt`, checked in argument order (`acc`: length only).
/// [`Error::NoValue`] from a force evaluation for coincident unsoftened bodies,
/// squared-distance underflow to zero, or nonfinite accelerations.
/// An overflow of a valid input is `Error::NoValue`. After `NoValue`, with `std` (the default) `pos`, `vel` and `acc` are unchanged; without `std` they are not restored and hold the values reached before the error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::triple_jump8;
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[1.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// triple_jump8(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10,
/// ).unwrap();
/// assert!(pos[0][0] > 0.0);
/// assert_eq!(vel, [[1.0, 0.0, 0.0]]); // Exactly unchanged without forces.
/// ```
///
/// # How it fits
///
/// It builds on [`crate::triple_jump6`], which builds on [`crate::yoshida4`]. Use a lower order
/// when the accuracy goal is not strict. Background: [Symplectic
/// integrator](https://en.wikipedia.org/wiki/Symplectic_integrator).
///
/// # See also
///
/// [`crate::triple_jump6`]: sixth order with fewer force evaluations.
/// [`crate::yoshida4`]: fourth order with fewer force evaluations.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/composition.md#triple_jump8`
/// - Yoshida, H. (1990), Construction of higher order symplectic integrators: locator missing; read: none; role: see-also.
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

/// Moves the bodies forward with a fourth-order method of another family. It takes five force
/// calculations for each step.
///
/// Advances by the order-4 Suzuki fractal composition of the DKD leapfrog.
/// # Usage
/// Uses 5 force evaluations per step with negative substeps and merged drifts.
/// Units, scratch memory, input checks, zero steps and negative `dt` follow [`yoshida4`].
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid arguments, in [`yoshida4`] order.
/// Returns [`Error::NoValue`] on failed forces; an overflow of a valid input is `NoValue`; after `NoValue` the state is unchanged with `std` (the default) and not restored without `std`, where it holds the values reached before the error; the scratch is always overwritten.
/// # Examples
/// ```
/// use ricemath_nbody::composition::suzuki4;
/// suzuki4(&[1.0_f64], &mut [[0.0; 3]], &mut [[1.0; 3]],
///         &mut [[0.0; 3]], 0.0, 0.125, 10).unwrap();
/// ```
/// # How it fits
///
/// Compare it with [`crate::yoshida4`], which also has fourth order. [`crate::suzuki6`] repeats
/// the idea for sixth order. Both build on [`crate::leapfrog_dkd`]. Background: [Symplectic
/// integrator](https://en.wikipedia.org/wiki/Symplectic_integrator).
///
/// # See also
/// [`yoshida4`] for fourth order with three force evaluations.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/composition.md#suzuki4`
/// - No outside source is named; the method file holds the derivation.
pub fn suzuki4<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    compose(mu, pos, vel, acc, softening, dt, steps, &S4)
}

/// Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force
/// calculations for each step.
///
/// Advances by the order-6 Suzuki fractal composition of the DKD leapfrog.
/// # Usage
/// Uses 25 force evaluations per step. Arguments and units follow [`suzuki4`].
/// # Errors
/// The validation order, errors and state restore on error follows [`suzuki4`].
/// # Examples
/// ```
/// use ricemath_nbody::composition::suzuki6;
/// suzuki6(&[1.0_f64], &mut [[0.0; 3]], &mut [[1.0; 3]],
///         &mut [[0.0; 3]], 0.0, 0.125, 10).unwrap();
/// ```
/// # How it fits
///
/// It builds on [`crate::suzuki4`]. Compare it with [`crate::triple_jump6`], which also has
/// sixth order, with 9 force calculations for each step. Background: [Symplectic
/// integrator](https://en.wikipedia.org/wiki/Symplectic_integrator).
///
/// # See also
/// [`suzuki4`] for fourth order with five force evaluations.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/composition.md#suzuki6`
/// - No outside source is named; the method file holds the derivation.
pub fn suzuki6<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    compose(mu, pos, vel, acc, softening, dt, steps, &S6)
}

#[rustfmt::skip]
#[path = "generated/composition.rs"]
mod forms;
pub use forms::*;
