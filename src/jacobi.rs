//! Jacobi coordinates of an N-body system: each body relative to the center of mass of the
//! bodies before it, and the center of mass of all bodies (the coordinates of hierarchical
//! systems and of Wisdom-Holman integrators).
//!
//! Definition, bodies in the order of the slices: `M_k = mu_0 + .. + mu_k`; `R_k` = the center
//! of mass of the bodies `0 ..= k`; Jacobi coordinate `rho_k = r_k - R_{k-1}` for `k >= 1` and
//! `rho_0 = R_{n-1}`. The velocities are mapped in the same way. `from_jacobi` gets the Jacobi
//! coordinates in `pos` and `vel` and writes the body coordinates.
//!
//! Inputs, checked first in this order, with the helpers of `src/error.rs`:
//! `crate::error::check_mu(mu)`; then `mu[0] > 0` (else `invalid("mu", ..)`: `M_0` divides);
//! `check_vectors("pos", pos, n)`; `check_vectors("vel", vel, n)`; `check_len("out_pos",
//! out_pos.len(), n)`; `check_len("out_vel", out_vel.len(), n)`.
//!
//! Method (design point N11 of `PLAN.md`; the fixtures were measured with this operation
//! order; each line is done for each part `c`, positions and velocities in the same way):
//!
//! ```text
//! to_jacobi:   s = mu[0] * x[0]; m = mu[0]
//!              for k in 1 .. n: out[k] = x[k] - s / m; s = s + mu[k] * x[k]; m = m + mu[k]
//!              out[0] = s / m
//! from_jacobi: m = mu[0]; t = 0
//!              for j in 1 .. n: m = m + mu[j]; q = mu[j] / m; t = t + q * rho[j]
//!              big = rho[0] - t; out[0] = big; m = mu[0]
//!              for k in 1 .. n: out[k] = rho[k] + big; m = m + mu[k]; q = mu[k] / m;
//!                               big = big + q * rho[k]
//! ```
//!
//! (`from_jacobi` uses the forward sum `R_k = R_{k-1} + (mu_k / M_k) rho_k`, so no step
//! divides a difference.)
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`, functions `to_jacobi` and
//! `from_jacobi`; no `args`; result vector per body `[x, y, z, vx, vy, vz]` of the output
//! (`tests/common/mod.rs`, `flat`). The case `short_out` passes an `out_pos` one entry short.

use crate::error::{Error, check_finite, check_len, check_mu, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::vector::{add, dot, norm, scale, sub};

/// Checks all arguments before either output is written.
fn check_inputs<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &[[T; 3]],
    out_vel: &[[T; 3]],
) -> Result<(), Error> {
    check_mu(mu)?;
    if !mu.first().is_some_and(|&m| m > T::ZERO) {
        return Err(invalid("mu", "the first value must be above 0"));
    }
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("out_pos", out_pos.len(), n)?;
    check_len("out_vel", out_vel.len(), n)
}

/// Checks that arithmetic produced finite coordinates and a finite total mass.
fn check_result<T: Float>(mass: T, out: &[[T; 3]]) -> Result<(), Error> {
    if mass.is_finite() && out.iter().flatten().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(no_value(
            "the coordinate transform exceeds the range of the type",
        ))
    }
}

/// Maps one validated vector slice to Jacobi coordinates in body order.
fn forward<T: Float>(mu: &[T], x: &[[T; 3]], out: &mut [[T; 3]]) -> Result<(), Error> {
    let mut rows = mu.iter().zip(x).zip(out.iter_mut());
    let Some(((&m0, &x0), first)) = rows.next() else {
        return Err(invalid("mu", "must hold at least one body"));
    };
    let mut mass = m0;
    let mut sum = scale(m0, x0);
    for ((&m, &value), target) in rows {
        for ((part, &xc), &sc) in target.iter_mut().zip(&value).zip(&sum) {
            *part = xc - sc / mass;
        }
        sum = add(sum, scale(m, value));
        mass = mass + m;
    }
    for (part, &sc) in first.iter_mut().zip(&sum) {
        *part = sc / mass;
    }
    check_result(mass, out)
}

/// Maps one validated Jacobi slice back using forward center-of-mass updates.
fn inverse<T: Float>(mu: &[T], x: &[[T; 3]], out: &mut [[T; 3]]) -> Result<(), Error> {
    let Some((&m0, &x0)) = mu.first().zip(x.first()) else {
        return Err(invalid("mu", "must hold at least one body"));
    };
    let mut mass = m0;
    let mut sum = [T::ZERO; 3];
    for (&m, &value) in mu.iter().zip(x).skip(1) {
        mass = mass + m;
        let q = m / mass;
        sum = add(sum, scale(q, value));
    }
    let total_mass = mass;
    let mut big = sub(x0, sum);
    let mut targets = out.iter_mut();
    if let Some(first) = targets.next() {
        *first = big;
    }
    mass = m0;
    for ((&m, &value), target) in mu.iter().zip(x).skip(1).zip(targets) {
        *target = add(value, big);
        mass = mass + m;
        let q = m / mass;
        big = add(big, scale(q, value));
    }
    check_result(total_mass, out)
}

/// Describes each body relative to the group of bodies before it. You need it for systems such
/// as a star with planets.
///
/// Converts body positions and velocities to Jacobi coordinates without allocation.
///
/// # Usage
///
/// Use for hierarchical coordinates relative to the center of mass of earlier
/// bodies; use [`crate::to_center_of_mass_frame`] for a single shared origin instead.
/// `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2`, with `mu[0] > 0`.
/// `pos` and `vel` have one finite vector per body in `L` and `L/t`; `out_pos` and
/// `out_vel` have the same length and retain those units. Output contents are ignored.
/// Entry 0 is the whole-system center of mass; later entries are relative to the
/// preceding bodies' center of mass. Body order matters; do not put a test particle first.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: `mu` must be nonempty, finite,
/// nonnegative, with its first value positive; `pos` and `vel` must be finite
/// with one entry per body; `out_pos` and `out_vel` must have one entry per body.
/// [`Error::NoValue`] if arithmetic produces a nonfinite coordinate or total mass.
/// After an arithmetic error the output slices hold unspecified values.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::to_jacobi;
/// let (mut p, mut v) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
/// to_jacobi(&[1.0_f64, 1.0], &[[0.0; 3], [2.0, 0.0, 0.0]],
///           &[[0.0; 3]; 2], &mut p, &mut v).unwrap();
/// assert_eq!(p, [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
/// assert_eq!(v, [[0.0; 3]; 2]);
/// ```
///
/// # How it fits
///
/// [`crate::from_jacobi`] undoes it. [`crate::wisdom_holman`] uses these coordinates inside.
/// [`crate::center_of_mass`] gives only entry 0. Background: [Jacobi
/// coordinates](https://en.wikipedia.org/wiki/Jacobi_coordinates).
///
/// # See also
///
/// [`crate::from_jacobi`]: inverse transform.
/// [`crate::center_of_mass`]: returns only the bulk position and velocity.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `out_pos` in `L`; `vel` and `out_vel` in `L/t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. `mu[0] >
/// 0`; the output slices have the body length.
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
/// Kind: definition. Method: `docs/methods/jacobi.md#to_jacobi`
/// - No outside source is named; the method file holds the derivation.
pub fn to_jacobi<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &mut [[T; 3]],
    out_vel: &mut [[T; 3]],
) -> Result<(), Error> {
    check_inputs(mu, pos, vel, out_pos, out_vel)?;
    forward(mu, pos, out_pos)?;
    forward(mu, vel, out_vel)
}

