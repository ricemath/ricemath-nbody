//! The two stages of every splitting integrator of the crate (design point N7 of `PLAN.md`):
//! the kick `v = v + h a` and the drift `x = x + h v`, each part with this operation order.
//!
//! The functions do not check their inputs: they pair the entries of the two slices in order
//! and stop at the end of the shorter slice. The integrators check the slices first.

use crate::float::Float;

/// The kick: `vel[i] = vel[i] + h acc[i]`, each part.
///
/// # Usage
///
/// Use to build a splitting step with fixed accelerations; use [`crate::leapfrog_kdk`]
/// for a complete integrator with input checks and force evaluations.
/// `vel` uses `L/t`, `acc` uses `L/t^2`, and the signed interval `h` uses `t`.
/// Supply finite values and matching slice lengths for a complete stage.
/// Inputs are unchecked: only paired entries up to the shorter length are updated,
/// and nonfinite arithmetic is not reported. Do not mistake this for a force evaluation.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::stages::kick;
/// let mut vel = [[1.0_f64, 0.0, 0.0]];
/// kick(&mut vel, &[[2.0, 0.0, 0.0]], 0.5);
/// assert_eq!(vel, [[2.0, 0.0, 0.0]]); // Exact velocity increment.
/// ```
///
/// # See also
///
/// [`drift`]: advances positions with fixed velocities.
/// [`crate::accelerations`]: computes the accelerations supplied to a kick.
/// [`crate::leapfrog_kdk`]: combines checked kicks and drifts.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: `vel[i] + h
/// acc[i]` for each `i` below the shorter slice length; later entries of `vel` stay unchanged. A
/// nonfinite input or an overflow writes a nonfinite part into `vel` without report.
///
/// # Units
///
/// `vel` in `L/t`; `acc` in `L/t^2`; `h` in `t`.
///
/// # Domain
///
/// No input is checked. A complete stage needs finite values and slices of the same length.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/stages.md#kick`
/// - No outside source is named; the method file holds the derivation.
pub fn kick<T: Float>(vel: &mut [[T; 3]], acc: &[[T; 3]], h: T) {
    for (v, a) in vel.iter_mut().zip(acc) {
        for (vc, &ac) in v.iter_mut().zip(a) {
            *vc = *vc + h * ac;
        }
    }
}

/// The drift: `pos[i] = pos[i] + h vel[i]`, each part.
///
/// # Usage
///
/// Use to build a splitting step with fixed velocities; use [`crate::leapfrog_dkd`]
/// for a complete integrator with input checks and force evaluations.
/// `pos` uses `L`, `vel` uses `L/t`, and the signed interval `h` uses `t`.
/// Supply finite values and matching slice lengths for a complete stage.
/// Inputs are unchecked: only paired entries up to the shorter length are updated,
/// and nonfinite arithmetic is not reported. A drift alone does not apply gravity.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::stages::drift;
/// let mut pos = [[0.0_f64; 3]];
/// drift(&mut pos, &[[2.0, 0.0, 0.0]], 0.5);
/// assert_eq!(pos, [[1.0, 0.0, 0.0]]); // Exact position increment.
/// ```
///
/// # See also
///
/// [`kick`]: advances velocities with fixed accelerations.
/// [`crate::leapfrog_dkd`]: combines checked drifts and kicks.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: `pos[i] + h
/// vel[i]` for each `i` below the shorter slice length; later entries of `pos` stay unchanged. A
/// nonfinite input or an overflow writes a nonfinite part into `pos` without report.
///
/// # Units
///
/// `pos` in `L`; `vel` in `L/t`; `h` in `t`.
///
/// # Domain
///
/// No input is checked. A complete stage needs finite values and slices of the same length.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/stages.md#drift`
/// - No outside source is named; the method file holds the derivation.
pub fn drift<T: Float>(pos: &mut [[T; 3]], vel: &[[T; 3]], h: T) {
    for (p, v) in pos.iter_mut().zip(vel) {
        for (pc, &vc) in p.iter_mut().zip(v) {
            *pc = *pc + h * vc;
        }
    }
}

#[rustfmt::skip]
#[path = "generated/stages.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{drift, kick};

    #[test]
    fn kick_and_drift() {
        let mut v = [[1.0_f64, 2.0, 3.0], [0.0, 0.0, 0.0]];
        kick(&mut v, &[[2.0, 0.0, -2.0], [1.0, 1.0, 1.0]], 0.5);
        assert_eq!(v, [[2.0, 2.0, 2.0], [0.5, 0.5, 0.5]]);
        let mut x = [[0.0_f32, 1.0, 2.0]];
        drift(&mut x, &[[4.0, 4.0, -4.0]], 0.25);
        assert_eq!(x, [[1.0, 2.0, 1.0]]);
    }
}
