//! The second-order symplectic leapfrog integrators: kick-drift-kick (velocity Verlet) and
//! drift-kick-drift.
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

use crate::error::{check_finite, check_len, check_mu, check_softening, check_vectors, no_value};
use crate::gravity::accelerations;
use crate::stages::{drift, kick};
use crate::{Error, Float};

/// Moves the bodies forward in time with a simple, steady method. You need it for a run where
/// you want few force calculations. It kicks, drifts, then kicks again.
///
/// Advances with kick-drift-kick: `v += half * a; x += dt * v; a = a(x); v += half * a`,
/// where `half = dt * T::HALF`. The initial acceleration is evaluated even for zero steps.
///
/// # Usage
///
/// Use for fixed-step second-order integration; use [`crate::leapfrog_dkd`] for the
/// other splitting order, or [`crate::yoshida4`] for fourth order.
/// `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2` (0: test particle).
/// `pos` and `vel` each contain one finite vector per body in `L` and `L/t`;
/// `acc` has that length, in `L/t^2`, and its initial contents are ignored.
/// Softening is finite and nonnegative in `L`; finite `dt` uses `t` and may be zero
/// or negative. `steps` is any `u32`. Avoid coincident unsoftened positions.
/// The initial force is evaluated even for zero `steps` or zero `dt`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, mismatched slice
/// lengths, nonfinite positions or velocities, negative or nonfinite softening,
/// or nonfinite `dt`, checked in argument order (`acc`: length only).
/// [`Error::NoValue`] from force evaluation for coincident unsoftened bodies,
/// squared-distance underflow to zero, or nonfinite accelerations.
/// An overflow of a valid input is `Error::NoValue`. After `NoValue`, with `std` (the default) `pos`, `vel` and `acc` are unchanged; without `std` they are not restored and hold the values reached before the error.
///
/// # Examples
/// ```
/// use ricemath_nbody::leapfrog_kdk;
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// leapfrog_kdk(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.5, 2,
/// )?;
/// assert_eq!(pos, [[2.0, 0.0, 0.0]]); // Exact free motion.
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`crate::leapfrog_dkd`] for the other order of work, [`crate::leapfrog_kdk_compensated`]
/// for very long runs, or [`crate::yoshida4`] for a higher order. Each force calculation is one
/// call of [`crate::accelerations`]. Background: [Leapfrog
/// integration](https://en.wikipedia.org/wiki/Leapfrog_integration).
///
/// # See also
///
/// [`crate::leapfrog_dkd`]: drift-kick-drift with one force evaluation per step.
/// [`crate::yoshida4`]: fourth-order composition.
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
/// Kind: derived. Method: `docs/methods/leapfrog.md#leapfrog_kdk`
/// - No outside source is named; the method file holds the derivation.
pub fn leapfrog_kdk<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("acc", acc.len(), n)?;
    check_softening(softening)?;
    check_finite("dt", dt)?;
    let half = dt * T::HALF;
    let saved = save(&[pos, vel, acc]);
    let run = (|| {
        accelerations(mu, pos, softening, acc)?;
        for _ in 0..steps {
            kick(vel, acc, half);
            drift(pos, vel, dt);
            accelerations(mu, pos, softening, acc)?;
            kick(vel, acc, half);
        }
        Ok(())
    })();
    settle(run, saved, &mut [pos, vel, acc])
}

/// Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts
/// again. Pick it when you want that order of work.
///
/// Advances with drift-kick-drift: `x += half * v; a = a(x); v += dt * a; x += half * v`,
/// where `half = dt * T::HALF`. With zero steps only the input checks run.
///
/// # Usage
///
/// Use for fixed-step second-order integration; use [`crate::leapfrog_kdk`] for the
/// other splitting order, or [`crate::yoshida4`] for fourth order.
/// `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2` (0: test particle).
/// `pos` and `vel` each contain one finite vector per body in `L` and `L/t`;
/// `acc` has that length, in `L/t^2`, and its initial contents are ignored.
/// Softening is finite and nonnegative in `L`; finite `dt` uses `t` and may be zero
/// or negative. `steps` is any `u32`. Avoid coincident unsoftened positions.
/// Zero `steps` only validates inputs; zero `dt` still evaluates forces for each step.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, mismatched slice
/// lengths, nonfinite positions or velocities, negative or nonfinite softening,
/// or nonfinite `dt`, checked in argument order (`acc`: length only).
/// [`Error::NoValue`] from force evaluation for coincident unsoftened bodies,
/// squared-distance underflow to zero, or nonfinite accelerations.
/// An overflow of a valid input is `Error::NoValue`. After `NoValue`, with `std` (the default) `pos`, `vel` and `acc` are unchanged; without `std` they are not restored and hold the values reached before the error.
///
/// # Examples
/// ```
/// use ricemath_nbody::leapfrog_dkd;
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// leapfrog_dkd(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.5, 2,
/// )?;
/// assert_eq!(pos, [[2.0, 0.0, 0.0]]); // Exact free motion.
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`crate::leapfrog_kdk`] for the other order. [`crate::yoshida4`],
/// [`crate::triple_jump6`], [`crate::triple_jump8`], [`crate::suzuki4`] and [`crate::suzuki6`]
/// all combine steps of this kind. Background: [Leapfrog
/// integration](https://en.wikipedia.org/wiki/Leapfrog_integration).
///
/// # See also
///
/// [`crate::leapfrog_kdk`]: kick-drift-kick, with an initial force evaluation.
/// [`crate::yoshida4`]: fourth-order composition of DKD steps.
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
/// Kind: derived. Method: `docs/methods/leapfrog.md#leapfrog_dkd`
/// - No outside source is named; the method file holds the derivation.
pub fn leapfrog_dkd<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("acc", acc.len(), n)?;
    check_softening(softening)?;
    check_finite("dt", dt)?;
    let half = dt * T::HALF;
    let saved = save(&[pos, vel, acc]);
    let run = (|| {
        for _ in 0..steps {
            drift(pos, vel, half);
            accelerations(mu, pos, softening, acc)?;
            kick(vel, acc, dt);
            drift(pos, vel, half);
        }
        Ok(())
    })();
    settle(run, saved, &mut [pos, vel, acc])
}

/// Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long
/// runs. You need it for very many steps.
///
/// Advances with KDK using Kahan summation for every position and velocity update.
///
/// Inputs and their validation order are those of [`leapfrog_kdk`], followed by
/// length and finiteness checks of `pos_c` and `vel_c`, in that order. These are
/// `corr.0` and `corr.1`. Each must have one vector per body. Initialize both to zero at the start of a run and
/// retain their contents across calls to preserve the accumulated corrections.
/// For each update, `y = h * rate - c; s = x + y; c = (s - x) - y; x = s`.
/// The initial force evaluation runs even when `steps` is zero.
///
/// # Usage
///
/// Supply one acceleration workspace and two correction arrays with the same
/// length as the body arrays. Start the correction arrays at zero and retain
/// them across calls. The function updates positions, velocities and corrections
/// in place for the requested number of fixed steps.
///
/// # Errors
/// An overflow of a valid input is `Error::NoValue`; after `NoValue`, with `std` (the default) `pos`, `vel`, `acc` and the corrections are unchanged; without `std` they are not restored and hold the values reached before the error.
/// Returns [`Error::InvalidInput`] for invalid inputs, including compensation
/// arrays with wrong lengths or nonfinite components. Force evaluation errors
/// propagate as [`Error::NoValue`], as in [`leapfrog_kdk`].
///
/// # Examples
///
/// ```
/// use ricemath_nbody::leapfrog::leapfrog_kdk_compensated;
/// let mu = [1.0_f64, 1.0];
/// let mut pos = [[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]];
/// let mut vel = [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]];
/// let mut acc = [[0.0; 3]; 2];
/// let mut pos_c = [[0.0; 3]; 2];
/// let mut vel_c = [[0.0; 3]; 2];
/// leapfrog_kdk_compensated(
///     &mu, &mut pos, &mut vel, &mut acc, (&mut pos_c, &mut vel_c), 0.0, 0.01, 1,
/// )?;
/// assert!(pos[0][1] < 0.0);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Use it in place of [`crate::leapfrog_kdk`] when the run is very long. Use [`crate::energy`]
/// to see whether the rounding loss mattered. Background: [Kahan summation
/// algorithm](https://en.wikipedia.org/wiki/Kahan_summation_algorithm).
///
/// # See also
///
/// [`leapfrog_kdk`] uses the same stages without compensation arrays.
/// [`leapfrog_dkd`] uses the drift-kick-drift order.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; `acc` in `L/t^2`; `dt` in
/// `t`; `steps` is a count. The state keeps its units. The correction arrays `corr` take the units
/// of `pos` and `vel`.
///
/// # Domain
///
/// All slices have the same nonzero length; `mu` is finite and nonnegative; positions and
/// velocities are finite; `softening` is finite and nonnegative; `dt` is finite and may be zero or
/// negative; `steps` is any `u32`. The correction arrays have the body length and finite
/// components.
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
/// Kind: algorithm. Method: `docs/methods/leapfrog.md#leapfrog_kdk_compensated`
/// - No outside source is named; the method file holds the derivation.
/// - Open gap: no source was read for the compensated summation
pub fn leapfrog_kdk_compensated<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    corr: (&mut [[T; 3]], &mut [[T; 3]]),
    softening: T,
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    let (pos_c, vel_c) = corr;
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("acc", acc.len(), n)?;
    check_softening(softening)?;
    check_finite("dt", dt)?;
    check_vectors("pos_c", pos_c, n)?;
    check_vectors("vel_c", vel_c, n)?;
    let half = dt * T::HALF;
    let saved = save(&[pos, vel, acc, pos_c, vel_c]);
    let run = (|| {
        accelerations(mu, pos, softening, acc)?;
        for _ in 0..steps {
            compensated_update(vel, acc, vel_c, half);
            compensated_update(pos, vel, pos_c, dt);
            accelerations(mu, pos, softening, acc)?;
            compensated_update(vel, acc, vel_c, half);
        }
        Ok(())
    })();
    settle(run, saved, &mut [pos, vel, acc, pos_c, vel_c])
}