/// Turns the Jacobi coordinates back into the position and velocity of each body.
///
/// Converts Jacobi positions and velocities back to body coordinates without allocation.
///
/// # Usage
///
/// Use to recover body coordinates from [`crate::to_jacobi`] output, keeping the
/// same body order and masses. `mu = G m` is nonempty, finite and nonnegative in
/// `L^3/t^2`, with `mu[0] > 0`. Jacobi `pos` and `vel` have one finite vector per
/// body in `L` and `L/t`; `out_pos` and `out_vel` have the same length and units.
/// Output contents are ignored. Input entry 0 is the whole-system center of mass,
/// not the first body's position; later entries are relative coordinates.
/// Do not reorder bodies or put a test particle first.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: `mu` must be nonempty, finite,
/// nonnegative, with its first value positive; Jacobi inputs `pos` and `vel`
/// must be finite with one entry per body; `out_pos` and `out_vel` must have
/// one entry per body. [`Error::NoValue`] if arithmetic produces a nonfinite
/// coordinate or total mass. After an arithmetic error the outputs are unspecified.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::from_jacobi;
/// let (mut p, mut v) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
/// from_jacobi(&[1.0_f64, 1.0], &[[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
///             &[[0.0; 3]; 2], &mut p, &mut v).unwrap();
/// assert_eq!(p, [[0.0; 3], [2.0, 0.0, 0.0]]);
/// assert_eq!(v, [[0.0; 3]; 2]);
/// ```
///
/// # How it fits
///
/// Use it after [`crate::to_jacobi`] or after your own work in Jacobi coordinates.
/// [`crate::wisdom_holman`] calls it at the end of a run. Background: [Jacobi
/// coordinates](https://en.wikipedia.org/wiki/Jacobi_coordinates).
///
/// # See also
///
/// [`crate::to_jacobi`]: forward transform.
/// [`crate::to_center_of_mass_frame`]: removes the bulk motion in body coordinates.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; Jacobi `pos` and `out_pos` in `L`; Jacobi `vel` and `out_vel` in `L/t`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. `mu[0] >
/// 0`; the output slices have the body length.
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
/// Kind: derived. Method: `docs/methods/jacobi.md#from_jacobi`
/// - No outside source is named; the method file holds the derivation.
pub fn from_jacobi<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    out_pos: &mut [[T; 3]],
    out_vel: &mut [[T; 3]],
) -> Result<(), Error> {
    check_inputs(mu, pos, vel, out_pos, out_vel)?;
    inverse(mu, pos, out_pos)?;
    inverse(mu, vel, out_vel)
}

