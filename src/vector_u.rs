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