/// Copies the state slices, so that an overflow can leave the caller's state unchanged.
///
/// Without the feature `std` the crate allocates nothing, so nothing is saved and the state is
/// not restored after an overflow (the error is still `NoValue`).
#[cfg(feature = "std")]
pub(crate) fn save<T: Float>(parts: &[&[[T; 3]]]) -> Vec<Vec<[T; 3]>> {
    parts.iter().map(|p| p.to_vec()).collect()
}

/// No saved state without `std`.
#[cfg(not(feature = "std"))]
pub(crate) fn save<T: Float>(_parts: &[&[[T; 3]]]) -> core::marker::PhantomData<T> {
    core::marker::PhantomData
}

#[cfg(feature = "std")]
type Saved<T> = Vec<Vec<[T; 3]>>;
#[cfg(not(feature = "std"))]
type Saved<T> = core::marker::PhantomData<T>;

/// Ends an integration. An overflow of a valid input (an error from the checks of the forces after
/// a step, or a nonfinite position or velocity at the end) is `NoValue`, and every part goes back
/// to the saved text, so a failed call changes nothing. The first two parts are `pos` and `vel`.
pub(crate) fn settle<T: Float>(
    run: Result<(), Error>,
    saved: Saved<T>,
    parts: &mut [&mut [[T; 3]]],
) -> Result<(), Error> {
    let run = run.map_err(|e| match e {
        Error::InvalidInput { .. } => no_value("a step overflowed the range of the type"),
        e => e,
    });
    let run = run.and_then(|()| {
        let ok = parts
            .iter()
            .take(2)
            .all(|p| p.iter().flatten().all(|c| c.is_finite()));
        if ok {
            Ok(())
        } else {
            Err(no_value("a step overflowed the range of the type"))
        }
    });
    #[cfg(feature = "std")]
    if run.is_err() {
        for (part, old) in parts.iter_mut().zip(saved) {
            part.copy_from_slice(&old);
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (saved, &parts);
    run
}

fn compensated_update<T: Float>(
    values: &mut [[T; 3]],
    rates: &[[T; 3]],
    corrections: &mut [[T; 3]],
    h: T,
) {
    for ((value, rate), correction) in values.iter_mut().zip(rates).zip(corrections) {
        for ((x, &v), c) in value.iter_mut().zip(rate).zip(correction) {
            let y = h * v - *c;
            let s = *x + y;
            *c = (s - *x) - y;
            *x = s;
        }
    }
}

#[rustfmt::skip]
#[path = "generated/leapfrog.rs"]
mod forms;
pub use forms::*;
