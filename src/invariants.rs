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
use crate::uncertain::{Measured, Unavailable, Uncertain, UncertainError, Warning, warn};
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

// Copy nominal inputs into caller-owned work memory; no allocation or perturbation.
fn measured_values<T: Float>(input: &[Measured<T>], out: &mut [T]) -> Result<(), UncertainError> {
    if input.len() != out.len() {
        return Err(crate::error::invalid("work", "length differs from measured input").into());
    }
    for (m, slot) in input.iter().zip(out) {
        *slot = m.value();
    }
    Ok(())
}

fn measured_vectors<T: Float>(
    input: &[[Measured<T>; 3]],
    out: &mut [[T; 3]],
) -> Result<(), UncertainError> {
    if input.len() != out.len() {
        return Err(crate::error::invalid("work", "length differs from measured input").into());
    }
    for (m, slot) in input.iter().zip(out) {
        *slot = m.map(|x| x.value());
    }
    Ok(())
}

fn mass_warning<T: Float>(mu: &[Measured<T>]) -> Option<Warning> {
    mu.iter()
        .any(|m| m.value().to_f64() - 2.0 * m.std_dev().to_f64() < 0.0)
        .then(|| warn("mu"))
}

fn add_error<T: Float>(sd: &mut f64, derivative: f64, input: Measured<T>) {
    // Exact inputs add nothing, including when their derivative overflows.
    if input.std_dev() > T::ZERO {
        *sd = libm::hypot(*sd, derivative * input.std_dev().to_f64());
    }
}

fn invariant_result<T: Float>(
    value: T,
    sd: f64,
    warning: Option<Warning>,
) -> Result<Uncertain<T>, UncertainError> {
    let rounded = T::from_f64(sd);
    if !value.is_finite() || !rounded.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the invariant or its standard deviation is not finite",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev: rounded,
        warning,
    })
}

fn vector_results<T: Float>(
    value: [T; 3],
    sd: [f64; 3],
    warning: Option<Warning>,
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let [x, y, z] = value;
    let [sx, sy, sz] = sd;
    Ok([
        invariant_result(x, sx, warning)?,
        invariant_result(y, sy, warning)?,
        invariant_result(z, sz, warning)?,
    ])
}

/// First-order independent uncertainty of [`momentum`].
///
/// # Usage
/// One measured value per input field; caller work slices have the corresponding input lengths.
/// Work slices receive nominal values, including on an error. Outputs are marginal standard deviations;
/// shared mass inputs can correlate different output components.
///
/// # Units
/// Values and standard deviations have the same units as [`momentum`].
///
/// # Domain
/// The nominal inputs satisfy [`momentum`]. Inputs are independent measured values.
///
/// # Float types
/// Supports f32 and f64; nominal values retain the bits of the plain call.
///
/// # Precision
/// Analytic derivatives are accumulated with libm hypot in f64 and rounded once to T.
/// This is first-order propagation and requires small errors relative to curvature scales.
///
/// # Errors
/// The plain function rejects invalid nominal inputs. Work lengths must match input lengths.
/// A nonfinite value or propagated standard deviation is unavailable.
///
/// # Examples
/// ```
/// use ricemath_nbody::invariants::momentum_u;
/// use ricemath_nbody::uncertain::Measured;
/// let mu = [Measured::exact(1.0_f64)];
/// let x = [[Measured::exact(0.0); 3]];
/// let (mut mw, mut rw, mut vw) = ([0.0], [[0.0; 3]], [[0.0; 3]]);
/// let result = momentum_u(&mu, &x, &mut mw, &mut vw)?;
/// # let _ = result;
/// # Ok::<(), ricemath_nbody::uncertain::UncertainError>(())
/// ```
///
/// # See also
/// [`momentum`] for the plain value.
///
/// # References
///
/// Same as `momentum`; see its sources.
pub fn momentum_u<T: Float>(
    mu: &[Measured<T>],
    vel: &[[Measured<T>; 3]],
    mu_work: &mut [T],
    vel_work: &mut [[T; 3]],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    measured_values(mu, mu_work)?;
    measured_vectors(vel, vel_work)?;
    let value = momentum(mu_work, vel_work)?;
    let mut sd = [0.0; 3];
    for (m, v) in mu.iter().zip(vel) {
        for (s, vi) in sd.iter_mut().zip(v) {
            add_error(s, vi.value().to_f64(), *m);
            add_error(s, m.value().to_f64(), *vi);
        }
    }
    vector_results(value, sd, mass_warning(mu))
}

