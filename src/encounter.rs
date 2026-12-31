//! Checks for close encounters: the closest pair of bodies, and the closest approach of two
//! bodies that move on straight lines over one step.
//!
//! Inputs, checked first in this order: `closest_pair`: each part of `pos` finite, then at
//! least 2 bodies (both `crate::error::invalid("pos", ..)`). `linear_closest_approach`: each
//! part of `r1`, `v1`, `r2`, `v2` finite (names `"r1"`, `"v1"`, `"r2"`, `"v2"`), then `dt`
//! finite and at least 0 (`"dt"`).
//!
//! Method (design point N10 of `PLAN.md`; the fixtures were measured with this operation
//! order; `dot`, `sub`, `cross` of `crate::vector`):
//!
//! 1. `closest_pair`: over the pairs `(i, j > i)` in order, `d = sub(pos[j], pos[i])`,
//!    `d2 = dot(d, d)`; keep the first pair with the smallest `d2` (a later pair replaces it
//!    only when its `d2` is smaller). Returns `(i, j, sqrt(d2))` with `i < j`.
//! 2. `linear_closest_approach`: `dr = sub(r2, r1)`, `dv = sub(v2, v1)`, `w = dot(dv, dv)`.
//!    `t = 0` when `w == 0` (test with `!(w > 0)`); else `t = -dot(dr, dv) / w`, then `t = 0`
//!    when `t < 0` and `t = dt` when `t > dt`. When `0 < t < dt`: `x = cross(dr, dv)` and
//!    `d = sqrt(dot(x, x)) / sqrt(w)` (no cancellation for a near miss); else
//!    `p = dr + t dv` (each part `dr[c] + t * dv[c]`) and `d = sqrt(dot(p, p))`. A `t` or `d`
//!    that is not finite gives `Error::NoValue`. Returns `[t, d]`: the time in `[0, dt]` and
//!    the smallest distance.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `closest_pair`: system
//! positions, result vector `[i, j, d]` (the test converts `i` and `j` with `u16::try_from`
//! and `T::from`). `linear_closest_approach`: no system; `args` = the 13 numbers `r1, v1, r2,
//! v2, dt` (`tests/common/mod.rs`, `vec3`); result vector `[t, d]`.

use crate::error::{Error, check_finite, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_corr, check_sds, finish,
    near_low, std_dev_of, warn,
};
use crate::vector::{add, cross, dot, scale, sub};

/// Tells you which two bodies are nearest to each other. You need it to find a close meeting.
///
/// The first pair `(i, j)` with the smallest squared separation, and its distance.
///
/// # Usage
///
/// Use to find the nearest pair now; use [`crate::linear_closest_approach`] to
/// predict a pair's separation over a time interval under straight-line motion.
/// `pos` contains at least two finite position vectors in one length unit `L`.
/// Returns `(i, j, distance)` with `i < j` and distance in `L`; ties keep the first
/// pair in body order. Coincident bodies are allowed and give zero distance.
/// Do not confuse the returned distance with its square.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"pos"` when a component is not finite or fewer than two
/// bodies are supplied. [`Error::NoValue`] when the minimum distance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::closest_pair;
/// let (i, j, d) = closest_pair(&[[0.0_f64; 3], [3.0, 4.0, 0.0]]).unwrap();
/// assert_eq!((i, j), (0, 1));
/// assert_eq!(d.to_bits(), 5.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use it before each step to see if a close meeting is near.
/// [`crate::linear_closest_approach`] looks ahead in time for a chosen pair.
/// [`crate::min_free_fall_time`] turns the distances into a time scale. Background: [Euclidean
/// distance](https://en.wikipedia.org/wiki/Euclidean_distance).
///
/// # See also
///
/// [`crate::linear_closest_approach`]: predicts one pair under straight-line motion.
///
/// # Units
///
/// `pos` in `L`; the returned distance is in `L`; `i` and `j` are body indices.
///
/// # Domain
///
/// At least two bodies; every position component is finite.
///
/// # Contact
///
/// A path whose smallest distance equals `radius_sum` is a collision at the time of that contact
/// (a double root of the quadratic); the root is decided with `a*radius_sum^2 - |dr x dv|^2`, so
/// the rounding of the distance does not lose it.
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
/// Kind: definition. Method: `docs/methods/encounter.md#closest_pair`
/// - No outside source is named; the method file holds the derivation.
pub fn closest_pair<T: Float>(pos: &[[T; 3]]) -> Result<(usize, usize, T), Error> {
    check_vectors("pos", pos, pos.len())?;
    if pos.len() < 2 {
        return Err(invalid("pos", "must hold at least two bodies"));
    }
    let mut best = None;
    for (i, &pi) in pos.iter().enumerate() {
        for (j, &pj) in pos.iter().enumerate().skip(i + 1) {
            let d = sub(pj, pi);
            let d2 = dot(d, d);
            if best.is_none_or(|(_, _, smallest)| d2 < smallest) {
                best = Some((i, j, d2));
            }
        }
    }
    if let Some((i, j, d2)) = best {
        let d = d2.sqrt();
        if d.is_finite() {
            return Ok((i, j, d));
        }
    }
    Err(no_value("the minimum pair distance is not finite"))
}