/// Stumpff functions, using a convergent series near the removable singularity.
fn stumpff<T: Float>(z: T) -> (T, T) {
    if z.abs() < T::from_f64(0.1) {
        let (mut c, mut s) = (T::HALF, T::ONE / T::from(6));
        let (mut dc, mut ds) = (c, s);
        for k in 1_u16..=12 {
            dc = -dc * z / T::from((2 * k + 1) * (2 * k + 2));
            ds = -ds * z / T::from((2 * k + 2) * (2 * k + 3));
            c = c + dc;
            s = s + ds;
        }
        (c, s)
    } else if z > T::ZERO {
        let q = z.sqrt();
        ((T::ONE - q.cos()) / z, (q - q.sin()) / (q * z))
    } else {
        let q = (-z).sqrt();
        ((T::ONE - q.cosh()) / z, (q.sinh() - q) / (q * (-z)))
    }
}

/// The residual of the universal Kepler equation and its derivative (the distance).
fn kepler_residual<T: Float>(r0: T, radial: T, root_gm: T, alpha: T, dt: T, chi: T) -> (T, T) {
    let z = alpha * chi * chi;
    let (c, s) = stumpff(z);
    let a = r0 * radial / root_gm;
    let b = T::ONE - alpha * r0;
    let residual = a * chi * chi * c + b * chi * chi * chi * s + r0 * chi - root_gm * dt;
    let derivative = a * chi * (T::ONE - z * s) + b * chi * chi * c + r0;
    (residual, derivative)
}

