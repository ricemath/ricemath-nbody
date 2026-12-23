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

/// The number of pairs whose terms are computed before their sums are added (the sums keep the pair order).
const BLOCK: usize = 4;

/// The squared softened distance of one pair, or [`Error::NoValue`] when it is not above 0.
fn softened_d2<T: Float>(d: [T; 3], e2: T) -> Result<T, Error> {
    let d2 = dot(d, d) + e2;
    if d2 > T::ZERO {
        Ok(d2)
    } else {
        Err(no_value("two bodies at the same position and softening 0"))
    }
}

/// Tells you how hard gravity pulls on each body, when you know where all the bodies are and
/// how heavy they are. You need it to see the force before you move anything.
///
/// The accelerations of all bodies by the direct pair sum, written into `acc`.
///
/// # Usage
///
/// Use to evaluate the field without advancing time; use [`crate::leapfrog_kdk`]
/// to evolve a system. `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2`;
/// 0 denotes a test particle. `pos` contains one finite position in `L` per body.
/// `acc` has the same length and is overwritten with accelerations in `L/t^2`;
/// its initial contents are ignored. Plummer `softening` is finite and nonnegative
/// in `L`; 0 selects the exact field. Do not pass masses without multiplying by `G`,
/// or coincident unsoftened positions, even for test particles.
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
/// # Examples
///
/// ```
/// use ricemath_nbody::accelerations;
/// let mu = [1.0_f64, 0.0];
/// let pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
/// let mut acc = [[0.0; 3]; 2];
/// accelerations(&mu, &pos, 0.0, &mut acc).unwrap();
/// // The test particle at distance 2 falls with 1 / 4 toward the first body.
/// assert_eq!(acc[1], [-0.25, 0.0, 0.0]);
/// assert_eq!(acc[0], [0.0, 0.0, 0.0]);
/// ```
///
/// # How it fits
///
/// Every integrator of this library calls it for you. Call it alone when you only want to look
/// at the forces. Use [`crate::energy`] to check the same system. Background: [Newton's law of
/// universal
/// gravitation](https://en.wikipedia.org/wiki/Newton%27s_law_of_universal_gravitation).
///
/// # See also
///
/// [`crate::energy`]: total energy with the same softened potential.
/// [`crate::leapfrog_kdk`]: advances positions and velocities using the field.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `acc` is written in `L/t^2`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body. `acc` has
/// the body length; `softening` is finite and nonnegative; coincident positions need positive
/// softening.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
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
        let (mj_all, pj_all) = (&mu[i + 1..], &pos[i + 1..]);
        for ((chunk, mjs), pjs) in tail
            .chunks_mut(BLOCK)
            .zip(mj_all.chunks(BLOCK))
            .zip(pj_all.chunks(BLOCK))
        {
            // First the terms of up to BLOCK pairs, with no early exit, so the compiler can overlap
            // them; then the check; then the sums, in pair order.
            let mut d = [[T::ONE; 3]; BLOCK];
            let mut d2 = [T::ONE; BLOCK];
            for ((dk, d2k), &pj) in d.iter_mut().zip(d2.iter_mut()).zip(pjs) {
                *dk = sub(pj, pi);
                *d2k = dot(*dk, *dk) + e2;
            }
            if d2.iter().zip(pjs).any(|(&x, _)| !(x > T::ZERO)) {
                return Err(no_value("two bodies at the same position and softening 0"));
            }
            let mut f = [T::ZERO; BLOCK];
            for (fk, &x) in f.iter_mut().zip(d2.iter()) {
                *fk = T::ONE / (x * x.sqrt());
            }
            for (((aj, dk), &fk), &mj) in chunk.iter_mut().zip(d.iter()).zip(f.iter()).zip(mjs) {
                let (fi, fj) = (mj * fk, mi * fk);
                for ((a, b), &dc) in ai.iter_mut().zip(aj.iter_mut()).zip(dk) {
                    *a = *a + fi * dc;
                    *b = *b - fj * dc;
                }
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

/// Tells you the total energy of the system: the motion energy plus the pull energy. You need
/// it to check that a run keeps its energy.
///
/// `G` times the total energy: `sum_i mu_i |v_i|^2 / 2 - sum_{i<j} mu_i mu_j / sqrt(r_ij^2 +
/// eps^2)`.
///
/// # Usage
///
/// Use to monitor total energy during integration; use [`crate::accelerations`]
/// for the field. `mu = G m` is nonempty, finite and nonnegative in `L^3/t^2`;
/// `pos` and `vel` each contain one finite vector per body in `L` and `L/t`.
/// Plummer `softening` is finite and nonnegative in `L`, and must match the run.
/// The result is `G` times energy in `L^5/t^4`, not energy in mass units.
/// Zero-mass test particles contribute zero; coincident unsoftened positions still
/// fail. Do not mix unit systems or compare energies with different softening.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty, nonfinite or negative `mu`, `pos` or `vel`
/// with a wrong length or nonfinite component, or negative or nonfinite `softening`,
/// checked in argument order. [`Error::NoValue`] for coincident unsoftened bodies
/// (including squared-distance underflow to zero), or a nonfinite energy.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::energy;
/// // Two bodies with mu = 1 at distance 2, at rest: G E = -1 / 2.
/// let e = energy(&[1.0_f64, 1.0], &[[0.0; 3], [2.0, 0.0, 0.0]],
///                &[[0.0; 3]; 2], 0.0).unwrap();
/// assert_eq!(e, -0.5); // Exact potential for this pair.
/// ```
///
/// # How it fits
///
/// Call it before and after a run and compare the two numbers. [`crate::virial_ratio`] is a
/// quick balance check, and [`crate::accelerations`] gives the forces of the same system.
/// Background: [Conservation of energy](https://en.wikipedia.org/wiki/Conservation_of_energy).
///
/// # See also
///
/// [`crate::accelerations`]: field of the same softened potential.
/// [`crate::virial_ratio`]: dimensionless kinetic-to-potential diagnostic.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `vel` in `L/t`; the result (`G` times
/// energy) in `L^5/t^4`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; every vector has one finite entry per body.
/// `softening` is finite and nonnegative; coincident positions need positive softening.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so squares and
/// products of large inputs reach infinity sooner in `f32`; the `# Errors` section names the
/// nonfinite results that are reported as `Error::NoValue`.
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

    /// Given zero separation, when checking the pair helper, then the singularity is rejected.
    #[test]
    fn zero_softened_distance_is_rejected() {
        assert!(matches!(
            super::softened_d2([0.0_f64; 3], 0.0),
            Err(Error::NoValue { .. })
        ));
    }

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