/// First-order independent uncertainty of [`angular_momentum`].
///
/// # Usage
/// One measured value per input field; caller work slices have the corresponding input lengths.
/// Work slices receive nominal values, including on an error. Outputs are marginal standard deviations;
/// shared mass inputs can correlate different output components.
///
/// # Units
/// Values and standard deviations have the same units as [`angular_momentum`].
///
/// # Domain
/// The nominal inputs satisfy [`angular_momentum`]. Inputs are independent measured values.
///
/// # Float types
/// Supports f32 and f64; nominal values retain the bits of the plain call.
///
/// # Precision
/// Analytic derivatives are accumulated with libm hypot in f64 and rounded once to T.
/// This is first-order propagation and requires small errors relative to curvature scales.
///
/// # Errors
/// The plain function rejects invalid nominal inputs. Work lengths must match input lengths.
/// A nonfinite value or propagated standard deviation is unavailable.
///
/// # Examples
/// ```
/// use ricemath_nbody::invariants::angular_momentum_u;
/// use ricemath_nbody::uncertain::Measured;
/// let mu = [Measured::exact(1.0_f64)];
/// let x = [[Measured::exact(0.0); 3]];
/// let (mut mw, mut rw, mut vw) = ([0.0], [[0.0; 3]], [[0.0; 3]]);
/// let result = angular_momentum_u(&mu, &x, &x, &mut mw, &mut rw, &mut vw)?;
/// # let _ = result;
/// # Ok::<(), ricemath_nbody::uncertain::UncertainError>(())
/// ```
///
/// # See also
/// [`angular_momentum`] for the plain value.
///
/// # References
///
/// Same as `angular_momentum`; see its sources.
pub fn angular_momentum_u<T: Float>(
    mu: &[Measured<T>],
    pos: &[[Measured<T>; 3]],
    vel: &[[Measured<T>; 3]],
    mu_work: &mut [T],
    pos_work: &mut [[T; 3]],
    vel_work: &mut [[T; 3]],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    measured_values(mu, mu_work)?;
    measured_vectors(pos, pos_work)?;
    measured_vectors(vel, vel_work)?;
    let value = angular_momentum(mu_work, pos_work, vel_work)?;
    let mut sd = [0.0; 3];
    for ((m, r), v) in mu.iter().zip(pos).zip(vel) {
        let [rx, ry, rz] = *r;
        let [vx, vy, vz] = *v;
        let terms = [(ry, rz, vy, vz), (rz, rx, vz, vx), (rx, ry, vx, vy)];
        for (s, (a, b, c, d)) in sd.iter_mut().zip(terms) {
            let mass = m.value().to_f64();
            add_error(
                s,
                a.value().to_f64() * d.value().to_f64() - b.value().to_f64() * c.value().to_f64(),
                *m,
            );
            add_error(s, mass * d.value().to_f64(), a);
            add_error(s, -mass * c.value().to_f64(), b);
            add_error(s, -mass * b.value().to_f64(), c);
            add_error(s, mass * a.value().to_f64(), d);
        }
    }
    vector_results(value, sd, mass_warning(mu))
}

