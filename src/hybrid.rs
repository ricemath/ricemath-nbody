//! Hybrid encounter-switching integrators for systems with one dominant central body.
//!
//! Body 0 is the central body. Both functions use democratic heliocentric variables:
//! `Q_i = r_i - r_0` and the barycentric velocities `V_i` for `i >= 1`, plus the center of
//! mass. The Hamiltonian is the sum of the Kepler terms, the pair terms of the bodies
//! `i, j >= 1`, and the term of the central body's momentum, which moves every `Q_i` by
//! `sum_j mu_j V_j / mu_0`. A pair term is split with a smooth weight of the distance,
//! [`crate::encounter::changeover_weight`] `K(r, r_crit)`. A part with potential
//! `-W(r) mu_i mu_j / r` gives the acceleration `mu_j d (W - r W') / r^3`, `d = Q_j - Q_i`.
//! The critical radius of a pair is the larger of the two `r_crit` values.
//!
//! * [`hybrid_c99`]: one changeover per pair; bodies in an encounter are integrated with
//!   fixed sub-steps, all others drift on Kepler orbits.
//! * [`hybrid_dll98`]: nested shells with radii `r_crit ratio^k`, each with its own time step.
//!
//! Citations (no source text was read, `read: none`, locators missing): J. E. Chambers
//! (1999), a hybrid symplectic integrator; M. J. Duncan, H. F. Levison and M. H. Lee (1998),
//! a multiple time step symplectic algorithm. The code is written from the splitting of the
//! Hamiltonian above; it is not a port and does not claim the constants of either paper.
//!
//! Limits: an encounter is found with straight relative paths over a step, so `r_crit` must
//! be large against the path curvature in one step. Close approaches to body 0 are not
//! handled. There is no softening and there are no collisions.

use crate::encounter::{changeover_weight, changeover_weight_derivative, linear_closest_approach};
use crate::error::{Error, check_finite, check_len, check_mu, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::jacobi::kepler_drift;
use crate::vector::{add, dot, scale, sub};

/// Largest number of shell levels of [`hybrid_dll98`].
pub const MAX_LEVELS: u8 = 8;

/// Work memory of the hybrid integrators, each slice with one entry per body.
///
/// The contents before a call are ignored; after a call they are unspecified.
#[derive(Debug)]
pub struct HybridWork<'a, T> {
    /// Heliocentric positions (entry 0: center of mass), in `L`.
    pub q: &'a mut [[T; 3]],
    /// Barycentric velocities (entry 0: center-of-mass velocity), in `L/t`.
    pub v: &'a mut [[T; 3]],
    /// Encounter flags of [`hybrid_c99`].
    pub close: &'a mut [bool],
}

/// Shell parameters of [`hybrid_dll98`].
#[derive(Clone, Copy, Debug)]
pub struct Shells<T> {
    /// Number of sub-levels, `0 ..= MAX_LEVELS`. 0 gives no switching.
    pub levels: u8,
    /// Sub-steps of one level inside a step of the level above, at least 1.
    pub substeps: u8,
    /// Ratio of the radius of a shell to the one outside it, in `(0, 1)`.
    pub ratio: T,
}

/// The non-central bodies in heliocentric variables.
struct Planets<'a, T> {
    mu0: T,
    mu: &'a [T],
    r_crit: &'a [T],
    q: &'a mut [[T; 3]],
    v: &'a mut [[T; 3]],
    close: &'a mut [bool],
}

/// `K - r K'` of the changeover with radius `rc`: the force factor of the far part.
fn far_factor<T: Float>(r: T, rc: T) -> Result<T, Error> {
    Ok(changeover_weight(r, rc)? - r * changeover_weight_derivative(r, rc)?)
}

