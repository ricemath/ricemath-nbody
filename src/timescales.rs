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
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_corr, check_sds, finish, near_high,
    near_low, warn,
};
use crate::vector::{dot, norm, scale, sub};

/// Tells you the shortest time in which two bodies would fall together. You need it to choose a
/// safe step size.
///
/// The smallest pair time `r * sqrt(r / (mu_i + mu_j))` over pairs with positive total mass.
///
/// # Usage
///
/// Use this gravitational time scale to help choose a step; use [`min_crossing_time`]
/// for a scale based on relative velocities instead. The result is in time units `t`.
/// Supply `mu = G m` in `L^3 / t^2`, not masses alone, and `pos` in the same length unit `L`.
/// `mu` must be nonempty, finite and nonnegative; `pos` must have the same length
/// with finite components. Zero `mu` denotes a test particle.
/// Coincident bodies give zero, which is not a usable positive step size.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `mu`, nonfinite or negative `mu` values, a
/// `pos` length mismatch, or nonfinite position components, checked in that order.
/// [`Error::NoValue`] when fewer than two bodies or only test particles leave no
/// pair with positive total mass, a pair time is NaN, or the minimum is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::min_free_fall_time;
/// let t = min_free_fall_time(&[1.0_f64; 2], &[[0.0; 3], [2.0, 0.0, 0.0]])?;
/// assert!((t - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Choose `dt` as a small fraction of this time. [`crate::min_crossing_time`] and
/// [`crate::min_pair_period`] give other time scales. Run [`crate::closest_pair`] when you also
/// want to know which pair it is. Background: [Free-fall
/// time](https://en.wikipedia.org/wiki/Free-fall_time).
///
/// # See also
///
/// [`min_crossing_time`] uses relative velocities; [`hill_radius`] gives a periapsis length scale.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; the result in `t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. At least
/// one pair has positive total `mu`.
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
/// Kind: definition. Method: docs/methods/timescales.md#min_free_fall_time
/// - No outside source is named; the section of the method file holds the derivation.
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

/// Tells you the shortest time in which two bodies would reach each other at their present
/// speeds. You need it to choose a safe step size.
///
/// The smallest crossing time `sqrt(dot(dr, dr) / dot(dv, dv))` over pairs with
/// positive squared relative speed.
///
/// # Usage
///
/// Use this kinematic time scale to help choose a step; use [`min_free_fall_time`]
/// when gravitational parameters are available and a gravitational scale is needed.
/// Supply nonempty `pos` in length units `L` and equally long `vel` in `L / t`;
/// all components must be finite. The result is in time units `t`.
/// Do not mix velocity time units. Equal velocities provide no crossing scale;
/// coincident bodies with nonzero squared relative speed give zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `pos` or nonfinite position components, then
/// for a `vel` length mismatch or nonfinite velocity components.
/// [`Error::NoValue`] when no pair has positive squared relative speed (including
/// fewer than two bodies or underflow to zero), a pair time is NaN, or the minimum
/// is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::min_crossing_time;
/// let t = min_crossing_time(&[[0.0_f64; 3], [2.0, 0.0, 0.0]],
///                           &[[0.0; 3], [1.0, 0.0, 0.0]])?;
/// assert!((t - 2.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Use it with [`crate::min_free_fall_time`] to choose `dt`. [`crate::linear_closest_approach`]
/// gives more detail for one pair. Background: [Free-fall
/// time](https://en.wikipedia.org/wiki/Free-fall_time).
///
/// # See also
///
/// [`min_free_fall_time`] uses gravity; [`crate::linear_closest_approach`] predicts a straight-line encounter.
///
/// # Units
///
/// `pos` in `L`; `vel` in `L/t`; the result in `t`.
///
/// # Domain
///
/// `pos` is nonempty; `pos` and `vel` have the same length and finite components; at least one pair
/// has positive squared relative speed.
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
/// Kind: definition. Method: docs/methods/timescales.md#min_crossing_time
/// - No outside source is named; the section of the method file holds the derivation.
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