/// Tells you when two bodies pass closest, when you let them fly straight. You need it to
/// screen a pair for a close meeting.
///
/// The time and distance of closest approach of two straight paths over `[0, dt]`.
///
/// # Usage
///
/// Use to screen a pair for encounters assuming constant velocities; use
/// [`crate::closest_pair`] for the nearest pair at the current instant.
/// `r1`, `r2` are finite positions in `L`; `v1`, `v2` are finite velocities in `L/t`.
/// `dt` is finite and nonnegative in `t`. Returns `[time, distance]` in `t` and `L`,
/// with time clamped to `[0, dt]`; equal velocities choose time zero.
/// Do not pass a negative interval or treat this as a gravitational trajectory.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite component, checked in order `"r1"`, `"v1"`,
/// `"r2"`, `"v2"`, then for `"dt"` when it is not finite or is negative.
/// [`Error::NoValue`] when the resulting time or distance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::linear_closest_approach;
/// let [t, d] = linear_closest_approach(
///     [0.0_f64; 3], [0.0; 3], [2.0, 1.0, 0.0], [-1.0, 0.0, 0.0], 4.0,
/// ).unwrap();
/// assert_eq!(t.to_bits(), 2.0_f64.to_bits());
/// assert_eq!(d.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use it to screen a pair that [`crate::closest_pair`] found. [`crate::linear_collision_time`]
/// answers the question for bodies with a size. Use [`crate::min_crossing_time`] to look at all
/// pairs. Background: [Cross product](https://en.wikipedia.org/wiki/Cross_product).
///
/// # See also
///
/// [`crate::closest_pair`]: searches all pairs at the current instant.
///
/// # Units
///
/// `r1`, `r2` in `L`; `v1`, `v2` in `L/t`; `dt` in `t`. Returns `[time, distance]` in `t` and `L`.
///
/// # Domain
///
/// All vector components are finite; `dt` is finite and nonnegative.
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
/// Kind: derived. Method: `docs/methods/encounter.md#linear_closest_approach`
/// - No outside source is named; the method file holds the derivation.
pub fn linear_closest_approach<T: Float>(
    r1: [T; 3],
    v1: [T; 3],
    r2: [T; 3],
    v2: [T; 3],
    dt: T,
) -> Result<[T; 2], Error> {
    for (name, v) in [("r1", r1), ("v1", v1), ("r2", r2), ("v2", v2)] {
        check_vectors(name, &[v], 1)?;
    }
    check_finite("dt", dt)?;
    if dt < T::ZERO {
        return Err(invalid("dt", "must be at least 0"));
    }
    let dr = sub(r2, r1);
    let dv = sub(v2, v1);
    let w = dot(dv, dv);
    let mut t = T::ZERO;
    if w > T::ZERO {
        t = -dot(dr, dv) / w;
        if t < T::ZERO {
            t = T::ZERO;
        }
        if t > dt {
            t = dt;
        }
    }
    let d = if t > T::ZERO && t < dt {
        let x = cross(dr, dv);
        dot(x, x).sqrt() / w.sqrt()
    } else {
        let p = add(dr, scale(t, dv));
        dot(p, p).sqrt()
    };
    if t.is_finite() && d.is_finite() {
        Ok([t, d])
    } else {
        Err(no_value(
            "the closest approach time or distance is not finite",
        ))
    }
}