impl<T: Float> Planets<'_, T> {
    /// Kicks each pair by `h` times `factor(r, rc)`; `only` limits it to flagged bodies.
    fn kick_pairs(
        &mut self,
        h: T,
        only: bool,
        factor: impl Fn(T, T) -> Result<T, Error>,
    ) -> Result<(), Error> {
        let bodies = self.mu.iter().zip(self.q.iter()).zip(self.r_crit);
        for (i, ((&mi, &qi), &ci)) in bodies.clone().enumerate() {
            let Some((head, tail)) = self.v.split_at_mut_checked(i + 1) else {
                break;
            };
            let (Some(vi), Some(&fi)) = (head.last_mut(), self.close.get(i)) else {
                break;
            };
            let others = bodies.clone().zip(self.close.iter()).skip(i + 1);
            for ((((&mj, &qj), &cj), &fj), vj) in others.zip(tail) {
                if only && !(fi && fj) {
                    continue;
                }
                let d = sub(qj, qi);
                let r = dot(d, d).sqrt();
                let rc = if ci > cj { ci } else { cj };
                let w = factor(r, rc)?;
                if w == T::ZERO {
                    continue;
                }
                let a = scale(h * w / (r * r * r), d);
                *vi = add(*vi, scale(mj, a));
                *vj = sub(*vj, scale(mi, a));
            }
        }
        Ok(())
    }

    /// Moves every heliocentric position with the momentum of the central body.
    fn sun_drift(&mut self, h: T) {
        let mut p = [T::ZERO; 3];
        for (&m, &v) in self.mu.iter().zip(self.v.iter()) {
            p = add(p, scale(m, v));
        }
        let shift = scale(h / self.mu0, p);
        for q in self.q.iter_mut() {
            *q = add(*q, shift);
        }
    }

    /// Flags the bodies of the pairs that come within `shrink r_crit` during the step `h`.
    fn flag(&mut self, h: T, shrink: T) -> Result<bool, Error> {
        self.close.fill(false);
        let sign = if h < T::ZERO { -T::ONE } else { T::ONE };
        let bodies = self.q.iter().zip(self.v.iter()).zip(self.r_crit);
        let mut any = false;
        for (i, ((&qi, &vi), &ci)) in bodies.clone().enumerate() {
            for (j, ((&qj, &vj), &cj)) in bodies.clone().enumerate().skip(i + 1) {
                let [_, d] =
                    linear_closest_approach(qi, scale(sign, vi), qj, scale(sign, vj), h.abs())?;
                if d < shrink * if ci > cj { ci } else { cj } {
                    any = true;
                    for k in [i, j] {
                        if let Some(f) = self.close.get_mut(k) {
                            *f = true;
                        }
                    }
                }
            }
        }
        Ok(any)
    }

    /// Kepler drift of every body whose flag is not set.
    fn kepler_unflagged(&mut self, h: T) -> Result<(), Error> {
        let flags = self.close.iter();
        for ((q, v), &close) in self.q.iter_mut().zip(self.v.iter_mut()).zip(flags) {
            if !close {
                [*q, *v] = kepler_drift(self.mu0, *q, *v, h)?;
            }
        }
        Ok(())
    }

    /// Straight drift of the flagged bodies.
    fn drift_flagged(&mut self, h: T) {
        let flags = self.close.iter();
        for ((q, &v), &close) in self.q.iter_mut().zip(self.v.iter()).zip(flags) {
            if close {
                *q = add(*q, scale(h, v));
            }
        }
    }

    /// Central and close pair kick of the flagged bodies.
    fn kick_flagged(&mut self, h: T) -> Result<(), Error> {
        let flags = self.close.iter();
        for ((&q, v), &close) in self.q.iter().zip(self.v.iter_mut()).zip(flags) {
            if close {
                let r = dot(q, q).sqrt();
                *v = sub(*v, scale(h * self.mu0 / (r * r * r), q));
            }
        }
        self.kick_pairs(h, true, |r, rc| Ok(T::ONE - far_factor(r, rc)?))
    }

    /// Integrates the flagged bodies with `n` triple-jump steps of order 4.
    fn encounter_drift(&mut self, h: T, n: u32) -> Result<(), Error> {
        let outer = T::ONE / (T::TWO - T::TWO.cbrt());
        let inner = T::ONE - T::TWO * outer;
        let count = u16::try_from(n).map_err(|_| invalid("substeps", "must be at most 65535"))?;
        let tau = h / T::from(count);
        for _ in 0..n {
            for w in [outer, inner, outer] {
                self.drift_flagged(T::HALF * w * tau);
                self.kick_flagged(w * tau)?;
                self.drift_flagged(T::HALF * w * tau);
            }
        }
        Ok(())
    }

    /// One step of the changeover split of [`hybrid_c99`].
    fn step_c99(&mut self, h: T, substeps: u32) -> Result<(), Error> {
        let half = T::HALF * h;
        self.kick_pairs(half, false, far_factor)?;
        self.sun_drift(half);
        let any = self.flag(h, T::ONE)?;
        self.kepler_unflagged(h)?;
        if any {
            self.encounter_drift(h, substeps)?;
        }
        self.sun_drift(half);
        self.kick_pairs(half, false, far_factor)
    }

    /// The kick of shell level `k`: weight `K_k - K_(k-1)`.
    fn kick_shell(&mut self, h: T, k: u8, shells: Shells<T>) -> Result<(), Error> {
        let mut outer = T::ONE;
        for _ in 1..k {
            outer = outer * shells.ratio;
        }
        let own = if k == 0 { T::ONE } else { outer * shells.ratio };
        self.kick_pairs(h, false, |r, rc| {
            let upper = if k == shells.levels {
                T::ONE
            } else {
                far_factor(r, rc * own)?
            };
            let lower = if k == 0 {
                T::ZERO
            } else {
                far_factor(r, rc * outer)?
            };
            Ok(upper - lower)
        })
    }

    /// One step of level `k` of [`hybrid_dll98`].
    fn step_dll98(&mut self, h: T, k: u8, shells: Shells<T>) -> Result<(), Error> {
        let half = T::HALF * h;
        self.kick_shell(half, k, shells)?;
        if k == 0 {
            self.sun_drift(half);
        }
        let mut radius = T::ONE;
        for _ in 0..k {
            radius = radius * shells.ratio;
        }
        if k < shells.levels && self.flag(h, radius)? {
            let sub_h = h / T::from(u16::from(shells.substeps));
            for _ in 0..shells.substeps {
                self.step_dll98(sub_h, k + 1, shells)?;
            }
        } else {
            self.close.fill(false);
            self.kepler_unflagged(h)?;
        }
        if k == 0 {
            self.sun_drift(half);
        }
        self.kick_shell(half, k, shells)
    }
}