/// First-order independent uncertainty of [`center_of_mass`].
///
/// # Usage
/// One measured value per input field; caller work slices have the corresponding input lengths.
/// Work slices receive nominal values, including on an error. Outputs are marginal standard deviations;
/// shared mass inputs can correlate different output components.
///
/// # Units
/// Values and standard deviations have the same units as [`center_of_mass`].
///
/// # Domain
/// The nominal inputs satisfy [`center_of_mass`]. Inputs are independent measured values.
///
/// # Float types
/// Supports f32 and f64; nominal values retain the bits of the plain call.
///
/// # Precision
/// Analytic derivatives are accumulated with libm hypot in f64 and rounded once to T.
/// This is first-order propagation and requires small errors relative to curvature scales.
///
/// # Errors
/// The plain function rejects invalid nominal inputs. Work lengths must match input lengths.
/// A nonfinite value or propagated standard deviation is unavailable.
///
/// # Examples
/// ```
/// use ricemath_nbody::invariants::center_of_mass_u;
/// use ricemath_nbody::uncertain::Measured;
/// let mu = [Measured::exact(1.0_f64)];
/// let x = [[Measured::exact(0.0); 3]];
/// let (mut mw, mut rw, mut vw) = ([0.0], [[0.0; 3]], [[0.0; 3]]);
/// let result = center_of_mass_u(&mu, &x, &x, &mut mw, &mut rw, &mut vw)?;
/// # let _ = result;
/// # Ok::<(), ricemath_nbody::uncertain::UncertainError>(())
/// ```
///
/// # See also
/// [`center_of_mass`] for the plain value.
///
/// # References
///
/// Same as `center_of_mass`; see its sources.
pub fn center_of_mass_u<T: Float>(
    mu: &[Measured<T>],
    pos: &[[Measured<T>; 3]],
    vel: &[[Measured<T>; 3]],
    mu_work: &mut [T],
    pos_work: &mut [[T; 3]],
    vel_work: &mut [[T; 3]],
) -> Result<[[Uncertain<T>; 3]; 2], UncertainError> {
    measured_values(mu, mu_work)?;
    measured_vectors(pos, pos_work)?;
    measured_vectors(vel, vel_work)?;
    let [r, v] = center_of_mass(mu_work, pos_work, vel_work)?;
    let total = mu_work.iter().fold(T::ZERO, |a, m| a + *m).to_f64();
    let mut rs = [0.0; 3];
    let mut vs = [0.0; 3];
    for ((m, p), q) in mu.iter().zip(pos).zip(vel) {
        for ((s, x), c) in rs.iter_mut().zip(p).zip(r) {
            add_error(s, (x.value().to_f64() - c.to_f64()) / total, *m);
            add_error(s, m.value().to_f64() / total, *x);
        }
        for ((s, x), c) in vs.iter_mut().zip(q).zip(v) {
            add_error(s, (x.value().to_f64() - c.to_f64()) / total, *m);
            add_error(s, m.value().to_f64() / total, *x);
        }
    }
    let warning = mass_warning(mu);
    Ok([
        vector_results(r, rs, warning)?,
        vector_results(v, vs, warning)?,
    ])
}

/// First-order independent uncertainty of [`moment_of_inertia`].
///
/// # Usage
/// One measured value per input field; caller work slices have the corresponding input lengths.
/// Work slices receive nominal values, including on an error. Outputs are marginal standard deviations;
/// shared mass inputs can correlate different output components.
///
/// # Units
/// Values and standard deviations have the same units as [`moment_of_inertia`].
///
/// # Domain
/// The nominal inputs satisfy [`moment_of_inertia`]. Inputs are independent measured values.
///
/// # Float types
/// Supports f32 and f64; nominal values retain the bits of the plain call.
///
/// # Precision
/// Analytic derivatives are accumulated with libm hypot in f64 and rounded once to T.
/// This is first-order propagation and requires small errors relative to curvature scales.
///
/// # Errors
/// The plain function rejects invalid nominal inputs. Work lengths must match input lengths.
/// A nonfinite value or propagated standard deviation is unavailable.
///
/// # Examples
/// ```
/// use ricemath_nbody::invariants::moment_of_inertia_u;
/// use ricemath_nbody::uncertain::Measured;
/// let mu = [Measured::exact(1.0_f64)];
/// let x = [[Measured::exact(0.0); 3]];
/// let (mut mw, mut rw, mut vw) = ([0.0], [[0.0; 3]], [[0.0; 3]]);
/// let result = moment_of_inertia_u(&mu, &x, &mut mw, &mut rw)?;
/// # let _ = result;
/// # Ok::<(), ricemath_nbody::uncertain::UncertainError>(())
/// ```
///
/// # See also
/// [`moment_of_inertia`] for the plain value.
///
/// # References
///
/// Same as `moment_of_inertia`; see its sources.
pub fn moment_of_inertia_u<T: Float>(
    mu: &[Measured<T>],
    pos: &[[Measured<T>; 3]],
    mu_work: &mut [T],
    pos_work: &mut [[T; 3]],
) -> Result<Uncertain<T>, UncertainError> {
    measured_values(mu, mu_work)?;
    measured_vectors(pos, pos_work)?;
    let value = moment_of_inertia(mu_work, pos_work)?;
    let [center, _] = center_of_mass(mu_work, pos_work, pos_work)?;
    let mut sd = 0.0;
    for (m, r) in mu.iter().zip(pos) {
        let d = sub(r.map(|x| x.value().to_f64()), center.map(Float::to_f64));
        add_error(&mut sd, dot(d, d), *m);
        for (di, ri) in d.into_iter().zip(r) {
            add_error(&mut sd, 2.0 * m.value().to_f64() * di, *ri);
        }
    }
    invariant_result(value, sd, mass_warning(mu))
}

