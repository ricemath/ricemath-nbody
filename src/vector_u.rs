// Independent uncertainty form, included by vector.rs.
use crate::uncertain::{Measured, Unavailable, Uncertain, UncertainError};

/// Scales a measured vector with independent first-order standard deviations.
/// # Usage
/// Each component uses `hypot(a_i s_k, k s_i)`. Nominal bits equal [`scale`].
/// # Errors
/// Returns unavailable when a value or its standard deviation is not representable.
/// # Examples
/// ```
/// use ricemath_nbody::{vector::scale_u, uncertain::Measured};
/// let result = scale_u(Measured::new(2.0_f64, 0.1).unwrap(), [Measured::exact(1.0); 3]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
/// # See also
/// [`scale`] is the plain form.
/// # Units
/// Output units are the product of scalar and vector units, also for standard deviations.
/// # Domain
/// Finite nominal inputs and finite nonnegative standard deviations.
/// # Float types
/// `f32` and `f64`; standard deviations use `f64` and round once.
///
/// Precision: the analytic partial derivatives are `a_i` and `k`; correlations are not represented.
///
/// # References
///
/// Same as `scale`; see its sources.
pub fn scale_u<T: Float>(
    k: Measured<T>,
    a: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let value = scale(k.value(), a.map(|v| v.value()));
    let mut result = value.map(|v| Uncertain {
        value: v,
        std_dev: T::ZERO,
        warning: None,
    });
    for (out, input) in result.iter_mut().zip(a) {
        out.std_dev = T::from_f64(libm::hypot(
            input.value().to_f64() * k.std_dev().to_f64(),
            k.value().to_f64() * input.std_dev().to_f64(),
        ));
        if !out.value.is_finite() || !out.std_dev.is_finite() {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the scaled value or standard deviation is not finite",
            }));
        }
    }
    Ok(result)
}

// Accumulate the independent first-order contributions, retaining native nominal bits.
fn vector_uncertain<T: Float, const N: usize, const M: usize>(
    values: [T; M],
    inputs: [Measured<T>; N],
    gradients: [[f64; N]; M],
) -> Result<[Uncertain<T>; M], UncertainError> {
    let unavailable = UncertainError::Unavailable(Unavailable {
        reason: "the vector value, derivative or standard deviation is not finite",
    });
    if inputs.iter().any(|v| !v.value().is_finite()) {
        return Err(unavailable);
    }
    let mut result = values.map(|value| Uncertain {
        value,
        std_dev: T::ZERO,
        warning: None,
    });
    for (out, gradient) in result.iter_mut().zip(gradients) {
        let mut sd = 0.0;
        for (input, derivative) in inputs.iter().zip(gradient) {
            if input.std_dev() > T::ZERO {
                if !derivative.is_finite() {
                    return Err(unavailable);
                }
                sd = libm::hypot(sd, derivative * input.std_dev().to_f64());
            }
        }
        out.std_dev = T::from_f64(sd);
        if !out.value.is_finite() || !out.std_dev.is_finite() {
            return Err(unavailable);
        }
    }
    Ok(result)
}

/// Independent first-order uncertainty form of [`add`].
///
/// # Usage
/// Inputs are measured vector components; the nominal value keeps the plain call's bits.
/// Input components and the two vectors, when present, are independent. Repeated use of the
/// same measurement does not express correlation. Outputs give marginal standard deviations.
///
/// # Examples
/// ```
/// use ricemath_nbody::{vector::add_u, uncertain::Measured};
/// let result = add_u([Measured::new(3.0_f64, 0.01).unwrap(); 3], [Measured::exact(2.0); 3]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
///
/// # See also
/// [`add`] is the plain form; [`scale_u`] scales a measured vector.
///
/// # Errors
/// Returns unavailable for nonfinite inputs, nominal overflow, standard deviation overflow,
/// or a nonfinite derivative for an input with a nonzero standard deviation.
///
/// # Units
/// Same units as [`add`], including the standard deviation.
///
/// # Domain
/// Finite nominal components and finite nonnegative standard deviations.
///
/// # Float types
/// `f32` and `f64`; derivatives and accumulation use `f64` and round once.
///
/// Precision: analytic derivatives with independent first-order propagation; output
/// correlations are not returned. Large uncertainties can require caller Monte Carlo.
///
/// # References
///
/// Same as `add`; see its sources.
pub fn add_u<T: Float>(
    a: [Measured<T>; 3],
    b: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let [a0, a1, a2] = a;
    let [b0, b1, b2] = b;
    vector_uncertain(
        add(a.map(|v| v.value()), b.map(|v| v.value())),
        [a0, a1, a2, b0, b1, b2],
        [
            [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0, 0.0, 0.0, 1.0],
        ],
    )
}

