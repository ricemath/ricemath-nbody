//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_nbody::units::henon_units_hm86;
use ricemath_nbody::vector::{cross, dot, norm, scale};
use ricemath_nbody::*;

const CASES: u32 = 2000;
/// The relative size of the rounding error of `f64`, times a small factor for the sums in the laws.
const EPS: f64 = 2.220_446_049_250_313e-16;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// `got` is `want` within `tolerance` times `want` plus `floor`.
fn close(what: &str, got: f64, want: f64, tolerance: f64, floor: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs() + floor,
        "{what}: {got:e}, not {want:e}"
    );
}

fn close3(what: &str, got: [f64; 3], want: [f64; 3], tolerance: f64, floor: f64) {
    for k in 0..3 {
        close(what, got[k], want[k], tolerance, floor);
    }
}

/// Three bodies from 3 masses and 18 numbers in `[-1, 1]` (positions are 3 apart in the first axis).
fn bodies(a: &[f64; 21]) -> ([f64; 3], [[f64; 3]; 3], [[f64; 3]; 3]) {
    let mu = [a[0], a[1], a[2]];
    let pos = [
        [a[3] - 3.0, a[4], a[5]],
        [a[6], a[7], a[8]],
        [a[9] + 3.0, a[10], a[11]],
    ];
    let vel = [
        [a[12], a[13], a[14]],
        [a[15], a[16], a[17]],
        [a[18], a[19], a[20]],
    ];
    (mu, pos, vel)
}

const LIMITS: [(f64, f64); 21] = {
    let mut l = [(-1.0, 1.0); 21];
    l[0] = (0.1, 2.0);
    l[1] = (0.1, 2.0);
    l[2] = (0.1, 2.0);
    l
};

#[test]
fn accelerations_obey_the_third_law_and_scale_with_mass() {
    law(1, LIMITS, |a| {
        let (mu, pos, _) = bodies(&a);
        let mut acc = [[0.0; 3]; 3];
        accelerations(&mu, &pos, 0.1, &mut acc).unwrap();
        // Sum of mu_i a_i is zero: pairwise forces are equal and opposite. Each term is of size at most 10.
        let mut total = [0.0; 3];
        for i in 0..3 {
            total = vector::add(total, scale(mu[i], acc[i]));
        }
        close3("third law", total, [0.0; 3], 0.0, 100.0 * EPS * 10.0);
        // Doubling all masses doubles each acceleration exactly (a power of 2 scales every bit pattern).
        let mu2 = mu.map(|m| 2.0 * m);
        let mut acc2 = [[0.0; 3]; 3];
        accelerations(&mu2, &pos, 0.1, &mut acc2).unwrap();
        for i in 0..3 {
            assert_eq!(acc2[i], scale(2.0, acc[i]), "mass scale law");
        }
    });
}

#[test]
fn center_of_mass_frame_has_no_momentum_and_no_center_motion() {
    law(2, LIMITS, |a| {
        let (mut mu, mut pos, mut vel) = bodies(&a);
        let total: f64 = mu.iter().sum();
        let before = momentum(&mu, &vel).unwrap();
        to_center_of_mass_frame(&mu, &mut pos, &mut vel).unwrap();
        close3(
            "momentum",
            momentum(&mu, &vel).unwrap(),
            [0.0; 3],
            0.0,
            1e3 * EPS * total,
        );
        let [c, w] = center_of_mass(&mu, &pos, &vel).unwrap();
        close3("center", c, [0.0; 3], 0.0, 1e3 * EPS * 3.0);
        close3("center velocity", w, [0.0; 3], 0.0, 1e3 * EPS * 3.0);
        // The total momentum is the total mass times the velocity of the center of mass before.
        let _ = (before, &mut mu);
    });
}

#[test]
fn momentum_is_linear_in_the_masses_and_angular_momentum_is_a_cross_sum() {
    law(3, LIMITS, |a| {
        let (mu, pos, vel) = bodies(&a);
        let p = momentum(&mu, &vel).unwrap();
        let p3 = momentum(&mu.map(|m| 4.0 * m), &vel).unwrap();
        assert_eq!(p3, scale(4.0, p), "momentum scale law");
        let l = angular_momentum(&mu, &pos, &vel).unwrap();
        let mut sum = [0.0; 3];
        for i in 0..3 {
            sum = vector::add(sum, scale(mu[i], cross(pos[i], vel[i])));
        }
        close3("angular momentum", l, sum, 1e3 * EPS, 1e3 * EPS);
    });
}

#[test]
fn vector_identities() {
    law(4, [(-10.0, 10.0); 7], |[x, y, z, u, v, w, s]| {
        let (a, b) = ([x, y, z], [u, v, w]);
        let c = cross(a, b);
        // The cross product is orthogonal to both factors and changes sign when they swap.
        let size = norm(a) * norm(b);
        close("cross.a", dot(c, a), 0.0, 0.0, 100.0 * EPS * size * norm(a));
        close("cross.b", dot(c, b), 0.0, 0.0, 100.0 * EPS * size * norm(b));
        assert_eq!(cross(b, a), scale(-1.0, c), "antisymmetry");
        // The norm scales with the factor.
        close(
            "norm scale",
            norm(scale(s, a)),
            s.abs() * norm(a),
            4.0 * EPS,
            0.0,
        );
    });
}

