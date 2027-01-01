//! The conserved quantities and the center of mass of the system: momentum, angular momentum,
//! the center of mass (position and velocity) and the move to the center-of-mass frame.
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
//! Inertia diagnostics use the same total and weighted center sums as N9, then a
//! second pass in body order with `d = pos - R`, `u = vel - V`. Dots evaluate
//! `(d0*u0 + d1*u1) + d2*u2`. The scalar accumulates `s + mu * dot(d,d)`;
//! the rate accumulates `s + mu * dot(d,u)`, then returns `2*s`. Each tensor
//! entry accumulates `s + mu * (diagonal - da*db)`, where diagonal is `dot(d,d)`
//! on the diagonal and zero otherwise. These quantities include a factor of G
//! (N2). Their oracle rows are in `tests/data/inertia{,_f32}.tsv`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, the functions of the same names;
//! no `args`; result vectors: `momentum` and `angular_momentum` the 3 parts,
//! `center_of_mass` `[rx, ry, rz, vx, vy, vz]`, `to_center_of_mass_frame` per body
//! `[x, y, z, vx, vy, vz]` (`tests/common/mod.rs`, `flat`).

use crate::error::{Error, check_mu, check_vectors, no_value};
use crate::float::Float;
use crate::vector::{add, cross, dot, scale, sub};

/// Tells you the total push of the system in each direction. You need it to check that a run
/// does not drift.
///
/// `G` times the momentum: `sum_i mu_i vel_i`, summed in body order.
///
/// # Usage
///
/// Use to monitor linear momentum; use [`crate::angular_momentum`] for rotation
/// or [`crate::center_of_mass`] for the bulk velocity.
/// `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2`; `vel` has one
/// finite vector per body in `L/t`. Zero-mass test particles contribute zero.
/// The result is `G` times momentum in `L^4/t^3`; divide by `G` for momentum.
/// Keep products and sums within the type's range: an overflow of a valid input is `Error::NoValue`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, then for `vel`
/// with a wrong length or nonfinite component.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::momentum;
/// let p = momentum(&[2.0_f64], &[[1.0, -2.0, 0.5]]).unwrap();
/// assert_eq!(p, [2.0, -4.0, 1.0]); // Exact products.
/// ```
///
/// # How it fits
///
/// Check it next to [`crate::energy`] and [`crate::angular_momentum`].
/// [`crate::center_of_mass`] gives the same sum as a velocity.
/// [`crate::to_center_of_mass_frame`] makes it zero. Background:
/// [Momentum](https://en.wikipedia.org/wiki/Momentum).
///
/// # See also
///
/// [`crate::angular_momentum`]: angular rather than linear momentum.
/// [`crate::center_of_mass`]: mass-weighted position and velocity.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `vel` in `L/t`; the result (`G` times momentum) in `L^4/t^3`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#momentum`
/// - No outside source is named; the method file holds the derivation.
pub fn momentum<T: Float>(mu: &[T], vel: &[[T; 3]]) -> Result<[T; 3], Error> {
    check_mu(mu)?;
    check_vectors("vel", vel, mu.len())?;
    let mut p = [T::ZERO; 3];
    for (&m, &v) in mu.iter().zip(vel) {
        p = add(p, scale(m, v));
    }
    Ok(p)
}