/// Solves the universal Kepler equation. The residual rises with `chi` (its derivative is the
/// distance), so a bracket and bisection find the root when the Newton updates of
/// [`universal_anomaly`] do not converge.
fn universal_anomaly_bracketed<T: Float>(
    r0: T,
    radial: T,
    root_gm: T,
    alpha: T,
    dt: T,
) -> Result<T, Error> {
    let fail = || no_value("the universal Kepler iteration did not converge");
    let residual = |chi: T| kepler_residual(r0, radial, root_gm, alpha, dt, chi).0;
    let (mut low, mut high) = (T::ZERO, T::ZERO);
    let mut step = if alpha > T::ZERO {
        T::ONE / (alpha.sqrt() + T::EPSILON)
    } else {
        r0 / root_gm
    };
    let forward = dt > T::ZERO;
    let mut found = false;
    for _ in 0..200 {
        let edge = if forward { step } else { -step };
        let value = residual(edge);
        if !value.is_finite() {
            return Err(fail());
        }
        if (value >= T::ZERO) == forward {
            if forward {
                high = edge;
            } else {
                low = edge;
            }
            found = true;
            break;
        }
        if forward {
            low = edge;
        } else {
            high = edge;
        }
        step = step * T::TWO;
    }
    if !found {
        return Err(fail());
    }
    for _ in 0..300 {
        let mid = (low + high) * T::HALF;
        if mid == low || mid == high {
            break;
        }
        let value = residual(mid);
        if !value.is_finite() {
            return Err(fail());
        }
        if value > T::ZERO {
            high = mid;
        } else {
            low = mid;
        }
    }
    Ok((low + high) * T::HALF)
}

/// Solves the universal Kepler equation with at most 50 Newton updates, then by bisection.
fn universal_anomaly<T: Float>(r0: T, radial: T, root_gm: T, alpha: T, dt: T) -> Result<T, Error> {
    universal_anomaly_newton(r0, radial, root_gm, alpha, dt)
        .or_else(|_| universal_anomaly_bracketed(r0, radial, root_gm, alpha, dt))
}

/// Solves the universal Kepler equation with at most 50 Newton updates.
fn universal_anomaly_newton<T: Float>(
    r0: T,
    radial: T,
    root_gm: T,
    alpha: T,
    dt: T,
) -> Result<T, Error> {
    let mut chi = if alpha > T::ZERO {
        root_gm * alpha * dt
    } else {
        root_gm * dt / r0
    };
    for _ in 0..50 {
        let z = alpha * chi * chi;
        let (c, s) = stumpff(z);
        let a = r0 * radial / root_gm;
        let b = T::ONE - alpha * r0;
        let residual = a * chi * chi * c + b * chi * chi * chi * s + r0 * chi - root_gm * dt;
        let derivative = a * chi * (T::ONE - z * s) + b * chi * chi * c + r0;
        let delta = residual / derivative;
        chi = chi - delta;
        if !chi.is_finite() || !delta.is_finite() {
            break;
        }
        if delta.abs() <= T::from(4) * T::EPSILON * chi.abs() {
            return Ok(chi);
        }
    }
    Err(no_value("the universal Kepler iteration did not converge"))
}