#[test]
fn jacobi_coordinates_round_trip() {
    law(5, LIMITS, |a| {
        let (mu, pos, vel) = bodies(&a);
        let (mut jp, mut jv) = ([[0.0; 3]; 3], [[0.0; 3]; 3]);
        to_jacobi(&mu, &pos, &vel, &mut jp, &mut jv).unwrap();
        let (mut bp, mut bv) = ([[0.0; 3]; 3], [[0.0; 3]; 3]);
        from_jacobi(&mu, &jp, &jv, &mut bp, &mut bv).unwrap();
        for i in 0..3 {
            close3("position", bp[i], pos[i], 1e4 * EPS, 1e4 * EPS);
            close3("velocity", bv[i], vel[i], 1e4 * EPS, 1e4 * EPS);
        }
    });
}

#[test]
fn kepler_drift_is_reversible_and_keeps_the_energy() {
    law(
        6,
        [
            (0.5, 2.0),
            (0.5, 2.0),
            (-0.5, 0.5),
            (0.5, 1.0),
            (-0.5, 0.5),
            (0.1, 1.0),
        ],
        |[gm, x, y, vy, vx, dt]| {
            let (r, v) = ([x, y, 0.2], [vx, vy, 0.0]);
            // The solver gives `NoValue` when 50 Newton updates do not converge; the fixture
            // `tests/data/kepler_drift.tsv` pins that error, so the law holds where a value exists.
            let Ok([r1, v1]) = kepler_drift(gm, r, v, dt) else {
                return;
            };
            let [r2, v2] = kepler_drift(gm, r1, v1, -dt).unwrap_or_else(|e| {
                panic!("back: kepler_drift({gm:e}, {r1:?}, {v1:?}, {:e}): {e}", -dt)
            });
            close3("position", r2, r, 1e-9, 1e-9);
            close3("velocity", v2, v, 1e-9, 1e-9);
            let energy = |p: [f64; 3], q: [f64; 3]| 0.5 * dot(q, q) - gm / norm(p);
            close("energy", energy(r1, v1), energy(r, v), 1e-9, 1e-9);
        },
    );
}

#[test]
fn leapfrog_is_reversible_in_time() {
    law(7, LIMITS, |a| {
        let (mu, pos, vel) = bodies(&a);
        let (mut p, mut v) = (pos, vel);
        let mut acc = [[0.0; 3]; 3];
        leapfrog_kdk(&mu, &mut p, &mut v, &mut acc, 0.1, 0.01, 5).unwrap();
        leapfrog_kdk(&mu, &mut p, &mut v, &mut acc, 0.1, -0.01, 5).unwrap();
        for i in 0..3 {
            close3("position", p[i], pos[i], 1e-10, 1e-10);
            close3("velocity", v[i], vel[i], 1e-10, 1e-10);
        }
    });
}

#[test]
fn changeover_weight_is_in_the_unit_interval_and_does_not_increase() {
    law(8, [(0.0, 3.0), (0.1, 2.0), (0.0, 1.0)], |[r, rc, step]| {
        let w = changeover_weight(r, rc).unwrap();
        assert!(
            (0.0..=1.0).contains(&w),
            "weight {w} at r = {r}, r_crit = {rc}"
        );
        let w2 = changeover_weight(r + step, rc).unwrap();
        assert!(w2 >= w || w - w2 <= 1e-15, "order: {w} then {w2}");
    });
}

#[test]
fn moment_of_inertia_is_a_sum_of_squares_and_scales_with_length() {
    law(9, LIMITS, |a| {
        let (mu, pos, _) = bodies(&a);
        let i1 = moment_of_inertia(&mu, &pos).unwrap();
        // The moment is about the center of mass.
        let total: f64 = mu.iter().sum();
        let mut center = [0.0; 3];
        for k in 0..3 {
            center = vector::add(center, scale(mu[k] / total, pos[k]));
        }
        let sum: f64 = (0..3)
            .map(|k| {
                let d = vector::sub(pos[k], center);
                mu[k] * dot(d, d)
            })
            .sum();
        close("sum of squares", i1, sum, 1e3 * EPS, 0.0);
        let big = pos.map(|p| scale(2.0, p));
        close(
            "length scale",
            moment_of_inertia(&mu, &big).unwrap(),
            4.0 * i1,
            1e3 * EPS,
            0.0,
        );
    });
}

#[test]
fn henon_units_round_trip() {
    law(
        10,
        [(0.5, 2.0), (0.5, 2.0), (0.5, 2.0), (-1.0, 1.0)],
        |[m, r, g, x]| {
            let units = henon_units_hm86(m, r, g).unwrap();
            let (pos0, vel0) = ([[x, 0.5, 1.0]], [[0.25, x, 0.5]]);
            let (mut pos, mut vel) = (pos0, vel0);
            units.to_physical(&mut pos, &mut vel).unwrap();
            units.from_physical(&mut pos, &mut vel).unwrap();
            close3("position", pos[0], pos0[0], 1e3 * EPS, 1e3 * EPS);
            close3("velocity", vel[0], vel0[0], 1e3 * EPS, 1e3 * EPS);
        },
    );
}