/// Tells you when two balls first touch, when you let them fly straight. You get no time when
/// they do not touch.
///
/// Returns the first time two spheres collide while their centers follow straight paths.
///
/// `radius_sum` and `dt` must be finite and nonnegative; vectors must be finite. The
/// calculation solves `|r2-r1 + (v2-v1)t| = radius_sum` on `[0, dt]`.
///
/// # Usage
///
/// Supply both positions and velocities, the sum of their radii, and the duration
/// to search. The result is `Some(time)` for contact in that interval, including
/// zero for initial overlap, or `None` when no contact occurs.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid vectors, `radius_sum`, or `dt`, in argument
/// order, and [`Error::NoValue`] if an intermediate result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::linear_collision_time;
/// let time = linear_collision_time(
///     [0.0_f64; 3], [0.0; 3], [3.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 1.0, 4.0,
/// )?.expect("contact occurs within the interval");
/// assert!((time - 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Use it after [`crate::closest_pair`] has found a close pair. [`crate::merge_pair`] joins the
/// two bodies after contact. [`crate::linear_closest_approach`] gives the smallest distance
/// when the bodies are points. Background: [Quadratic
/// equation](https://en.wikipedia.org/wiki/Quadratic_equation).
///
/// # See also
///
/// [`linear_closest_approach`] finds the minimum separation of point centers.
/// [`merge_pair`] combines the states of two bodies after contact.
///
/// # Units
///
/// `r1`, `r2` and `radius_sum` in `L`; `v1`, `v2` in `L/t`; `dt` and the returned time in `t`.
///
/// # Domain
///
/// All vector components are finite; `radius_sum` and `dt` are finite and nonnegative.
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
/// Kind: derived. Method: `docs/methods/encounter.md#linear_collision_time`
/// - No outside source is named; the method file holds the derivation.
pub fn linear_collision_time<T: Float>(
    r1: [T; 3],
    v1: [T; 3],
    r2: [T; 3],
    v2: [T; 3],
    radius_sum: T,
    dt: T,
) -> Result<Option<T>, Error> {
    for (name, v) in [("r1", r1), ("v1", v1), ("r2", r2), ("v2", v2)] {
        check_vectors(name, &[v], 1)?;
    }
    check_finite("radius_sum", radius_sum)?;
    if radius_sum < T::ZERO {
        return Err(invalid("radius_sum", "must be at least 0"));
    }
    check_finite("dt", dt)?;
    if dt < T::ZERO {
        return Err(invalid("dt", "must be at least 0"));
    }
    let dr = sub(r2, r1);
    let dv = sub(v2, v1);
    let d = dot(dr, dr).sqrt();
    let c = (d - radius_sum) * (d + radius_sum);
    if c <= T::ZERO {
        return Ok(Some(T::ZERO));
    }
    let a = dot(dv, dv);
    let b = dot(dr, dv);
    if b >= T::ZERO || a == T::ZERO {
        return Ok(None);
    }
    let mut c = c;
    let mut disc = b * b - a * c;
    if disc < T::ZERO {
        // Lagrange identity: b^2 - a*c = a*radius_sum^2 - |dr x dv|^2. A path that only touches
        // the spheres has a double root; this form decides it without the loss of `d`'s rounding.
        let cr = cross(dr, dv);
        disc = a * radius_sum * radius_sum - dot(cr, cr);
        if disc < T::ZERO {
            return Ok(None);
        }
        // The root is double or near double here: use `c` without the rounding of `d`.
        c = dot(dr, dr) - radius_sum * radius_sum;
        if c <= T::ZERO {
            return Ok(Some(T::ZERO));
        }
    }
    let t = c / (-b + disc.sqrt());
    if !t.is_finite() {
        return Err(no_value("the collision time is not finite"));
    }
    Ok(if t <= dt { Some(t) } else { None })
}