/// Independent first-order uncertainty form of [`sub`].
///
/// # Usage
/// Inputs are measured vector components; the nominal value keeps the plain call's bits.
/// Input components and the two vectors, when present, are independent. Repeated use of the
/// same measurement does not express correlation. Outputs give marginal standard deviations.
///
/// # Examples
/// ```
/// use ricemath_nbody::{vector::sub_u, uncertain::Measured};
/// let result = sub_u([Measured::new(3.0_f64, 0.01).unwrap(); 3], [Measured::exact(2.0); 3]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
///
/// # See also
/// [`sub`] is the plain form; [`scale_u`] scales a measured vector.
///
/// # Errors
/// Returns unavailable for nonfinite inputs, nominal overflow, standard deviation overflow,
/// or a nonfinite derivative for an input with a nonzero standard deviation.
///
/// # Units
/// Same units as [`sub`], including the standard deviation.
///
/// # Domain
/// Finite nominal components and finite nonnegative standard deviations.
///
/// # Float types
/// `f32` and `f64`; derivatives and accumulation use `f64` and round once.
///
/// Precision: analytic derivatives with independent first-order propagation; output
/// correlations are not returned. Large uncertainties can require caller Monte Carlo.
///
/// # References
///
/// Same as `sub`; see its sources.
pub fn sub_u<T: Float>(
    a: [Measured<T>; 3],
    b: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let [a0, a1, a2] = a;
    let [b0, b1, b2] = b;
    vector_uncertain(
        sub(a.map(|v| v.value()), b.map(|v| v.value())),
        [a0, a1, a2, b0, b1, b2],
        [
            [1.0, 0.0, 0.0, -1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0, 0.0, 0.0, -1.0],
        ],
    )
}

/// Independent first-order uncertainty form of [`dot`].
///
/// # Usage
/// Inputs are measured vector components; the nominal value keeps the plain call's bits.
/// Input components and the two vectors, when present, are independent. Repeated use of the
/// same measurement does not express correlation. Outputs give marginal standard deviations.
///
/// # Examples
/// ```
/// use ricemath_nbody::{vector::dot_u, uncertain::Measured};
/// let result = dot_u([Measured::new(3.0_f64, 0.01).unwrap(); 3], [Measured::exact(2.0); 3]).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
/// [`dot`] is the plain form; [`scale_u`] scales a measured vector.
///
/// # Errors
/// Returns unavailable for nonfinite inputs, nominal overflow, standard deviation overflow,
/// or a nonfinite derivative for an input with a nonzero standard deviation.
///
/// # Units
/// Same units as [`dot`], including the standard deviation.
///
/// # Domain
/// Finite nominal components and finite nonnegative standard deviations.
///
/// # Float types
/// `f32` and `f64`; derivatives and accumulation use `f64` and round once.
///
/// Precision: analytic derivatives with independent first-order propagation; output
/// correlations are not returned. Large uncertainties can require caller Monte Carlo.
///
/// # References
///
/// Same as `dot`; see its sources.
pub fn dot_u<T: Float>(
    a: [Measured<T>; 3],
    b: [Measured<T>; 3],
) -> Result<Uncertain<T>, UncertainError> {
    let [a0, a1, a2] = a;
    let [b0, b1, b2] = b;
    let gradient = [b0, b1, b2, a0, a1, a2].map(|v| v.value().to_f64());
    let [out] = vector_uncertain(
        [dot(a.map(|v| v.value()), b.map(|v| v.value()))],
        [a0, a1, a2, b0, b1, b2],
        [gradient],
    )?;
    Ok(out)
}