/// First-order independent uncertainty of [`moment_of_inertia_rate`].
///
/// # Usage
/// One measured value per input field; caller work slices have the corresponding input lengths.
/// Work slices receive nominal values, including on an error. Outputs are marginal standard deviations;
/// shared mass inputs can correlate different output components.
///
/// # Units
/// Values and standard deviations have the same units as [`moment_of_inertia_rate`].
///
/// # Domain
/// The nominal inputs satisfy [`moment_of_inertia_rate`]. Inputs are independent measured values.
///
/// # Float types
/// Supports f32 and f64; nominal values retain the bits of the plain call.
///
/// # Precision
/// Analytic derivatives are accumulated with libm hypot in f64 and rounded once to T.
/// This is first-order propagation and requires small errors relative to curvature scales.
///
/// # Errors
/// The plain function rejects invalid nominal inputs. Work lengths must match input lengths.
/// A nonfinite value or propagated standard deviation is unavailable.
///
/// # Examples
/// ```
/// use ricemath_nbody::invariants::moment_of_inertia_rate_u;
/// use ricemath_nbody::uncertain::Measured;
/// let mu = [Measured::exact(1.0_f64)];
/// let x = [[Measured::exact(0.0); 3]];
/// let (mut mw, mut rw, mut vw) = ([0.0], [[0.0; 3]], [[0.0; 3]]);
/// let result = moment_of_inertia_rate_u(&mu, &x, &x, &mut mw, &mut rw, &mut vw)?;
/// # let _ = result;
/// # Ok::<(), ricemath_nbody::uncertain::UncertainError>(())
/// ```
///
/// # See also
/// [`moment_of_inertia_rate`] for the plain value.
///
/// # References
///
/// Same as `moment_of_inertia_rate`; see its sources.
pub fn moment_of_inertia_rate_u<T: Float>(
    mu: &[Measured<T>],
    pos: &[[Measured<T>; 3]],
    vel: &[[Measured<T>; 3]],
    mu_work: &mut [T],
    pos_work: &mut [[T; 3]],
    vel_work: &mut [[T; 3]],
) -> Result<Uncertain<T>, UncertainError> {
    measured_values(mu, mu_work)?;
    measured_vectors(pos, pos_work)?;
    measured_vectors(vel, vel_work)?;
    let value = moment_of_inertia_rate(mu_work, pos_work, vel_work)?;
    let [center, bulk] = center_of_mass(mu_work, pos_work, vel_work)?;
    let mut sd = 0.0;
    for ((m, r), v) in mu.iter().zip(pos).zip(vel) {
        let d = sub(r.map(|x| x.value().to_f64()), center.map(Float::to_f64));
        let w = sub(v.map(|x| x.value().to_f64()), bulk.map(Float::to_f64));
        add_error(&mut sd, 2.0 * dot(d, w), *m);
        for ((di, wi), (ri, vi)) in d.into_iter().zip(w).zip(r.iter().zip(v)) {
            add_error(&mut sd, 2.0 * m.value().to_f64() * wi, *ri);
            add_error(&mut sd, 2.0 * m.value().to_f64() * di, *vi);
        }
    }
    invariant_result(value, sd, mass_warning(mu))
}

#[rustfmt::skip]
#[path = "generated/invariants.rs"]
mod forms;
pub use forms::*;
