//! The direct pair sum in tiles (blocks of bodies), on the CPU.
//!
//! The field is that of [`crate::accelerations`], but every body sums over all sources itself
//! (no third-law sharing), so the rounding, and therefore the bits, differ. The order is:
//!
//! ```text
//! acc[i] = [0, 0, 0] for every body; e2 = softening * softening
//! for each block I of `tile` targets, for each block J of `tile` sources,
//! for i in I, for j in J, j != i:
//!     d = pos[j] - pos[i]; d2 = dot(d, d) + e2; d2 > 0, else Error::NoValue
//!     f = mu[j] / (d2 * sqrt(d2)); acc[i][c] = acc[i][c] + f * d[c]   (c = 0, 1, 2)
//! every part of acc finite, else Error::NoValue
//! ```
//!
//! Each body meets its sources in ascending order, so the tile size changes only the order of
//! memory access, not the result.

use crate::error::{
    Error, check_len, check_mu, check_softening, check_vectors, invalid, no_value,
};
use crate::float::Float;
use crate::vector::{dot, sub};

/// The accelerations of all bodies by the direct pair sum in tiles, written into `acc`.
///
/// Citation: L. Nyland, M. Harris and J. Prins, "Fast N-Body Simulation with CUDA", GPU Gems 3
/// (2007), the tile scheme (not read; locator missing). No code of the book is used.
///
/// # Usage
///
/// Use to evaluate the field with blocks of `tile` bodies; use [`crate::accelerations`] for the
/// pair sum that shares each pair between its two bodies. `acc` is overwritten. Coincident
/// bodies need a positive softening, even when they are test particles. A speed gain over
/// [`crate::accelerations`] has not been measured; do not assume one.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"mu"` (empty, or a value that is not finite or
/// is below 0); `"pos"` (a length other than `mu.len()`, or a part that is not finite);
/// `"softening"` (not finite or below 0); `"tile"` (0); `"acc"` (a length other than
/// `mu.len()`). [`Error::NoValue`]: two bodies at the same position with softening 0 (also
/// when the squared distance underflows to 0), or an acceleration that is not finite. On an
/// error after the input checks, `acc` holds an unspecified value.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::accelerations_tiled_nhp07;
/// let mu = [1.0_f64, 0.0];
/// let pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]; 2];
/// accelerations_tiled_nhp07(&mu, &pos, 0.0, 8, &mut acc).unwrap();
/// assert_eq!(acc[1], [-0.25, 0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`crate::accelerations`]: the same field by the shared pair sum.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `acc` is written in `L/t^2`; `tile`
/// is a number of bodies.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body.
/// `softening` is finite and nonnegative; `tile` is at least 1 (a value above the number of
/// bodies gives one tile).
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` and
/// with the number of bodies.
pub fn accelerations_tiled_nhp07<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    tile: usize,
    acc: &mut [[T; 3]],
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_softening(softening)?;
    if tile == 0 {
        return Err(invalid("tile", "must be at least 1"));
    }
    check_len("acc", acc.len(), n)?;
    acc.fill([T::ZERO; 3]);
    let e2 = softening * softening;
    for (block, (targets, sums)) in pos.chunks(tile).zip(acc.chunks_mut(tile)).enumerate() {
        for (source_block, (masses, sources)) in mu.chunks(tile).zip(pos.chunks(tile)).enumerate() {
            for (i, (&pi, ai)) in targets.iter().zip(sums.iter_mut()).enumerate() {
                for (j, (&mj, &pj)) in masses.iter().zip(sources).enumerate() {
                    if block == source_block && i == j {
                        continue;
                    }
                    let d = sub(pj, pi);
                    let d2 = dot(d, d) + e2;
                    if d2 <= T::ZERO {
                        return Err(no_value("two bodies at the same position and softening 0"));
                    }
                    let f = mj / (d2 * d2.sqrt());
                    for (a, &dc) in ai.iter_mut().zip(&d) {
                        *a = *a + f * dc;
                    }
                }
            }
        }
    }
    if acc.iter().flatten().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(no_value("an acceleration is not finite"))
    }
}