/// Tells you how much the system spins about the origin. You need it to check that a run keeps
/// its spin.
///
/// `G` times the angular momentum: `sum_i mu_i (pos_i x vel_i)`.
///
/// # Usage
///
/// Use to monitor angular momentum about the coordinate origin; use
/// [`crate::momentum`] for linear momentum. `mu = G m` is nonempty, finite and
/// nonnegative in `L^3/t^2`; `pos` and `vel` each contain one finite vector per
/// body in `L` and `L/t`. Zero-mass test particles contribute zero.
/// The result is `G` times angular momentum in `L^5/t^3`.
/// Choose the origin consistently; use [`crate::to_center_of_mass_frame`] for the
/// center-of-mass origin. Overflow of products or sums is not reported.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, then for `pos`
/// or `vel` with a wrong length or nonfinite component, in that order.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::angular_momentum;
/// let l = angular_momentum(&[2.0_f64], &[[1.0, 0.0, 0.0]], &[[0.0, 3.0, 0.0]])
///     .unwrap();
/// assert_eq!(l, [0.0, 0.0, 6.0]); // Exact products and sums.
/// ```
///
/// # How it fits
///
/// Check it next to [`crate::momentum`] and [`crate::energy`]. Call
/// [`crate::to_center_of_mass_frame`] first to measure the spin about the balance point.
/// Background: [Angular momentum](https://en.wikipedia.org/wiki/Angular_momentum).
///
/// # See also
///
/// [`crate::momentum`]: linear momentum.
/// [`crate::to_center_of_mass_frame`]: shifts the origin and bulk velocity.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; `vel` in `L/t`; the result (`G` times angular momentum)
/// in `L^5/t^3`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#angular_momentum`
/// - No outside source is named; the method file holds the derivation.
pub fn angular_momentum<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<[T; 3], Error> {
    check_mu(mu)?;
    check_vectors("pos", pos, mu.len())?;
    check_vectors("vel", vel, mu.len())?;
    let mut h = [T::ZERO; 3];
    for ((&m, &r), &v) in mu.iter().zip(pos).zip(vel) {
        h = add(h, scale(m, cross(r, v)));
    }
    finite_vec(h, "the angular momentum is not finite")?;
    Ok(h)
}

/// Tells you the balance point of the system and how fast it moves. You need it to know where
/// the system is as a whole.
///
/// The center-of-mass position and velocity, `[sum mu_i pos_i / M, sum mu_i vel_i / M]`.
///
/// # Usage
///
/// Use to obtain the bulk position and velocity without changing the system;
/// use [`crate::to_center_of_mass_frame`] to subtract them in place.
/// `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2`; its total must
/// be positive. `pos` and `vel` have one finite vector per body in `L` and `L/t`.
/// Returns `[position, velocity]` in those same units, without a factor of `G`.
/// An all-test-particle system has no center of mass. Keep weighted sums within
/// the type's range; an overflow of a valid input is `Error::NoValue`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, then for `pos`
/// or `vel` with a wrong length or nonfinite component, in that order.
/// [`Error::NoValue`] if the total mass is zero (all bodies are test particles).
///
/// # Examples
///
/// ```
/// use ricemath_nbody::center_of_mass;
/// let c = center_of_mass(&[1.0_f64, 1.0],
///     &[[0.0, 0.0, 0.0], [2.0, 4.0, 6.0]], &[[1.0, 0.0, 0.0]; 2]).unwrap();
/// assert_eq!(c, [[1.0, 2.0, 3.0], [1.0, 0.0, 0.0]]); // Exact means.
/// ```
///
/// # How it fits
///
/// [`crate::to_center_of_mass_frame`] uses it to shift a system. [`crate::momentum`] is the
/// same sum without the division. [`crate::to_jacobi`] also gives the center of mass, as entry
/// 0. Background: [Center of mass](https://en.wikipedia.org/wiki/Center_of_mass).
///
/// # See also
///
/// [`crate::to_center_of_mass_frame`]: subtracts the bulk position and velocity.
/// [`crate::momentum`]: returns the mass-weighted velocity sum without division.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and the returned position in `L`; `vel` and the returned velocity
/// in `L/t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. The total
/// of `mu` is positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#center_of_mass`
/// - No outside source is named; the method file holds the derivation.
pub fn center_of_mass<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<[[T; 3]; 2], Error> {
    check_mu(mu)?;
    check_vectors("pos", pos, mu.len())?;
    check_vectors("vel", vel, mu.len())?;
    let mut total = T::ZERO;
    for &m in mu {
        total = total + m;
    }
    if total == T::ZERO {
        return Err(no_value("the total mass is zero"));
    }
    let (mut s, mut p) = ([T::ZERO; 3], [T::ZERO; 3]);
    for ((&m, &r), &v) in mu.iter().zip(pos).zip(vel) {
        s = add(s, scale(m, r));
        p = add(p, scale(m, v));
    }
    let out = [s.map(|x| x / total), p.map(|x| x / total)];
    finite_vec(out[0], "the center of mass is not finite")?;
    finite_vec(out[1], "the center-of-mass velocity is not finite")?;
    Ok(out)
}