/// Joins two bodies into one and keeps the total mass and the total push. You need it when two
/// bodies collide.
///
/// Merges two bodies while conserving their total mass parameter and momentum.
///
/// The combined position and velocity are weighted by `mu2 / (mu1 + mu2)`.
///
/// # Usage
///
/// Supply each body's mass parameter, position and velocity. The returned tuple
/// contains the combined mass parameter and the center-of-mass position and
/// velocity. At least one mass parameter must be positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite vector or a negative/nonfinite mass
/// parameter, and [`Error::NoValue`] when the total mass parameter is zero or nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::merge_pair;
/// let (mu, pos, vel) = merge_pair(
///     1.0_f64, [0.0; 3], [0.0; 3], 1.0, [2.0, 0.0, 0.0], [0.0; 3],
/// )?;
/// assert!((mu - 2.0).abs() < 1e-12);
/// assert!((pos[0] - 1.0).abs() < 1e-12);
/// assert!(vel.iter().all(|v| v.abs() < 1e-12));
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// Call it when [`crate::linear_collision_time`] reports a contact. Then remove the two old
/// bodies from your lists and add the new one. [`crate::center_of_mass`] uses the same
/// averages. Background: [Inelastic
/// collision](https://en.wikipedia.org/wiki/Inelastic_collision).
///
/// # See also
///
/// [`linear_collision_time`] detects contact before a merge.
/// [`crate::invariants::center_of_mass`] computes the center of mass of a system.
///
/// # Units
///
/// `mu1`, `mu2` and the returned mass parameter in `L^3/t^2`; positions in `L`; velocities in
/// `L/t`.
///
/// # Domain
///
/// Mass parameters are finite and nonnegative, and at least one is positive; vectors are finite.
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
/// Kind: derived. Method: `docs/methods/encounter.md#merge_pair`
/// - No outside source is named; the method file holds the derivation.
pub fn merge_pair<T: Float>(
    mu1: T,
    r1: [T; 3],
    v1: [T; 3],
    mu2: T,
    r2: [T; 3],
    v2: [T; 3],
) -> Result<(T, [T; 3], [T; 3]), Error> {
    check_finite("mu1", mu1)?;
    if mu1 < T::ZERO {
        return Err(invalid("mu1", "must be at least 0"));
    }
    check_vectors("r1", &[r1], 1)?;
    check_vectors("v1", &[v1], 1)?;
    check_finite("mu2", mu2)?;
    if mu2 < T::ZERO {
        return Err(invalid("mu2", "must be at least 0"));
    }
    check_vectors("r2", &[r2], 1)?;
    check_vectors("v2", &[v2], 1)?;
    let mu = mu1 + mu2;
    if mu == T::ZERO || !mu.is_finite() {
        return Err(no_value(
            "the combined mass parameter is not finite and positive",
        ));
    }
    let w = mu2 / mu;
    Ok((
        mu,
        add(r1, scale(w, sub(r2, r1))),
        add(v1, scale(w, sub(v2, v1))),
    ))
}

/// Tells you how much of a force to treat as a close force and how much as a far force. It
/// rises smoothly from 0 to 1 as the distance grows.
///
/// Smooth fifth degree changeover weight for a hybrid encounter split.
///
/// The transition runs from zero at `r = 0.1 * r_crit` to one at `r = r_crit`.
///
/// # Usage
///
/// Multiply the close and far parts of a pair force by complementary weights.
/// `r` and `r_crit` use the same length unit; the transition spans 0.1 to 1.0 times `r_crit`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] when `r` is nonfinite or negative, or `r_crit`
/// is nonfinite or nonpositive. Returns [`Error::NoValue`] if the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::changeover_weight;
/// assert_eq!(changeover_weight(1.0_f64, 1.0).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`crate::changeover_weight_derivative`] gives its slope. Use it with
/// [`crate::mutual_hill_radius`] or your own choice of `r_crit`. The drawing in this section
/// shows the curve. Background: [Smoothstep](https://en.wikipedia.org/wiki/Smoothstep).
///
/// # See also
///
/// [`changeover_weight_derivative`] gives the radial slope of the transition.
///
/// # Units
///
/// `r` and `r_crit` use one length unit `L`; the weight has no unit.
///
/// # Domain
///
/// `r` is finite and nonnegative; `r_crit` is finite and positive. The result is in `[0, 1]`.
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
/// Kind: derived. Method: `docs/methods/encounter.md#changeover_weight`
/// - No outside source is named; the method file holds the derivation.
pub fn changeover_weight<T: Float>(r: T, r_crit: T) -> Result<T, Error> {
    check_finite("r", r)?;
    if r < T::ZERO {
        return Err(invalid("r", "must be at least 0"));
    }
    check_finite("r_crit", r_crit)?;
    if r_crit <= T::ZERO {
        return Err(invalid("r_crit", "must be above 0"));
    }
    let y = (r - r_crit / T::from(10)) / (r_crit * T::from(9) / T::from(10));
    if y <= T::ZERO {
        Ok(T::ZERO)
    } else if y >= T::ONE {
        Ok(T::ONE)
    } else {
        finite_value(y * y * y * (T::from(10) + y * (T::from(6) * y - T::from(15))))
    }
}