/// Tells you the size of the zone in which a body's own pull wins over the central body, at its
/// closest point to the centre.
///
/// The Hill radius at periapsis: `(a * (1 - e)) * cbrt(mu_body / (3 * mu_central))`.
///
/// # Usage
///
/// Use this periapsis length scale for a body orbiting a central mass; use
/// [`crate::closest_pair`] to measure actual separations in a supplied system.
/// Supply the semimajor axis `a > 0` in length units `L`, dimensionless eccentricity
/// `0 <= e < 1`, and gravitational parameters `mu_body >= 0`, `mu_central > 0`
/// in the same `L^3 / t^2` units. All inputs must be finite; the result is in `L`.
/// Do not supply periapsis distance as `a`: the formula already applies `1 - e`.
/// A massless body has zero Hill radius; parabolic and hyperbolic orbits are invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `a`, nonfinite `e` or
/// `e` outside `[0, 1)`, nonfinite or negative `mu_body`, or nonfinite or nonpositive
/// `mu_central`, checked in that order. [`Error::NoValue`] when arithmetic produces
/// a nonfinite radius.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::hill_radius;
/// let r = hill_radius(2.0_f64, 0.5, 3.0, 1e3)?;
/// assert!((r - 0.1).abs() <= 8.0 * f64::EPSILON * 0.1);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::mutual_hill_radius`] is the version for two bodies. [`crate::pair_semi_major_axis`]
/// and [`crate::pair_eccentricity`] give `a` and `e` from a state. Background: [Hill
/// sphere](https://en.wikipedia.org/wiki/Hill_sphere).
///
/// # See also
///
/// [`crate::closest_pair`] measures separation; [`min_free_fall_time`] gives a gravitational time scale.
///
/// # Units
///
/// `a` and the result in `L`; `e` has no unit; `mu_body` and `mu_central` in `L^3/t^2`.
///
/// # Domain
///
/// `a` is finite and positive; `e` is in `[0, 1)`; `mu_body` is finite and nonnegative;
/// `mu_central` is finite and positive.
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
/// Kind: definition. Method: docs/methods/timescales.md#hill_radius
/// - No outside source is named; the section of the method file holds the derivation.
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

/// Tells you whether a system is in balance. A value near 1 means balance. You need it to check
/// a start state.
///
/// The virial ratio `2 K / |W|`: `sum mu_i |v_i|^2` divided by
/// `sum_{i<j} mu_i mu_j / sqrt(|r_j - r_i|^2 + softening^2)`.
///
/// # Usage
///
/// Use this dimensionless kinetic-to-potential diagnostic; use [`crate::energy`]
/// for total energy instead. Supply `mu = G m` in `L^3 / t^2`, `pos` in `L`,
/// `vel` in `L / t`, and the Plummer softening length `softening` in `L`.
/// `mu` must be nonempty, finite and nonnegative; `pos` and `vel` must have the
/// same length with finite components. `softening` must be finite and nonnegative.
/// Velocities include bulk motion: use [`crate::to_center_of_mass_frame`] first
/// for an internal-motion diagnostic. Coincident bodies need positive softening.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty `mu` or nonfinite or negative `mu` values,
/// mismatched `pos` or `vel` lengths or nonfinite components, then nonfinite or
/// negative `softening`, checked in argument order.
/// [`Error::NoValue`] for a squared softened distance not above zero (including
/// coincidence with zero softening or underflow), a potential sum not above zero
/// (including a single body or only test particles), or a nonfinite ratio.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::virial_ratio;
/// let q = virial_ratio(&[1.0_f64; 2], &[[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
///                     &[[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]], 0.0)?;
/// assert!((q - 1.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Use it to check a start state. [`crate::energy`] gives the two parts as one sum, and
/// [`crate::moment_of_inertia_rate`] shows if the system grows. Background: [Virial
/// theorem](https://en.wikipedia.org/wiki/Virial_theorem).
///
/// # See also
///
/// [`crate::energy`] returns total energy times `G`;
/// [`crate::to_center_of_mass_frame`] removes bulk position and velocity.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; the ratio has no unit.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body.
/// `softening` is finite and nonnegative; coincident positions need positive softening.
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
/// Kind: definition. Method: docs/methods/timescales.md#virial_ratio
/// - No outside source is named; the section of the method file holds the derivation.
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

/// Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
///
/// The signed two-body semi-major axis, `1 / (2/r - v²/mu_pair)`.
/// # Usage
/// Supply finite `mu_pair = G(m_i + m_j) > 0`, nonzero `dr` in `L` and `dv` in `L/t`.
/// The result is in `L`, positive for bound orbits and negative for unbound orbits.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu_pair`, `dr`, then `dv` in that order.
/// [`Error::NoValue`] for zero reciprocal axis or unrepresentable intermediate or result.
/// # Examples
/// With `mu_pair = 1`, `dr = [1, 0, 0]`, `dv = [0, 1, 0]`, the result is one.
/// # How it fits
///
/// [`crate::pair_eccentricity`] gives the shape of the same orbit. [`crate::min_pair_period`]
/// turns `a` into a time. [`crate::hill_radius`] takes `a` as input. Background: [Semi-major
/// axis](https://en.wikipedia.org/wiki/Semi-major_axis).
///
/// # See also
/// [`pair_eccentricity`] measures orbit shape; [`min_pair_period`] finds an orbit time scale.
///
/// # Units
///
/// `mu_pair` in `L^3/t^2`; `dr` and the result in `L`; `dv` in `L/t`.
///
/// # Domain
///
/// `mu_pair` is finite and positive; `dr` is finite and nonzero; `dv` is finite.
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
/// Kind: derived. Method: docs/methods/timescales.md#pair_semi_major_axis
/// - No outside source is named; the section of the method file holds the derivation.
pub fn pair_semi_major_axis<T: Float>(mu_pair: T, dr: [T; 3], dv: [T; 3]) -> Result<T, Error> {
    let r = check_pair(mu_pair, dr, dv)?;
    let w = finite_value(T::TWO / r - dot(dv, dv) / mu_pair)?;
    finite_value(T::ONE / w)
}

/// Tells you how stretched the orbit of two bodies is. 0 is a circle.
///
/// The norm of the two-body eccentricity vector.
/// # Usage
/// Inputs and units follow [`pair_semi_major_axis`]. The result is dimensionless:
/// near zero for circles, below one for ellipses, above one for hyperbolas, one for radial orbits.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu_pair`, `dr`, then `dv` in that order.
/// [`Error::NoValue`] for unrepresentable radius, intermediate arithmetic or result.
/// # Examples
/// With `mu_pair = 1`, `dr = [1, 0, 0]`, `dv = [0, 1, 0]`, the result is zero.
/// # How it fits
///
/// [`crate::pair_semi_major_axis`] gives the size of the same orbit. [`crate::hill_radius`]
/// takes `e` as input. [`crate::kepler_drift`] moves the pair along the orbit. Background:
/// [Orbital eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity).
///
/// # See also
/// [`pair_semi_major_axis`] measures orbit size; [`min_pair_period`] finds a bound orbit scale.
///
/// # Units
///
/// `mu_pair` in `L^3/t^2`; `dr` in `L`; `dv` in `L/t`; the result has no unit.
///
/// # Domain
///
/// `mu_pair` is finite and positive; `dr` is finite and nonzero; `dv` is finite.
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
/// Kind: derived. Method: docs/methods/timescales.md#pair_eccentricity
/// - No outside source is named; the section of the method file holds the derivation.
pub fn pair_eccentricity<T: Float>(mu_pair: T, dr: [T; 3], dv: [T; 3]) -> Result<T, Error> {
    let r = check_pair(mu_pair, dr, dv)?;
    let speed2 = finite_value(dot(dv, dv))?;
    let projection = finite_value(dot(dr, dv))?;
    let numerator = sub(scale(speed2 - mu_pair / r, dr), scale(projection, dv));
    // Divide components directly: taking a reciprocal first can overflow for small mu.
    let [x, y, z] = numerator;
    finite_value(norm([x / mu_pair, y / mu_pair, z / mu_pair]))
}

/// Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
///
/// The shortest Kepler period among bound pairs with positive total mass.
/// # Usage
/// Supply finite nonnegative `mu = G m`, positions in `L` and velocities in `L/t`.
/// Slices must share a nonzero length. Zero-mass pairs are skipped.
/// Visit `(i, j > i)` in order; for `w = 2/r - v²/m > 0`, use `TAU * a * sqrt(a/m)`.
/// This isolated two-body diagnostic returns time units with `a = 1/w`.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu`, `pos`, then `vel` in that order.
/// [`Error::NoValue`] for no bound pair, zero radius or unrepresentable arithmetic or minimum.
/// # Examples
/// A unit circular pair with total `mu = 1` has period `TAU`.
/// # How it fits
///
/// Choose `dt` as a small fraction of this period. [`crate::min_free_fall_time`] and
/// [`crate::min_crossing_time`] give other time scales. Background: [Orbital
/// period](https://en.wikipedia.org/wiki/Orbital_period).
///
/// # See also
/// [`pair_semi_major_axis`] and [`pair_eccentricity`] describe one pair.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; `vel` in `L/t`; the result in `t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. At least
/// one pair with positive total `mu` is bound.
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
/// Kind: derived. Method: docs/methods/timescales.md#min_pair_period
/// - No outside source is named; the section of the method file holds the derivation.
pub fn min_pair_period<T: Float>(mu: &[T], pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<T, Error> {
    check_mu(mu)?;
    check_vectors("pos", pos, mu.len())?;
    check_vectors("vel", vel, mu.len())?;
    let mut best: Option<T> = None;
    for (i, ((&mi, &pi), &vi)) in mu.iter().zip(pos).zip(vel).enumerate() {
        for ((&mj, &pj), &vj) in mu.iter().zip(pos).zip(vel).skip(i + 1) {
            let m = finite_value(mi + mj)?;
            if m > T::ZERO {
                let dr = sub(pj, pi);
                let dv = sub(vj, vi);
                let r = pair_radius(dr)?;
                let w = finite_value(T::TWO / r - dot(dv, dv) / m)?;
                if w > T::ZERO {
                    let a = T::ONE / w;
                    let period = T::TAU * a * (a / m).sqrt();
                    best = Some(best.map_or(period, |b| b.min(period)));
                }
            }
        }
    }
    finite_value(best.ok_or_else(|| no_value("no bound pair has positive total mass"))?)
}

fn check_pair<T: Float>(mu_pair: T, dr: [T; 3], dv: [T; 3]) -> Result<T, Error> {
    if !(mu_pair.is_finite() && mu_pair > T::ZERO) {
        return Err(invalid("mu_pair", "must be finite and above 0"));
    }
    check_vectors("dr", &[dr], 1)?;
    if !dr.iter().any(|&x| x != T::ZERO) {
        return Err(invalid("dr", "must be finite and nonzero"));
    }
    check_vectors("dv", &[dv], 1)?;
    pair_radius(dr)
}

fn pair_radius<T: Float>(dr: [T; 3]) -> Result<T, Error> {
    let r = norm(dr);
    if r.is_finite() && r > T::ZERO {
        Ok(r)
    } else {
        Err(no_value("the pair radius is not finite and above 0"))
    }
}
include!("timescales_u.rs");