/// Moves the system so that its balance point sits at the origin and does not move. You need it
/// before you compare runs.
///
/// Moves the system to its center-of-mass frame: `pos_i -= R`, `vel_i -= V`.
///
/// # Usage
///
/// Use to remove bulk translation and velocity in place; use [`crate::center_of_mass`]
/// to inspect them without changing the state. `mu = G m` is nonempty, finite and
/// nonnegative in `L^3/t^2`, with positive total. `pos` and `vel` each contain one
/// finite vector per body in `L` and `L/t`, and retain those units after the move.
/// All-test-particle systems have no mass frame. The same offsets are subtracted
/// from test particles too. Keep weighted sums within the type's range;
/// an overflow of a valid input is `Error::NoValue`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, then for `pos`
/// or `vel` with a wrong length or nonfinite component, in that order.
/// [`Error::NoValue`] if the total mass is zero. On any error both slices are unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::to_center_of_mass_frame;
/// let mut pos = [[2.0_f64, 4.0, 6.0]];
/// let mut vel = [[1.0_f64, 2.0, 3.0]];
/// to_center_of_mass_frame(&[1.0], &mut pos, &mut vel).unwrap();
/// assert_eq!(pos, [[0.0; 3]]); // Exact subtraction of the single body center.
/// assert_eq!(vel, [[0.0; 3]]);
/// ```
///
/// # How it fits
///
/// Call it once before the first step of a run. It uses [`crate::center_of_mass`] inside.
/// Afterwards [`crate::momentum`] is zero up to rounding. Background: [Center-of-momentum
/// frame](https://en.wikipedia.org/wiki/Center-of-momentum_frame).
///
/// # See also
///
/// [`crate::center_of_mass`]: inspects the center without modifying slices.
/// [`crate::to_jacobi`]: uses a different origin for each later body.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L` and `vel` in `L/t`, before and after the move.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. The total
/// of `mu` is positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#to_center_of_mass_frame`
/// - No outside source is named; the method file holds the derivation.
pub fn to_center_of_mass_frame<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
) -> Result<(), Error> {
    let [r, v] = center_of_mass(mu, pos, vel)?;
    // Check every shifted value before the first write, so an error leaves the state unchanged.
    for (pi, vi) in pos.iter().zip(vel.iter()) {
        finite_vec(sub(*pi, r), "a shifted position is not finite")?;
        finite_vec(sub(*vi, v), "a shifted velocity is not finite")?;
    }
    for (pi, vi) in pos.iter_mut().zip(vel) {
        *pi = sub(*pi, r);
        *vi = sub(*vi, v);
    }
    Ok(())
}

/// Tells you how spread out the mass is around the balance point. You need it to see if the
/// system grows or shrinks.
///
/// `G` times the scalar moment of inertia about the center of mass.
///
/// # Usage
/// Returns `sum mu_i |pos_i - R|^2` in `L^5/t^2`. Inputs have the same
/// requirements as [`center_of_mass`], with positive total mass. Keep weighted
/// sums and products within the type's range; an overflow of a valid input is `Error::NoValue`.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu`, then invalid `pos`.
/// [`Error::NoValue`] if the total mass is zero.
/// # Examples
/// ```
/// use ricemath_nbody::invariants::moment_of_inertia;
/// let i = moment_of_inertia(&[1.0_f64; 2], &[[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]])?;
/// assert_eq!(i, 2.0); // Exact centered squares.
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
/// # How it fits
///
/// [`crate::moment_of_inertia_rate`] is its rate of change. [`crate::inertia_tensor`] is the
/// same idea as a 3 by 3 table. Both use [`crate::center_of_mass`] inside. Background: [Moment
/// of inertia](https://en.wikipedia.org/wiki/Moment_of_inertia).
///
/// # See also
/// [`moment_of_inertia_rate`], [`inertia_tensor`].
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; the result in `L^5/t^2`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. The total
/// of `mu` is positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#moment_of_inertia`
/// - No outside source is named; the method file holds the derivation.
pub fn moment_of_inertia<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error> {
    let [center, _] = center_of_mass(mu, pos, pos)?;
    let mut result = T::ZERO;
    for (&m, &r) in mu.iter().zip(pos) {
        let d = sub(r, center);
        result = result + m * dot(d, d);
    }
    if !result.is_finite() {
        return Err(no_value("the moment of inertia is not finite"));
    }
    Ok(result)
}

