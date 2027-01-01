// Analytic uncertainty forms, included by invariants.rs.
use crate::uncertain::{Measured, Unavailable, Uncertain, UncertainError, Warning, warn};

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

