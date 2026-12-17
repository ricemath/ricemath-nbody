//! Tiled all-pairs gravity on the CPU: the softened pair sum processed in blocks of bodies.

use crate::error::{Error, check_len, check_mu, check_softening, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::vector::{dot, sub};

/// The softened pair sum in blocks of `tile` source bodies; each body is summed over all sources.
///
/// Method: L. Nyland, M. Harris and J. Prins, "Fast N-Body Simulation with CUDA", GPU Gems 3
/// (2007); read: none; locator missing. Only the tile scheme is used. For each target body `i`
/// the sources `j != i` are taken tile by tile (indices `0..tile`, `tile..2*tile`, ...), and the
/// tile partial sums are added in tile order. The bits differ from
/// [`accelerations`](crate::gravity::accelerations), which sums each pair once; the results agree
/// to a few units of the float rounding error.
///
/// Units: any consistent set with `G = 1`; `mu` is `G m`, `pos` and `softening` are lengths,
/// `acc` is length per time squared. Valid range: `mu` finite and not negative, `pos` finite,
/// `softening >= 0` and finite, `tile >= 1`. `acc` is written in full on success.
///
/// # Errors
/// `InvalidInput` for a bad `mu`, `pos`, `acc`, `softening` or `tile == 0` (checked in this
/// order); `NoValue` for two bodies at one position with `softening = 0`, or a nonfinite sum.
///
/// # Example
/// ```
/// use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
/// let (mu, pos) = ([1.0_f64, 1.0], [[0.0; 3], [2.0, 0.0, 0.0]]);
/// let mut acc = [[0.0; 3]; 2];
/// accelerations_tiled_nhp07(&mu, &pos, 0.0, 1, &mut acc).unwrap();
/// assert_eq!(acc, [[0.25, 0.0, 0.0], [-0.25, 0.0, 0.0]]);
/// ```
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