/// Tells you how fast the spread of the mass changes. You need it to see if the system expands
/// or falls in.
///
/// `G` times the time derivative of the scalar moment about the center of mass.
///
/// # Usage
/// Returns `2 sum mu_i (pos_i - R).(vel_i - V)` in `L^5/t^3`.
/// Inputs follow [`center_of_mass`]. Keep arithmetic within the type's range;
/// an overflow of a valid input is `Error::NoValue`. The sign measures expansion or contraction.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu`, then `pos`, then `vel`.
/// [`Error::NoValue`] if the total mass is zero.
/// # Examples
/// ```
/// use ricemath_nbody::invariants::moment_of_inertia_rate;
/// let r = [[-1.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0]];
/// assert_eq!(moment_of_inertia_rate(&[1.0; 2], &r, &r)?, 4.0); // Exact products.
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
/// # How it fits
///
/// Use it with [`crate::moment_of_inertia`] and [`crate::virial_ratio`] to see if a system
/// expands or collapses. Background: [Dot product](https://en.wikipedia.org/wiki/Dot_product).
///
/// # See also
/// [`moment_of_inertia`], [`center_of_mass`].
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; `vel` in `L/t`; the result in `L^5/t^3`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. The total
/// of `mu` is positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#moment_of_inertia_rate`
/// - No outside source is named; the method file holds the derivation.
pub fn moment_of_inertia_rate<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<T, Error> {
    let [center, bulk] = center_of_mass(mu, pos, vel)?;
    let mut result = T::ZERO;
    for ((&m, &r), &v) in mu.iter().zip(pos).zip(vel) {
        result = result + m * dot(sub(r, center), sub(v, bulk));
    }
    let rate = T::TWO * result;
    if !rate.is_finite() {
        return Err(no_value("the moment of inertia rate is not finite"));
    }
    Ok(rate)
}

/// Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the
/// system is stretched.
///
/// `G` times the symmetric inertia tensor about the center of mass.
///
/// # Usage
/// Returns `sum mu_i (|d_i|^2 delta_ab - d_ia d_ib)`, `d_i = pos_i - R`,
/// as three rows, in `L^5/t^2`. Inputs follow [`moment_of_inertia`].
/// Keep products and sums within the type's range; an overflow of a valid input is `Error::NoValue`.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu`, then invalid `pos`.
/// [`Error::NoValue`] if the total mass is zero.
/// # Examples
/// ```
/// use ricemath_nbody::invariants::inertia_tensor;
/// let t = inertia_tensor(&[1.0_f64; 2], &[[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]])?;
/// assert_eq!(t, [[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]]);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
/// # How it fits
///
/// Use it instead of [`crate::moment_of_inertia`] when the direction matters. Both use
/// [`crate::center_of_mass`] inside. Background: [Moment of
/// inertia](https://en.wikipedia.org/wiki/Moment_of_inertia).
///
/// # See also
/// [`moment_of_inertia`], [`moment_of_inertia_rate`].
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; each tensor entry in `L^5/t^2`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. The total
/// of `mu` is positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so products and
/// sums of large inputs reach infinity sooner in `f32`; an overflow of a valid input is `Error::NoValue`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/invariants.md#inertia_tensor`
/// - No outside source is named; the method file holds the derivation.
pub fn inertia_tensor<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<[[T; 3]; 3], Error> {
    let [center, _] = center_of_mass(mu, pos, pos)?;
    let mut tensor = [[T::ZERO; 3]; 3];
    for (&m, &r) in mu.iter().zip(pos) {
        let d = sub(r, center);
        let d2 = dot(d, d);
        for (i, (a, row)) in d.into_iter().zip(&mut tensor).enumerate() {
            for (j, (b, entry)) in d.into_iter().zip(row).enumerate() {
                let diagonal = if i == j { d2 } else { T::ZERO };
                *entry = *entry + m * (diagonal - a * b);
            }
        }
    }
    for row in tensor {
        finite_vec(row, "the inertia tensor is not finite")?;
    }
    Ok(tensor)
}

/// Gives `NoValue` when a component of `v` is not finite (an overflow of a valid input).
fn finite_vec<T: Float>(v: [T; 3], why: &'static str) -> Result<(), Error> {
    if v.iter().all(|c| c.is_finite()) {
        Ok(())
    } else {
        Err(no_value(why))
    }
}

include!("invariants_u.rs");

#[rustfmt::skip]
#[path = "generated/invariants.rs"]
mod forms;
pub use forms::*;