/// Checks the arguments that both integrators share.
fn check_inputs<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
    r_crit: &[T],
    work: &HybridWork<'_, T>,
    dt: T,
) -> Result<(), Error> {
    check_mu(mu)?;
    if !mu.first().is_some_and(|&m| m > T::ZERO) {
        return Err(invalid("mu", "the first value must be above 0"));
    }
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_vectors("vel", vel, n)?;
    check_len("r_crit", r_crit.len(), n)?;
    if !r_crit.iter().all(|&r| r.is_finite() && r > T::ZERO) {
        return Err(invalid("r_crit", "must be finite and above 0"));
    }
    check_len("q", work.q.len(), n)?;
    check_len("v", work.v.len(), n)?;
    check_len("close", work.close.len(), n)?;
    check_finite("dt", dt)
}

/// Runs `steps` steps of `step` in heliocentric variables and writes the result back.
fn run<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    r_crit: &[T],
    work: HybridWork<'_, T>,
    (dt, steps): (T, u32),
    step: impl Fn(&mut Planets<'_, T>) -> Result<(), Error>,
) -> Result<(), Error> {
    if steps == 0 || dt == T::ZERO {
        return Ok(());
    }
    let overflow = || no_value("the hybrid step has no finite value");
    let (mut total, mut com, mut com_v) = (T::ZERO, [T::ZERO; 3], [T::ZERO; 3]);
    for ((&m, &r), &u) in mu.iter().zip(pos.iter()).zip(vel.iter()) {
        total = total + m;
        com = add(com, scale(m, r));
        com_v = add(com_v, scale(m, u));
    }
    com = scale(T::ONE / total, com);
    com_v = scale(T::ONE / total, com_v);
    let (Some((&mu0, mu_rest)), Some((_, rc_rest))) = (mu.split_first(), r_crit.split_first())
    else {
        return Err(overflow());
    };
    let HybridWork {
        q: work_q,
        v: work_v,
        close: flags,
    } = work;
    let (Some((&r0, pos_rest)), Some((q0, q))) = (pos.split_first(), work_q.split_first_mut())
    else {
        return Err(overflow());
    };
    let (Some((v0, v)), Some((_, close))) = (work_v.split_first_mut(), flags.split_first_mut())
    else {
        return Err(overflow());
    };
    for (((q, v), &r), &u) in q
        .iter_mut()
        .zip(v.iter_mut())
        .zip(pos_rest)
        .zip(vel.iter().skip(1))
    {
        *q = sub(r, r0);
        *v = sub(u, com_v);
    }
    (*q0, *v0) = (com, com_v);
    let mut planets = Planets {
        mu0,
        mu: mu_rest,
        r_crit: rc_rest,
        q,
        v,
        close,
    };
    for _ in 0..steps {
        step(&mut planets)?;
        *q0 = add(*q0, scale(dt, *v0));
    }
    let (mut mq, mut mv) = ([T::ZERO; 3], [T::ZERO; 3]);
    for ((&m, &q), &v) in mu_rest.iter().zip(planets.q.iter()).zip(planets.v.iter()) {
        mq = add(mq, scale(m, q));
        mv = add(mv, scale(m, v));
    }
    let origin = sub(*q0, scale(T::ONE / total, mq));
    if let Some((r, rest)) = pos.split_first_mut() {
        *r = origin;
        for (r, &q) in rest.iter_mut().zip(planets.q.iter()) {
            *r = add(origin, q);
        }
    }
    if let Some((u, rest)) = vel.split_first_mut() {
        *u = sub(*v0, scale(T::ONE / mu0, mv));
        for (u, &v) in rest.iter_mut().zip(planets.v.iter()) {
            *u = add(*v0, v);
        }
    }
    if pos
        .iter()
        .chain(vel.iter())
        .flatten()
        .all(|x| x.is_finite())
    {
        Ok(())
    } else {
        Err(overflow())
    }
}

