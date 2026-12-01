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

use crate::error::{check_finite, check_len, check_mu, check_softening, check_vectors};
use crate::gravity::accelerations;
use crate::stages::{drift, kick};
use crate::{Error, Float};

/// Advances with kick-drift-kick: `v += half * a; x += dt * v; a = a(x); v += half * a`,
/// where `half = dt * T::HALF`. The initial acceleration is evaluated even for zero steps.
///
/// `mu` must be nonempty, finite and nonnegative. Positions and velocities must be finite
/// and have the same length as `mu`; `acc` must have that length (its contents are ignored).
/// Softening must be finite and nonnegative. `dt` must be finite; zero and negative values
/// are allowed, and `steps` may be any `u32`. Checks follow argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or propagates [`Error::NoValue`]
/// from a force evaluation, including coincident bodies with zero softening.
///
/// # Example
/// ```
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// ricemath_nbody::leapfrog::leapfrog_kdk(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.5, 2,
/// )?;
/// assert_eq!(pos, [[2.0, 0.0, 0.0]]); // Exact free motion.
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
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
    accelerations(mu, pos, softening, acc)?;
    for _ in 0..steps {
        kick(vel, acc, half);
        drift(pos, vel, dt);
        accelerations(mu, pos, softening, acc)?;
        kick(vel, acc, half);
    }
    Ok(())
}

/// Advances with drift-kick-drift: `x += half * v; a = a(x); v += dt * a; x += half * v`,
/// where `half = dt * T::HALF`. With zero steps only the input checks run.
///
/// `mu` must be nonempty, finite and nonnegative. Positions and velocities must be finite
/// and have the same length as `mu`; `acc` must have that length (its contents are ignored).
/// Softening must be finite and nonnegative. `dt` must be finite; zero and negative values
/// are allowed, and `steps` may be any `u32`. Checks follow argument order.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid input, or propagates [`Error::NoValue`]
/// from a force evaluation, including coincident bodies with zero softening.
///
/// # Example
/// ```
/// let mut pos = [[0.0_f64; 3]];
/// let mut vel = [[2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]];
/// ricemath_nbody::leapfrog::leapfrog_dkd(
///     &[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.5, 2,
/// )?;
/// assert_eq!(pos, [[2.0, 0.0, 0.0]]); // Exact free motion.
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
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
    for _ in 0..steps {
        drift(pos, vel, half);
        accelerations(mu, pos, softening, acc)?;
        kick(vel, acc, dt);
        drift(pos, vel, half);
    }
    Ok(())
}

/// Advances with KDK using Kahan summation for every position and velocity update.
///
/// Inputs and their validation order are those of [`leapfrog_kdk`], followed by
/// length and finiteness checks of `pos_c` and `vel_c`, in that order. Each must
/// have one vector per body. Initialize both to zero at the start of a run and
/// retain their contents across calls to preserve the accumulated corrections.
/// For each update, `y = h * rate - c; s = x + y; c = (s - x) - y; x = s`.
/// The initial force evaluation runs even when `steps` is zero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, including compensation
/// arrays with wrong lengths or nonfinite components. Force evaluation errors
/// propagate as [`Error::NoValue`], as in [`leapfrog_kdk`].
pub fn leapfrog_kdk_compensated<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    pos_c: &mut [[T; 3]],
    vel_c: &mut [[T; 3]],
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
    check_vectors("pos_c", pos_c, n)?;
    check_vectors("vel_c", vel_c, n)?;
    let half = dt * T::HALF;
    accelerations(mu, pos, softening, acc)?;
    for _ in 0..steps {
        compensated_update(vel, acc, vel_c, half);
        compensated_update(pos, vel, pos_c, dt);
        accelerations(mu, pos, softening, acc)?;
        compensated_update(vel, acc, vel_c, half);
    }
    Ok(())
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
