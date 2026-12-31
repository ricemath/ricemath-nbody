//! Tiled all-pairs gravity on the CPU: the softened pair sum processed in blocks of bodies.

use crate::error::{Error, check_len, check_mu, check_softening, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::vector::{dot, sub};

/// The accelerations of all bodies by the softened pair sum in blocks of `tile` sources.
/// # Usage
/// In place of [`crate::accelerations`] when a blocked sum order is wanted. For each target body
/// `i` the sources `j != i` are taken tile by tile (`0..tile`, `tile..2*tile`, ...) and the tile
/// partial sums are added in tile order. The bits differ from [`crate::accelerations`], which sums
/// each pair once; the results agree to a few units of the float rounding error. Its gain on a
/// CPU is not measured.
/// # Errors
/// [`Error::InvalidInput`], in this order: `"mu"`, `"pos"`, `"acc"`, `"softening"`, `"tile"`
/// (0). [`Error::NoValue`]: two bodies at one position with `softening = 0`, or a result that is
/// not finite. `acc` is unspecified after an error.
/// # Examples
/// ```
/// use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
/// let (mu, pos) = ([1.0_f64, 1.0], [[0.0; 3], [2.0, 0.0, 0.0]]);
/// let mut acc = [[0.0; 3]; 2];
/// accelerations_tiled_nhp07(&mu, &pos, 0.0, 1, &mut acc).unwrap();
/// assert_eq!(acc, [[0.25, 0.0, 0.0], [-0.25, 0.0, 0.0]]);
/// ```
/// # See also
/// [`crate::accelerations`]: the direct pair sum.
/// # Units
/// `mu = G m` in `L^3/t^2`; `pos`, `softening` in `L`; `acc` in `L/t^2`.
/// # Domain
/// `mu` nonempty, finite, `>= 0`; `pos` finite; `softening` finite, `>= 0`; `tile >= 1`.
/// # Float types
/// `f32` and `f64`; rounding errors scale with `T::EPSILON`.
/// Citation: Nyland, Harris and Prins 2007, "Fast N-Body Simulation with CUDA", GPU Gems 3;
/// read: none; locator missing. Only the tile scheme is used.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/gravity_tiled.md#accelerations_tiled_nhp07`
/// - Nyland, L. and others (2007), Fast N-Body Simulation with CUDA: locator missing; read: none; role: algorithm.
/// - Open gap: the paper was not read (read none, locator missing)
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
    check_len("acc", acc.len(), n)?;
    check_softening(softening)?;
    if tile == 0 {
        return Err(invalid("tile", "must be at least 1"));
    }
    let e2 = softening * softening;
    for (i, (&pi, ai)) in pos.iter().zip(acc.iter_mut()).enumerate() {
        let mut total = [T::ZERO; 3];
        for (t, (mt, pt)) in mu.chunks(tile).zip(pos.chunks(tile)).enumerate() {
            let mut part = [T::ZERO; 3];
            for (k, (&mj, &pj)) in mt.iter().zip(pt).enumerate() {
                if t * tile + k == i {
                    continue;
                }
                let d = sub(pj, pi);
                let d2 = dot(d, d) + e2;
                if d2 <= T::ZERO {
                    return Err(no_value("two bodies at the same position and softening 0"));
                }
                let f = mj / (d2 * d2.sqrt());
                for (p, &dc) in part.iter_mut().zip(&d) {
                    *p = *p + f * dc;
                }
            }
            for (s, &p) in total.iter_mut().zip(&part) {
                *s = *s + p;
            }
        }
        if total.iter().any(|v| !v.is_finite()) {
            return Err(no_value("acceleration is not finite"));
        }
        *ai = total;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/gravity_tiled.rs"]
mod forms;
pub use forms::*;