/// Tells you where two bodies are after some time, when only their own pull counts. You need it
/// for a body on an orbit.
///
/// Advances a two-body relative state by the universal-variable f and g functions.
///
/// Returns `[position, velocity]` after the signed time `dt`, with gravitational
/// parameter `gm`. A zero step preserves the input bits. Stumpff functions use
/// a series for `|alpha chi²| < 0.1`, and trigonometric or hyperbolic forms otherwise.
/// Newton iteration starts at `sqrt(gm) alpha dt` for positive alpha, otherwise
/// `sqrt(gm) dt / |pos|`; it stops at `|delta chi| <= 4 epsilon |chi|`.
///
/// # Usage
///
/// Supply a positive gravitational parameter and the relative position and
/// velocity of a two-body orbit. The signed step advances or reverses that
/// relative state; the returned array contains the new position and velocity.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `gm` is nonfinite or nonpositive, `pos` is
/// nonfinite or zero, `vel` is nonfinite, or `dt` is nonfinite, checked in that
/// order. [`Error::NoValue`] if 50 Newton updates do not converge, or if
/// intermediate arithmetic or the resulting state has no finite value.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::jacobi::kepler_drift;
/// let [pos, vel] = kepler_drift(1.0_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.1)?;
/// assert!((pos[0] - 0.1_f64.cos()).abs() < 1e-12);
/// assert!((vel[0] + 0.1_f64.sin()).abs() < 1e-12);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::wisdom_holman`] calls it for every body, in Jacobi coordinates from
/// [`crate::to_jacobi`]. Use [`crate::pair_semi_major_axis`] and [`crate::pair_eccentricity`]
/// to describe the same orbit. Background: [Universal variable
/// formulation](https://en.wikipedia.org/wiki/Universal_variable_formulation).
///
/// # See also
///
/// [`to_jacobi`] forms relative coordinates for a system.
/// [`from_jacobi`] recovers Cartesian coordinates.
///
/// # Units
///
/// `gm` in `L^3/t^2`; `pos` and the returned position in `L`; `vel` and the returned velocity in
/// `L/t`; `dt` in `t`.
///
/// # Domain
///
/// `gm` is finite and positive; `pos` is finite and nonzero; `vel` is finite; `dt` is finite and
/// signed.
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
/// Kind: algorithm. Method: `docs/methods/jacobi.md#kepler_drift`
/// - No outside source is named; the method file holds the derivation.
/// - Open gap: no source was read; no full derivation in the method notes
pub fn kepler_drift<T: Float>(
    gm: T,
    pos: [T; 3],
    vel: [T; 3],
    dt: T,
) -> Result<[[T; 3]; 2], Error> {
    check_finite("gm", gm)?;
    if gm <= T::ZERO {
        return Err(invalid("gm", "must be above 0"));
    }
    check_vectors("pos", &[pos], 1)?;
    if pos.iter().all(|&x| x == T::ZERO) {
        return Err(invalid("pos", "must be nonzero"));
    }
    check_vectors("vel", &[vel], 1)?;
    check_finite("dt", dt)?;
    if dt == T::ZERO {
        return Ok([pos, vel]);
    }
    let r0 = norm(pos);
    let root_gm = gm.sqrt();
    let radial = dot(pos, vel) / r0;
    let alpha = T::TWO / r0 - dot(vel, vel) / gm;
    let chi = universal_anomaly(r0, radial, root_gm, alpha, dt)?;
    let (c, s) = stumpff(alpha * chi * chi);
    let f = T::ONE - chi * chi * c / r0;
    let g = dt - chi * chi * chi * s / root_gm;
    let next_pos = add(scale(f, pos), scale(g, vel));
    let r = norm(next_pos);
    let fd = root_gm / (r * r0) * (alpha * chi * chi * chi * s - chi);
    let gd = T::ONE - chi * chi * c / r;
    let result = [next_pos, add(scale(fd, pos), scale(gd, vel))];
    if r > T::ZERO && r.is_finite() && result.iter().flatten().all(|x| x.is_finite()) {
        Ok(result)
    } else {
        Err(no_value("the Kepler drift exceeds the range of the type"))
    }
}

/// Applies one perturbation kick, borrowing Cartesian velocity storage for Jacobi forces.
fn perturbation<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    work: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    jpos: &[[T; 3]],
    jvel: &mut [[T; 3]],
    h: T,
) -> Result<(), Error> {
    inverse(mu, jpos, pos)?;
    crate::gravity::accelerations(mu, pos, T::ZERO, acc)?;
    forward(mu, acc, work)?;
    let central = *mu.first().ok_or_else(|| no_value("missing central mass"))?;
    let mut mass = central;
    for (((&m, &r), a), v) in mu.iter().zip(jpos).zip(work.iter_mut()).zip(jvel).skip(1) {
        let previous = mass;
        mass = mass + m;
        let gm = central * mass / previous;
        let radius = norm(r);
        *a = add(*a, scale(gm / (radius * radius * radius), r));
        *v = add(*v, scale(h, *a));
    }
    check_result(mass, work)
}