/// Independent first-order uncertainty form of [`cross`].
///
/// # Usage
/// Inputs are measured vector components; the nominal value keeps the plain call's bits.
/// Input components and the two vectors, when present, are independent. Repeated use of the
/// same measurement does not express correlation. Outputs give marginal standard deviations.
///
/// # Examples
/// ```
/// use ricemath_nbody::{vector::cross_u, uncertain::Measured};
/// let result = cross_u([Measured::new(3.0_f64, 0.01).unwrap(); 3], [Measured::exact(2.0); 3]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
///
/// # See also
/// [`cross`] is the plain form; [`scale_u`] scales a measured vector.
///
/// # Errors
/// Returns unavailable for nonfinite inputs, nominal overflow, standard deviation overflow,
/// or a nonfinite derivative for an input with a nonzero standard deviation.
///
/// # Units
/// Same units as [`cross`], including the standard deviation.
///
/// # Domain
/// Finite nominal components and finite nonnegative standard deviations.
///
/// # Float types
/// `f32` and `f64`; derivatives and accumulation use `f64` and round once.
///
/// Precision: analytic derivatives with independent first-order propagation; output
/// correlations are not returned. Large uncertainties can require caller Monte Carlo.
///
/// # References
///
/// Same as `cross`; see its sources.
pub fn cross_u<T: Float>(
    a: [Measured<T>; 3],
    b: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let [a0, a1, a2] = a;
    let [b0, b1, b2] = b;
    let [x, y, z] = a.map(|v| v.value().to_f64());
    let [u, v, w] = b.map(|v| v.value().to_f64());
    vector_uncertain(
        cross(a.map(|v| v.value()), b.map(|v| v.value())),
        [a0, a1, a2, b0, b1, b2],
        [
            [0.0, w, -v, 0.0, -z, y],
            [-w, 0.0, u, z, 0.0, -x],
            [v, -u, 0.0, -y, x, 0.0],
        ],
    )
}

/// Independent first-order uncertainty form of [`norm`].
///
/// # Usage
/// Inputs are measured vector components; the nominal value keeps the plain call's bits.
/// Input components and the two vectors, when present, are independent. Repeated use of the
/// same measurement does not express correlation. Outputs give marginal standard deviations.
///
/// # Examples
/// ```
/// use ricemath_nbody::{vector::norm_u, uncertain::Measured};
/// let result = norm_u([Measured::new(3.0_f64, 0.01).unwrap(); 3]).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
/// [`norm`] is the plain form; [`scale_u`] scales a measured vector.
///
/// # Errors
/// Returns unavailable for nonfinite inputs, nominal overflow, standard deviation overflow,
/// or a nonfinite derivative for an input with a nonzero standard deviation.
/// At the origin, the norm is unavailable unless every input is exact.
///
/// # Units
/// Same units as [`norm`], including the standard deviation.
///
/// # Domain
/// Finite nominal components and finite nonnegative standard deviations.
///
/// # Float types
/// `f32` and `f64`; derivatives and accumulation use `f64` and round once.
///
/// Precision: analytic derivatives with independent first-order propagation; output
/// correlations are not returned. Large uncertainties can require caller Monte Carlo.
///
/// # References
///
/// Same as `norm`; see its sources.
pub fn norm_u<T: Float>(a: [Measured<T>; 3]) -> Result<Uncertain<T>, UncertainError> {
    let [x, y, z] = a.map(|v| v.value().to_f64());
    let length = libm::hypot(libm::hypot(x, y), z);
    // At the origin there is no derivative; exact inputs do not require one.
    let [out] = vector_uncertain(
        [norm(a.map(|v| v.value()))],
        a,
        [[x / length, y / length, z / length]],
    )?;
    Ok(out)
}