/// Advances a system with a changeover-function hybrid integrator (Chambers 1999 kind).
///
/// # Usage
///
/// Use for planets or particles around a dominant body 0 that have close encounters with
/// each other. Each step is: far pair kick, central momentum drift, then Kepler drift or
/// encounter integration, central momentum drift, far pair kick. Bodies of a pair that comes
/// within the pair's critical radius during the step are integrated together with `substeps`
/// fixed triple-jump steps of order 4; all other bodies move on exact Kepler orbits.
/// `r_crit` holds one radius per body (entry 0 is not used); a few Hill radii is usual.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: `mu` (nonempty, finite, nonnegative, first
/// above 0), `pos`, `vel`, `r_crit` (length, finite, above 0), work lengths `q`, `v`,
/// `close`, finite `dt`, `substeps` in `1 ..= 65535`. [`Error::NoValue`] for a singularity,
/// a Kepler drift that does not converge, or a result that is not finite; `pos` and `vel`
/// then hold their input values or an unspecified state.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::hybrid::{HybridWork, hybrid_c99};
/// let (mut pos, mut vel) = ([[0.0_f64; 3], [1.0, 0.0, 0.0]], [[0.0; 3], [0.0, 1.0, 0.0]]);
/// let (mut q, mut v, mut close) = (pos, vel, [false; 2]);
/// let work = HybridWork { q: &mut q, v: &mut v, close: &mut close };
/// hybrid_c99(&[1.0, 0.0], &mut pos, &mut vel, &[0.1; 2], work, 0.1, 10, 8)?;
/// assert!((pos[1][0] - 1.0_f64.cos()).abs() < 1e-12);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # See also
///
/// [`hybrid_dll98`] uses nested time steps; [`crate::jacobi::wisdom_holman`] does not switch.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos`, `r_crit` in `L`; `vel` in `L/t`; `dt` in `t`.
///
/// # Domain
///
/// Every slice has one entry per body; `mu[0] > 0`; `dt` is finite and signed.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`; rounding errors scale with `T::EPSILON`.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/hybrid.md#hybrid_c99`
/// - Chambers, J. E. (1999), A hybrid symplectic integrator that permits close encounters between massive bodies: locator missing; read: none; role: algorithm.
/// - Open gap: the paper was not read (read none, locator missing)
pub fn hybrid_c99<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    r_crit: &[T],
    work: HybridWork<'_, T>,
    dt: T,
    steps: u32,
    substeps: u32,
) -> Result<(), Error> {
    check_inputs(mu, pos, vel, r_crit, &work, dt)?;
    if substeps == 0 || u16::try_from(substeps).is_err() {
        return Err(invalid("substeps", "must be in 1 ..= 65535"));
    }
    run(mu, pos, vel, r_crit, work, (dt, steps), |p| {
        p.step_c99(dt, substeps)
    })
}