/// Moves a system with one heavy body and light bodies on orbits forward in time, and it takes
/// big steps. You need it for planets around a star.
///
/// Advances a hierarchical system with Jacobi Wisdom-Holman kick-drift-kick splitting.
/// # Usage
/// Body 0 has positive mass; all masses are finite and nonnegative. All slices have
/// one vector per body. Signed `dt` has time units; no softening. Body i uses Kepler
/// parameter `mu[0] * M_i / M_(i-1)` for cumulative mass `M_i`; entry 0 drifts linearly.
/// Zero time or steps check forces and preserve state. Scratch contents are unspecified.
/// # Errors
/// [`Error::InvalidInput`] checks masses, positions, velocities, acceleration length,
/// finite time, Jacobi scratch lengths, then positive central mass, in that order.
/// [`Error::NoValue`] covers singularities, nonfinite arithmetic and inner failures;
/// state may be partially advanced. Initial validation failures leave state unchanged.
/// # Examples
/// ```
/// use ricemath_nbody::jacobi::wisdom_holman;
/// let (mut p, mut v) = ([[0.0_f64; 3]], [[1.0, 0.0, 0.0]]);
/// let (mut a, mut jp, mut jv) = ([[0.0; 3]], [[0.0; 3]], [[0.0; 3]]);
/// wisdom_holman(&[1.0], &mut p, &mut v, &mut a, &mut jp, &mut jv, 0.5, 2)?;
/// assert_eq!(p, [[1.0, 0.0, 0.0]]);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
/// # How it fits
///
/// It builds on [`crate::to_jacobi`], [`crate::kepler_drift`] and [`crate::from_jacobi`]. Use
/// [`crate::leapfrog_kdk`] when the bodies are not one heavy body with light ones. Background:
/// [Symplectic integrator](https://en.wikipedia.org/wiki/Symplectic_integrator).
///
/// # See also
/// [`to_jacobi`], [`from_jacobi`]; [`crate::leapfrog_kdk`] uses Cartesian drifts.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `jpos` in `L`; `vel` and `jvel` in `L/t`; `acc` in `L/t^2`;
/// `dt` in `t`; `steps` is a count. No softening.
///
/// # Domain
///
/// All slices have one vector per body; `mu` is finite and nonnegative with `mu[0] > 0`; positions
/// and velocities are finite; `dt` is finite and signed; `steps` is any `u32`.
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
/// Kind: algorithm. Method: `docs/methods/jacobi.md#wisdom_holman`
/// - Wisdom, J. and Holman, M. (1991), Symplectic maps for the n-body problem: locator missing; read: none; role: algorithm.
/// - Open gap: the paper was not read (read none, locator missing)
pub fn wisdom_holman<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    acc: &mut [[T; 3]],
    jpos: &mut [[T; 3]],
    jvel: &mut [[T; 3]],
    dt: T,
    steps: u32,
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("acc", acc.len(), n)?;
    check_finite("dt", dt)?;
    check_len("jpos", jpos.len(), n)?;
    check_len("jvel", jvel.len(), n)?;
    let central = *mu
        .first()
        .filter(|&&m| m > T::ZERO)
        .ok_or_else(|| invalid("mu", "the first value must be above 0"))?;
    let inner_error = |_| no_value("Wisdom-Holman inner evaluation failed");
    crate::gravity::accelerations(mu, pos, T::ZERO, acc).map_err(inner_error)?;
    if steps == 0 || dt == T::ZERO {
        return Ok(());
    }
    to_jacobi(mu, pos, vel, jpos, jvel).map_err(inner_error)?;
    for _ in 0..steps {
        perturbation(mu, pos, vel, acc, jpos, jvel, dt * T::HALF).map_err(inner_error)?;
        let mut mass = central;
        for (((&m, r), v), i) in mu.iter().zip(jpos.iter_mut()).zip(jvel.iter_mut()).zip(0..) {
            if i == 0 {
                *r = add(*r, scale(dt, *v));
            } else {
                let previous = mass;
                mass = mass + m;
                [*r, *v] =
                    kepler_drift(central * mass / previous, *r, *v, dt).map_err(inner_error)?;
            }
        }
        perturbation(mu, pos, vel, acc, jpos, jvel, dt * T::HALF).map_err(inner_error)?;
        check_result(mass, jvel)?;
    }
    from_jacobi(mu, jpos, jvel, pos, vel).map_err(inner_error)
}

