//! The Newtonian point-mass field of the system: the accelerations of all bodies by the direct
//! pair sum, and the total energy. With Plummer softening `eps` the pair potential is
//! `-mu_i mu_j / sqrt(r^2 + eps^2)` (in units of `G`, see design point N2 of `PLAN.md`).
//!
//! Every integrator of the crate calls [`accelerations`]; its operation order is part of the
//! method (the fixtures of the integrators were measured with it):
//!
//! ```text
//! acc[i] = [0, 0, 0] for every body; e2 = softening * softening
//! for i in 0 .. n, for j in i + 1 .. n:
//!     d = pos[j] - pos[i]                      (each part)
//!     d2 = (d0 * d0 + d1 * d1) + d2 * d2 + e2   (crate::vector::dot(d, d) + e2)
//!     d2 > 0, else Error::NoValue
//!     r = sqrt(d2); f = 1 / (d2 * r); fi = mu[j] * f; fj = mu[i] * f
//!     acc[i][c] = acc[i][c] + fi * d[c]; acc[j][c] = acc[j][c] - fj * d[c]   (c = 0, 1, 2)
//! every part of acc finite, else Error::NoValue
//! ```

use crate::error::{Error, check_len, check_mu, check_softening, check_vectors, no_value};
use crate::float::Float;
use crate::vector::{dot, sub};

/// The squared softened distance of one pair, or [`Error::NoValue`] when it is not above 0.
fn softened_d2<T: Float>(d: [T; 3], e2: T) -> Result<T, Error> {
    let d2 = dot(d, d) + e2;
    if d2 > T::ZERO {
        Ok(d2)
    } else {
        Err(no_value("two bodies at the same position and softening 0"))
    }
}

/// The accelerations of all bodies by the direct pair sum, written into `acc`.
///
/// `mu[i] = G m_i` is the gravitational parameter of body `i` (0 for a test particle),
/// `pos[i]` its position, `softening` the Plummer length `eps` (0: the exact Newtonian
/// field). Body `i` gets `sum_j mu_j (r_j - r_i) / (|r_j - r_i|^2 + eps^2)^(3/2)`. The
/// operation order is in the module doc. Cost: `n (n - 1) / 2` pairs; no allocation.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"mu"` (empty, or a value that is not finite or
/// is below 0); `"pos"` (a length other than `mu.len()`, or a part that is not finite);
/// `"acc"` (a length other than `mu.len()`); `"softening"` (not finite or below 0).
/// [`Error::NoValue`]: two bodies at the same position with softening 0 (also when the
/// squared distance underflows to 0), or an acceleration above the largest value of the type.
/// On an error after the input checks, `acc` holds an unspecified value.
///
/// # Example
///
/// ```
/// use ricemath_nbody::gravity::accelerations;
/// let mu = [1.0_f64, 0.0];
/// let pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]; 2];
/// accelerations(&mu, &pos, 0.0, &mut acc).unwrap();
/// // The test particle at distance 2 falls with 1 / 4 toward the first body.
/// assert_eq!(acc[1], [-0.25, 0.0, 0.0]);
/// assert_eq!(acc[0], [0.0, 0.0, 0.0]);
/// ```
pub fn accelerations<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    acc: &mut [[T; 3]],
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_len("acc", acc.len(), n)?;
    check_softening(softening)?;
    acc.fill([T::ZERO; 3]);
    let e2 = softening * softening;
    let mut rest: &mut [[T; 3]] = acc;
    for (i, (&mi, &pi)) in mu.iter().zip(pos).enumerate() {
        let Some((ai, tail)) = core::mem::take(&mut rest).split_first_mut() else {
            break;
        };
        for ((&mj, &pj), aj) in mu.iter().zip(pos).skip(i + 1).zip(tail.iter_mut()) {
            let d = sub(pj, pi);
            let d2 = softened_d2(d, e2)?;
            let r = d2.sqrt();
            let f = T::ONE / (d2 * r);
            let fi = mj * f;
            let fj = mi * f;
            for ((a, b), &dc) in ai.iter_mut().zip(aj.iter_mut()).zip(&d) {
                *a = *a + fi * dc;
                *b = *b - fj * dc;
            }
        }
        rest = tail;
    }
    if acc.iter().flatten().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(no_value(
            "an acceleration is above the largest value of the type",
        ))
    }
}

/// `G` times the total energy: `sum_i mu_i |v_i|^2 / 2 - sum_{i<j} mu_i mu_j / sqrt(r_ij^2 +
/// eps^2)`.
///
/// With `mu_i = G m_i` this is `G (K + W)` (kinetic plus potential energy), so its relative
/// change over a run is the relative energy error of the run. Operation order: `kin = kin +
/// mu[i] * dot(v, v)` in body order, then `kin = kin * 1/2`; `pot = pot + (mu[i] * mu[j]) /
/// sqrt(d2)` over the pairs in the order of [`accelerations`] (same `d2`); result `kin - pot`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"mu"`, `"pos"`, `"vel"` (as for `pos`),
/// `"softening"`. [`Error::NoValue`]: two bodies at the same position with softening 0, or a
/// result above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_nbody::gravity::energy;
/// // A test particle on a circular orbit of radius 1: G E = 0 (the particle has mu = 0).
/// let e = energy(&[1.0_f64, 0.0], &[[0.0; 3], [1.0, 0.0, 0.0]], &[[0.0; 3], [0.0, 1.0, 0.0]], 0.0);
/// assert_eq!(e, Ok(0.0));
/// // Two bodies with mu = 1 at distance 2, at rest: -1 / 2.
/// let e = energy(&[1.0_f64, 1.0], &[[0.0; 3], [2.0, 0.0, 0.0]], &[[0.0; 3]; 2], 0.0);
/// assert_eq!(e, Ok(-0.5));
/// ```
pub fn energy<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    softening: T,
) -> Result<T, Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_softening(softening)?;
    let mut kin = T::ZERO;
    for (&m, &v) in mu.iter().zip(vel) {
        kin = kin + m * dot(v, v);
    }
    kin = kin * T::HALF;
    let e2 = softening * softening;
    let mut pot = T::ZERO;
    for (i, (&mi, &pi)) in mu.iter().zip(pos).enumerate() {
        for (&mj, &pj) in mu.iter().zip(pos).skip(i + 1) {
            let d2 = softened_d2(sub(pj, pi), e2)?;
            pot = pot + (mi * mj) / d2.sqrt();
        }
    }
    let e = kin - pot;
    if e.is_finite() {
        Ok(e)
    } else {
        Err(no_value(
            "the energy is above the largest value of the type",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{accelerations, energy};
    use crate::Error;

    #[test]
    fn third_law_and_errors() {
        let mu = [2.0_f64, 3.0];
        let pos = [[0.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        let mut acc = [[0.0; 3]; 2];
        assert_eq!(accelerations(&mu, &pos, 0.0, &mut acc), Ok(()));
        assert_eq!(acc, [[0.0, 0.75, 0.0], [0.0, -0.5, 0.0]]);
        assert!(matches!(
            accelerations(&mu, &[[0.0; 3]; 2], 0.0, &mut acc),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            accelerations(&mu, &pos, 0.0, &mut [[0.0; 3]; 1]),
            Err(Error::InvalidInput { name: "acc", .. })
        ));
        assert!(matches!(
            energy(&mu, &pos, &[[0.0; 3]], 0.0),
            Err(Error::InvalidInput { name: "vel", .. })
        ));
        assert!(matches!(
            energy(&mu, &pos, &[[0.0; 3]; 2], -1.0),
            Err(Error::InvalidInput {
                name: "softening",
                ..
            })
        ));
    }
}