/// Advances a system with nested multiple time steps (Duncan, Levison and Lee 1998 kind).
///
/// # Usage
///
/// Use when encounters need different depths of refinement. Level `k` kicks with the pair
/// force part between the shells `r_crit ratio^k` and `r_crit ratio^(k-1)`. A step of level
/// `k` is divided into `shells.substeps` steps of level `k + 1` only when some pair comes
/// within `r_crit ratio^k`; otherwise all bodies take one Kepler drift. The subdivision is
/// the same for all bodies.
///
/// # Errors
///
/// [`Error::InvalidInput`] as for [`hybrid_c99`] up to `dt`, then `levels` (at most
/// [`MAX_LEVELS`]), `substeps` (at least 1) and `ratio` (in `(0, 1)`). [`Error::NoValue`]
/// for a singularity, a Kepler drift that does not converge, or a result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_dll98};
/// let (mut pos, mut vel) = ([[0.0_f64; 3], [1.0, 0.0, 0.0]], [[0.0; 3], [0.0, 1.0, 0.0]]);
/// let (mut q, mut v, mut close) = (pos, vel, [false; 2]);
/// let work = HybridWork { q: &mut q, v: &mut v, close: &mut close };
/// let shells = Shells { levels: 3, substeps: 3, ratio: 0.5 };
/// hybrid_dll98(&[1.0, 0.0], &mut pos, &mut vel, &[0.1; 2], work, 0.1, 10, shells)?;
/// assert!((pos[1][0] - 1.0_f64.cos()).abs() < 1e-12);
/// # Ok::<(), ricemath_nbody::Error>(())
/// ```
///
/// # See also
///
/// [`hybrid_c99`] integrates only the bodies in an encounter with small steps.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos`, `r_crit` in `L`; `vel` in `L/t`; `dt` in `t`.
///
/// # Domain
///
/// Every slice has one entry per body; `mu[0] > 0`; `dt` is finite and signed. The work
/// grows as `substeps^levels` during an encounter.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`; rounding errors scale with `T::EPSILON`.
///
/// # References
///
/// Kind: algorithm. Method: `docs/methods/hybrid.md#hybrid_dll98`
/// - Duncan, M. J. and others (1998), A multiple time step symplectic algorithm for integrating close encounters: locator missing; read: none; role: algorithm.
/// - Open gap: the paper was not read (read none, locator missing)
pub fn hybrid_dll98<T: Float>(
    mu: &[T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
    r_crit: &[T],
    work: HybridWork<'_, T>,
    dt: T,
    steps: u32,
    shells: Shells<T>,
) -> Result<(), Error> {
    check_inputs(mu, pos, vel, r_crit, &work, dt)?;
    if shells.levels > MAX_LEVELS {
        return Err(invalid("levels", "must be at most 8"));
    }
    if shells.substeps == 0 {
        return Err(invalid("substeps", "must be at least 1"));
    }
    if !(shells.ratio > T::ZERO && shells.ratio < T::ONE) {
        return Err(invalid("ratio", "must be above 0 and below 1"));
    }
    run(mu, pos, vel, r_crit, work, (dt, steps), |p| {
        p.step_dll98(dt, 0, shells)
    })
}

#[rustfmt::skip]
#[path = "generated/hybrid.rs"]
mod forms;
pub use forms::*;