#[cfg(test)]
mod mutation_tests {
    use super::{stumpff, universal_anomaly};
    use crate::{Error, Float};

    /// Given a zero argument, when evaluating the removable singularity, then exact limits hold.
    #[test]
    fn stumpff_zero_has_exact_limits() {
        let (c, s) = stumpff(0.0_f64);
        assert_eq!(c.to_bits(), 0.5_f64.to_bits());
        assert_eq!(s.to_bits(), (1.0_f64 / 6.0).to_bits());
    }

    /// Given either signed zero, when evaluating Stumpff functions, then both exact limits hold.
    #[test]
    fn stumpff_signed_zeros_use_the_series_in_both_types() {
        for z in [0.0_f64, -0.0] {
            let (c, s) = stumpff(z);
            assert_eq!(c.to_bits(), 0.5_f64.to_bits());
            assert_eq!(s.to_bits(), (1.0_f64 / 6.0).to_bits());
        }
        for z in [0.0_f32, -0.0] {
            let (c, s) = stumpff(z);
            assert_eq!(c.to_bits(), 0.5_f32.to_bits());
            assert_eq!(s.to_bits(), (1.0_f32 / 6.0).to_bits());
        }
    }

    /// Given the series threshold, when reconstructing sine and cosine, then their bits agree.
    #[test]
    fn stumpff_threshold_reconstructs_trigonometric_values() {
        let z = 0.1_f32;
        let (c, s) = stumpff(z);
        let q = Float::sqrt(z);
        assert_eq!((1.0 - z * c).to_bits(), Float::cos(q).to_bits());
        assert_eq!((q * (1.0 - z * s)).to_bits(), Float::sin(q).to_bits());
    }

    /// Given radial parabolic motion with a known anomaly, when solved, then the exact root holds.
    #[test]
    fn parabolic_anomaly_matches_exact_roots() {
        // With zero radial speed, r0=2 and sqrt(gm)=2, chi=2 corresponds to dt=8/3.
        let chi = universal_anomaly(2.0_f64, 0.0, 2.0, 0.0, 8.0 / 3.0).unwrap();
        assert!(Float::abs(chi - 2.0) <= 8.0 * f64::EPSILON);
        // r0=1, radial=1 and sqrt(gm)=1 give dt=5/3 at chi=1.
        let chi = universal_anomaly(1.0_f64, 1.0, 1.0, 0.0, 5.0 / 3.0).unwrap();
        assert!(Float::abs(chi - 1.0) <= 8.0 * f64::EPSILON);
    }

    /// Given a wide hyperbolic orbit, when solving, then a finite anomaly lies below one.
    #[test]
    fn hyperbolic_seed_stays_in_range() {
        let chi = universal_anomaly(100.0_f64, 0.0, 1e100, -1.0, 1e-98).unwrap();
        assert!(chi > 0.0 && chi < 1.0);
    }

    /// Given a parabolic root reached on the last update, when solving, then the budget suffices.
    #[test]
    fn parabolic_seed_keeps_the_last_newton_update() {
        // The exact time for chi=20000 is (chi^3 + 6 chi) / 6.
        let chi = universal_anomaly(1.0_f64, 0.0, 1.0, 0.0, 4_000_000_060_000.0 / 3.0).unwrap();
        assert!(Float::abs(chi - 20_000.0) <= 8.0 * f64::EPSILON * 20_000.0);
    }

    /// Given a nonfinite Newton update, when solving, then it cannot be accepted as a root.
    #[test]
    fn nonfinite_anomaly_is_rejected() {
        assert!(matches!(
            universal_anomaly(1.0_f64, 0.0, 1.0, 1.0, f64::MAX),
            Err(Error::NoValue { .. })
        ));
    }
}
