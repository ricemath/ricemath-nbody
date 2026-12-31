//! Batch functions: slices in, slices out, with the bits of the scalar function for each lane.
//!
//! Each lane gives the value or the error of the scalar function. A wrong length gives a
//! [`BatchError`] and writes nothing. The work runs in chunks of at most 64 lanes, with no
//! allocation.

mod kernel;

use core::fmt;

use crate::encounter::{changeover_weight, changeover_weight_derivative};
use crate::error::Error;
use crate::float::Float;
use crate::timescales::pair_semi_major_axis;

pub use kernel::batch_kernel;

/// A slice of the wrong length in a batch call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The name of the argument.
    pub name: &'static str,
    /// The length of the output slice.
    pub expected: usize,
    /// The length of the argument.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "slice {} has length {}, expected {}",
            self.name, self.actual, self.expected
        )
    }
}

impl core::error::Error for BatchError {}

fn check_len(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if expected == actual {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            actual,
        })
    }
}

fn run<T: Float, I: Iterator<Item = Result<T, Error>>>(out: &mut [Result<T, Error>], mut lanes: I) {
    for chunk in out.chunks_mut(kernel::CHUNK) {
        kernel::run_chunk(chunk, &mut lanes);
    }
}

/// [`changeover_weight`] for each lane of `r` and `r_crit`.
///
/// # Usage
///
/// Use it to weigh many radii in one call. The lengths of all input slices must equal the length of `out`. The contract is the same for `f32` and `f64`.
///
/// # Errors
///
/// Returns [`BatchError`] when `r` or `r_crit` has not the length of `out`; `out` is not
/// changed. Each lane of `out` holds the scalar result or the scalar error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::batch::changeover_weight_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// changeover_weight_batch(&[0.05, 2.0], &[1.0, 1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(0.0));
/// assert_eq!(out[1], Ok(1.0));
/// ```
///
/// # See also
///
/// [`changeover_weight`] is the scalar function.
///
/// # Units
///
/// `r` and `r_crit` use one length unit `L`; each weight has no unit.
///
/// # Domain
///
/// Each lane follows the scalar function: `r` finite and nonnegative, `r_crit` finite and positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Each lane has the bits of the scalar function.
pub fn changeover_weight_batch<T: Float>(
    r: &[T],
    r_crit: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_len("r", out.len(), r.len())?;
    check_len("r_crit", out.len(), r_crit.len())?;
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if crate::simd::available() {
        crate::simd::weights(r, r_crit, out, false);
        return Ok(());
    }
    run(
        out,
        r.iter().zip(r_crit).map(|(&a, &b)| changeover_weight(a, b)),
    );
    Ok(())
}

/// [`changeover_weight_derivative`] for each lane of `r` and `r_crit`.
///
/// # Usage
///
/// Use it to get many slopes in one call. The lengths of all input slices must equal the length of `out`. The contract is the same for `f32` and `f64`.
///
/// # Errors
///
/// Returns [`BatchError`] when `r` or `r_crit` has not the length of `out`; `out` is not
/// changed. Each lane of `out` holds the scalar result or the scalar error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::batch::changeover_weight_derivative_batch;
/// let mut out = [Ok(1.0_f64); 1];
/// changeover_weight_derivative_batch(&[0.05], &[1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(0.0));
/// ```
///
/// # See also
///
/// [`changeover_weight_derivative`] is the scalar function.
///
/// # Units
///
/// `r` and `r_crit` use one length unit `L`; each slope is in `1/L`.
///
/// # Domain
///
/// Each lane follows the scalar function: `r` finite and nonnegative, `r_crit` finite and positive.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Each lane has the bits of the scalar function.
pub fn changeover_weight_derivative_batch<T: Float>(
    r: &[T],
    r_crit: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_len("r", out.len(), r.len())?;
    check_len("r_crit", out.len(), r_crit.len())?;
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if crate::simd::available() {
        crate::simd::weights(r, r_crit, out, true);
        return Ok(());
    }
    run(
        out,
        r.iter()
            .zip(r_crit)
            .map(|(&a, &b)| changeover_weight_derivative(a, b)),
    );
    Ok(())
}

/// [`pair_semi_major_axis`] for each lane of `mu_pair`, `dr` and `dv`.
///
/// # Usage
///
/// Use it to size many orbits in one call. The lengths of all input slices must equal the length of `out`. The contract is the same for `f32` and `f64`.
///
/// # Errors
///
/// Returns [`BatchError`] when `mu_pair`, `dr` or `dv` has not the length of `out`; `out` is
/// not changed. Each lane of `out` holds the scalar result or the scalar error.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::batch::pair_semi_major_axis_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// pair_semi_major_axis_batch(&[1.0], &[[1.0, 0.0, 0.0]], &[[0.0, 1.0, 0.0]], &mut out).unwrap();
/// assert_eq!(out[0], Ok(1.0));
/// ```
///
/// # See also
///
/// [`pair_semi_major_axis`] is the scalar function.
///
/// # Units
///
/// `mu_pair` in `L^3/t^2`; `dr` in `L`; `dv` in `L/t`; each result is in `L`.
///
/// # Domain
///
/// Each lane follows the scalar function: `mu_pair` finite and positive, `dr` finite and nonzero, `dv` finite.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Each lane has the bits of the scalar function.
pub fn pair_semi_major_axis_batch<T: Float>(
    mu_pair: &[T],
    dr: &[[T; 3]],
    dv: &[[T; 3]],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_len("mu_pair", out.len(), mu_pair.len())?;
    check_len("dr", out.len(), dr.len())?;
    check_len("dv", out.len(), dv.len())?;
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if crate::simd::available() {
        crate::simd::pair(mu_pair, dr, dv, out);
        return Ok(());
    }
    run(
        out,
        mu_pair
            .iter()
            .zip(dr)
            .zip(dv)
            .map(|((&m, &x), &v)| pair_semi_major_axis(m, x, v)),
    );
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
