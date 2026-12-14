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

/// Runs `f` on each lane of one chunk of at most [`CHUNK`] lanes, in lane order.
pub(crate) fn run_chunk<T: Float, F: Fn(usize) -> Result<T, Error>>(
    out: &mut [Result<T, Error>],
    base: usize,
    f: &F,
) {
    for (k, slot) in out.iter_mut().enumerate() {
        *slot = f(base + k);
    }
}
