//! Time and length scales of a system: the shortest free-fall time and crossing time of a pair
//! (for the choice of a step size), the Hill radius, and the virial ratio.
//!
//! ```text
//! pub fn min_free_fall_time<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error>
//! pub fn min_crossing_time<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error>
//! pub fn hill_radius<T: Float>(a: T, e: T, mu_body: T, mu_central: T) -> Result<T, Error>
//! pub fn virial_ratio<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]], softening: T) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in this order (helpers of `src/error.rs`):
//! `min_free_fall_time`: `check_mu(mu)`, `check_vectors("pos", pos, n)`.
//! `min_crossing_time`: `pos` not empty and each part finite (`invalid("pos", ..)`), then
//! `check_vectors("vel", vel, pos.len())`.
//! `hill_radius`: `a` finite and > 0 (`"a"`); `e` finite, `0 <= e < 1` (`"e"`); `mu_body`
//! finite and >= 0 (`"mu_body"`); `mu_central` finite and > 0 (`"mu_central"`).
//! `virial_ratio`: `check_mu`, `check_vectors("pos", ..)`, `check_vectors("vel", ..)`,
//! `check_softening`.
//!
//! Method (design point N12 of `PLAN.md`; the fixtures were measured with this operation
//! order; pairs `(i, j > i)` in order, `dot` and `sub` of `crate::vector`):
//!
//! 1. `min_free_fall_time`: for each pair with `m = mu[i] + mu[j] > 0`: `d = sub(pos[j],
//!    pos[i])`, `r = sqrt(dot(d, d))`, `t = r * sqrt(r / m)` (that is `sqrt(r^3 / m)` without
//!    the overflow of `r^3`); the smallest `t`. No such pair (fewer than 2 bodies, or only test
//!    particles): `Error::NoValue`.
//! 2. `min_crossing_time`: for each pair: `dv = sub(vel[j], vel[i])`, `w = dot(dv, dv)`; when
//!    `w > 0`: `dr = sub(pos[j], pos[i])`, `t = sqrt(dot(dr, dr) / w)`; the smallest `t`. No
//!    pair with `w > 0`: `Error::NoValue`.
//! 3. `hill_radius`: `q = mu_body / (T::from(3) * mu_central)`, `(a * (1 - e)) * cbrt(q)` (the
//!    Hill radius at the periapsis distance).
//! 4. `virial_ratio`: `2 K / |W|` = `k2 / pot` with `k2 = k2 + mu[i] * dot(v, v)` in body order
//!    and `pot = pot + (mu[i] * mu[j]) / sqrt(d2)` as in `crate::gravity::energy` (same `d2`
//!    with the softening; `d2` not above 0 gives `Error::NoValue`). `pot == 0` (test with
//!    `!(pot > 0)`) gives `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, the functions of the same
//! names; result vector `[value]`. `hill_radius`: no system, `args` = `a,e,mu_body,mu_central`.
//! `virial_ratio`: `args` = `softening`.

