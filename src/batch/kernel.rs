//! Lane kernels of the batch functions. Each lane runs the scalar function, so the bits agree.

use crate::error::Error;
use crate::float::Float;

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use. The feature `simd` enables runtime selection.
/// Set `RICEMATH_NBODY_FORCE_SCALAR` at build time to force scalar tests without allocation.
///
/// # Usage
///
/// Call it to see which kernel the batch functions use.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_nbody::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// [`crate::batch::changeover_weight_batch`] is a batch function.
///
/// # References
///
/// Kind: definition. Method: docs/methods/kernel.md#batch_kernel
/// - No outside source is named; the section of the method file holds the derivation.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// Fills one chunk of at most [`CHUNK`] lanes from `lanes`, in lane order.
pub(crate) fn run_chunk<T: Float, I: Iterator<Item = Result<T, Error>>>(
    out: &mut [Result<T, Error>],
    lanes: &mut I,
) {
    for (slot, lane) in out.iter_mut().zip(lanes) {
        *slot = lane;
    }
}
