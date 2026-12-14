//! Lane kernels of the batch functions. Each lane runs the scalar function, so the bits agree.

use crate::error::Error;
use crate::float::Float;

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use. Only the scalar kernel exists today.
#[must_use]
pub fn batch_kernel() -> &'static str {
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