use crate::error::{Error, check_mu, check_softening, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::vector::{dot, sub};

/// The smallest pair time `r * sqrt(r / (mu_i + mu_j))` over pairs with positive total mass.
///
/// `mu` must be nonempty, finite and nonnegative. `pos` must have the same length and
/// finite components. Coincident bodies give a zero time. No allocation is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"mu"`, then `"pos"`, when their input rules fail.
/// [`Error::NoValue`] when no pair has positive total mass or the time is not finite.
///
/// # Example
///
/// ```
/// use ricemath_nbody::timescales::min_free_fall_time;
/// let t = min_free_fall_time(&[1.0_f64; 2], &[[0.0; 3], [2.0, 0.0, 0.0]])?;
/// assert!((t - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
pub fn min_free_fall_time<T: Float>(mu: &[T], pos: &[[T; 3]]) -> Result<T, Error> {
    check_mu(mu)?;
    check_vectors("pos", pos, mu.len())?;
    let mut best: Option<T> = None;
    for (i, (&mi, &pi)) in mu.iter().zip(pos).enumerate() {
        for (&mj, &pj) in mu.iter().zip(pos).skip(i + 1) {
            let m = mi + mj;
            if m > T::ZERO {
                let d = sub(pj, pi);
                let r = dot(d, d).sqrt();
                let t = r * (r / m).sqrt();
                if t.is_nan() {
                    return Err(no_value("the pair free-fall time is not finite"));
                }
                best = Some(best.map_or(t, |b| b.min(t)));
            }
        }
    }
    finite_value(best.ok_or_else(|| no_value("no pair has positive total mass"))?)
}

/// The smallest crossing time `sqrt(dot(dr, dr) / dot(dv, dv))` over pairs with
/// positive squared relative speed.
///
/// `pos` must be nonempty with finite components. `vel` must have the same length and
/// finite components. Coincident bodies with nonzero relative speed give zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"pos"`, then `"vel"`, when their input rules fail.
/// [`Error::NoValue`] when no pair has positive squared relative speed or the time is not finite.
///
/// # Example
///
/// ```
/// use ricemath_nbody::timescales::min_crossing_time;
/// let t = min_crossing_time(&[[0.0_f64; 3], [2.0, 0.0, 0.0]],
///                           &[[0.0; 3], [1.0, 0.0, 0.0]])?;
/// assert!((t - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
pub fn min_crossing_time<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error> {
    if pos.is_empty() {
        return Err(invalid("pos", "must hold at least one body"));
    }
    check_vectors("pos", pos, pos.len())?;
    check_vectors("vel", vel, pos.len())?;
    let mut best: Option<T> = None;
    for (i, (&pi, &vi)) in pos.iter().zip(vel).enumerate() {
        for (&pj, &vj) in pos.iter().zip(vel).skip(i + 1) {
            let dv = sub(vj, vi);
            let w = dot(dv, dv);
            if w > T::ZERO {
                let dr = sub(pj, pi);
                let t = (dot(dr, dr) / w).sqrt();
                if t.is_nan() {
                    return Err(no_value("the pair crossing time is not finite"));
                }
                best = Some(best.map_or(t, |b| b.min(t)));
            }
        }
    }
    finite_value(best.ok_or_else(|| no_value("no pair has positive squared relative speed"))?)
}

/// The Hill radius at periapsis: `(a * (1 - e)) * cbrt(mu_body / (3 * mu_central))`.
///
/// All inputs must be finite: `a > 0`, `0 <= e < 1`, `mu_body >= 0`, and `mu_central > 0`.
/// A massless body has zero Hill radius.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"a"`, `"e"`, `"mu_body"`, then `"mu_central"`, in that
/// order, when their input rules fail. [`Error::NoValue`] when the radius is not finite.
///
/// # Example
///
/// ```
/// use ricemath_nbody::timescales::hill_radius;
/// let r = hill_radius(2.0_f64, 0.5, 3.0, 1.0)?;
/// assert!((r - 1.0).abs() <= 8.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
pub fn hill_radius<T: Float>(a: T, e: T, mu_body: T, mu_central: T) -> Result<T, Error> {
    if !(a.is_finite() && a > T::ZERO) {
        return Err(invalid("a", "must be finite and above 0"));
    }
    if !(e.is_finite() && e >= T::ZERO && e < T::ONE) {
        return Err(invalid("e", "must be finite, at least 0 and below 1"));
    }
    if !(mu_body.is_finite() && mu_body >= T::ZERO) {
        return Err(invalid("mu_body", "must be finite and at least 0"));
    }
    if !(mu_central.is_finite() && mu_central > T::ZERO) {
        return Err(invalid("mu_central", "must be finite and above 0"));
    }
    let q = mu_body / (T::from(3) * mu_central);
    finite_value((a * (T::ONE - e)) * q.cbrt())
}

/// The virial ratio `2 K / |W|`: `sum mu_i |v_i|^2` divided by
/// `sum_{i<j} mu_i mu_j / sqrt(|r_j - r_i|^2 + softening^2)`.
///
/// `mu` must be nonempty, finite and nonnegative; `pos` and `vel` must have the same
/// length with finite components. `softening` must be finite and nonnegative.
/// The sums follow body and pair order, respectively, without allocation.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"mu"`, `"pos"`, `"vel"`, then `"softening"`, in that
/// order, when their input rules fail. [`Error::NoValue`] for a squared softened distance
/// not above zero, a potential sum not above zero, or a ratio that is not finite.
///
/// # Example
///
/// ```
/// use ricemath_nbody::timescales::virial_ratio;
/// let q = virial_ratio(&[1.0_f64; 2], &[[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
///                     &[[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]], 0.0)?;
/// assert!((q - 1.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
pub fn virial_ratio<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    softening: T,
) -> Result<T, Error> {
    check_mu(mu)?;
    check_vectors("pos", pos, mu.len())?;
    check_vectors("vel", vel, mu.len())?;
    check_softening(softening)?;
    let mut k2 = T::ZERO;
    for (&m, &v) in mu.iter().zip(vel) {
        k2 = k2 + m * dot(v, v);
    }
    let e2 = softening * softening;
    let mut pot = T::ZERO;
    for (i, (&mi, &pi)) in mu.iter().zip(pos).enumerate() {
        for (&mj, &pj) in mu.iter().zip(pos).skip(i + 1) {
            let d = sub(pj, pi);
            let d2 = dot(d, d) + e2;
            if d2 > T::ZERO {
                pot = pot + (mi * mj) / d2.sqrt();
            } else {
                return Err(no_value("two bodies at the same position and softening 0"));
            }
        }
    }
    if pot > T::ZERO {
        finite_value(k2 / pot)
    } else {
        Err(no_value("the potential sum is not above 0"))
    }
}

/// Rejects results outside the finite range of the type.
fn finite_value<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(no_value("the result is not finite"))
    }
}