/// Tells you how fast `changeover_weight` changes with distance. You need it when a force must
/// stay consistent across the changeover.
///
/// Derivative with respect to radius of [`changeover_weight`].
///
/// # Usage
///
/// Use the slope to account for the radial variation of a hybrid force split.
/// Inputs use the same length unit as [`changeover_weight`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid radii, and [`Error::NoValue`] if
/// the derivative is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::changeover_weight_derivative;
/// assert_eq!(changeover_weight_derivative(0.05_f64, 1.0).unwrap().to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// It belongs to [`crate::changeover_weight`]. Use both when the force and its change with
/// distance must agree. Background: [Smoothstep](https://en.wikipedia.org/wiki/Smoothstep).
///
/// # See also
///
/// [`changeover_weight`] gives the corresponding weight.
///
/// # Units
///
/// `r` and `r_crit` use one length unit `L`; the derivative is in `1/L`.
///
/// # Domain
///
/// `r` is finite and nonnegative; `r_crit` is finite and positive.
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
/// Kind: derived. Method: `docs/methods/encounter.md#changeover_weight_derivative`
/// - No outside source is named; the method file holds the derivation.
pub fn changeover_weight_derivative<T: Float>(r: T, r_crit: T) -> Result<T, Error> {
    check_finite("r", r)?;
    if r < T::ZERO {
        return Err(invalid("r", "must be at least 0"));
    }
    check_finite("r_crit", r_crit)?;
    if r_crit <= T::ZERO {
        return Err(invalid("r_crit", "must be above 0"));
    }
    let y = (r - r_crit / T::from(10)) / (r_crit * T::from(9) / T::from(10));
    if y <= T::ZERO || y >= T::ONE {
        Ok(T::ZERO)
    } else {
        finite_value(
            (T::from(30) * y * y - T::from(60) * y * y * y + T::from(30) * y * y * y * y)
                / (r_crit * T::from(9) / T::from(10)),
        )
    }
}

/// Tells you how close two planets must be before their pull on each other matters more than
/// the star. You need it to judge if two orbits are safe.
///
/// Mutual Hill radius for two bodies orbiting a central mass.
///
/// # Usage
///
/// Estimate the spacing scale of two bodies with semimajor axes `a1` and `a2`.
/// Both body gravitational parameters may be zero; the central parameter must be positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonpositive/nonfinite semimajor axis or
/// central parameter, or negative/nonfinite body parameters. Returns [`Error::NoValue`]
/// if the computed radius is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::mutual_hill_radius;
/// let radius = mutual_hill_radius(1.0_f64, 1.0, 0.0, 0.0, 1.0).unwrap();
/// assert_eq!(radius.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`crate::hill_radius`] for one body. Use this result to choose `r_crit` for
/// [`crate::changeover_weight`], or to judge an orbit pair before [`crate::wisdom_holman`].
/// Background: [Hill sphere](https://en.wikipedia.org/wiki/Hill_sphere).
///
/// # See also
///
/// [`crate::timescales::hill_radius`] gives the periapsis Hill radius for one body.
///
/// # Units
///
/// `a1`, `a2` and the result in `L`; `mu1`, `mu2`, `mu_central` in `L^3/t^2`.
///
/// # Domain
///
/// `a1`, `a2` and `mu_central` are finite and positive; `mu1` and `mu2` are finite and nonnegative.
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
/// Kind: definition. Method: `docs/methods/encounter.md#mutual_hill_radius`
/// - No outside source is named; the method file holds the derivation.
pub fn mutual_hill_radius<T: Float>(
    a1: T,
    a2: T,
    mu1: T,
    mu2: T,
    mu_central: T,
) -> Result<T, Error> {
    for (name, value) in [("a1", a1), ("a2", a2)] {
        check_finite(name, value)?;
        if value <= T::ZERO {
            return Err(invalid(name, "must be above 0"));
        }
    }
    for (name, value) in [("mu1", mu1), ("mu2", mu2)] {
        check_finite(name, value)?;
        if value < T::ZERO {
            return Err(invalid(name, "must be at least 0"));
        }
    }
    check_finite("mu_central", mu_central)?;
    if mu_central <= T::ZERO {
        return Err(invalid("mu_central", "must be above 0"));
    }
    let ratio = (mu1 + mu2) / (T::from(3) * mu_central);
    finite_value(ratio.cbrt() * ((a1 + a2) / T::TWO))
}

fn finite_value<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(no_value("the encounter quantity is not finite"))
    }
}
include!("encounter_u.rs");

#[rustfmt::skip]
#[path = "generated/encounter.rs"]
mod forms;
pub use forms::*;
