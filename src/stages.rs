//! The two stages of every splitting integrator of the crate (design point N7 of `PLAN.md`):
//! the kick `v = v + h a` and the drift `x = x + h v`, each part with this operation order.
//!
//! The functions do not check their inputs: they pair the entries of the two slices in order
//! and stop at the end of the shorter slice. The integrators check the slices first.

use crate::float::Float;

/// The kick: `vel[i] = vel[i] + h acc[i]`, each part.
pub fn kick<T: Float>(vel: &mut [[T; 3]], acc: &[[T; 3]], h: T) {
    for (v, a) in vel.iter_mut().zip(acc) {
        for (vc, &ac) in v.iter_mut().zip(a) {
            *vc = *vc + h * ac;
        }
    }
}

/// The drift: `pos[i] = pos[i] + h vel[i]`, each part.
pub fn drift<T: Float>(pos: &mut [[T; 3]], vel: &[[T; 3]], h: T) {
    for (p, v) in pos.iter_mut().zip(vel) {
        for (pc, &vc) in p.iter_mut().zip(v) {
            *pc = *pc + h * vc;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{drift, kick};

    #[test]
    fn kick_and_drift() {
        let mut v = [[1.0_f64, 2.0, 3.0], [0.0, 0.0, 0.0]];
        kick(&mut v, &[[2.0, 0.0, -2.0], [1.0, 1.0, 1.0]], 0.5);
        assert_eq!(v, [[2.0, 2.0, 2.0], [0.5, 0.5, 0.5]]);
        let mut x = [[0.0_f32, 1.0, 2.0]];
        drift(&mut x, &[[4.0, 4.0, -4.0]], 0.25);
        assert_eq!(x, [[1.0, 2.0, 1.0]]);
    }
}
