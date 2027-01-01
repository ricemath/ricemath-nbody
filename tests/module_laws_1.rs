//! Fixed-seed laws for compositions, tiled gravity, hybrid integration, stages, timescales and trees.
#![cfg(test)]

use ricemath_nbody::Error;
use ricemath_nbody::composition::{
    suzuki4, suzuki6, triple_jump6, triple_jump8, yoshida4, yoshida6,
};
use ricemath_nbody::gravity::accelerations;
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody::stages::{drift, kick};
use ricemath_nbody::timescales::{
    hill_radius, min_crossing_time, min_free_fall_time, min_pair_period, pair_eccentricity,
    pair_semi_major_axis,
};
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};

const CASES: u32 = 2000;
const MODULES: [&str; 6] = [
    "composition",
    "gravity_tiled",
    "hybrid",
    "stages",
    "timescales",
    "tree",
];

/// Xorshift64, with a separate nonzero seed in each test.
struct Random(u64);

impl Random {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.word()) / 4_294_967_296.0
    }

    fn count(&mut self, low: u16, high: u16) -> u16 {
        low + u16::try_from(self.word() % u32::from(high - low + 1)).unwrap()
    }

    fn vector(&mut self, size: f64) -> [f64; 3] {
        core::array::from_fn(|_| self.number(-size, size))
    }
}

#[derive(Debug)]
struct System {
    mu: Vec<f64>,
    pos: Vec<[f64; 3]>,
    vel: Vec<[f64; 3]>,
}

/// Positive masses and separated positions: n in 1..=9, mu in [1/8, 2),
/// x in [3i-1/4, 3i+1/4), y,z in [-1/4,1/4), velocities in [-1/4,1/4).
fn system(random: &mut Random, minimum: u16) -> System {
    let n = random.count(minimum, 9);
    let mut s = System {
        mu: Vec::new(),
        pos: Vec::new(),
        vel: Vec::new(),
    };
    for i in 0..n {
        s.mu.push(random.number(0.125, 2.0));
        let [x, y, z] = random.vector(0.25);
        s.pos.push([3.0 * f64::from(i) + x, y, z]);
        s.vel.push(random.vector(0.25));
    }
    s
}

fn close(got: f64, want: f64, bound: f64, context: &str) {
    assert!(
        (got - want).abs() <= bound,
        "{context}: got={got:e}, want={want:e}, bound={bound:e}"
    );
}

fn close_vectors(got: &[[f64; 3]], want: &[[f64; 3]], bound: f64, context: &str) {
    assert_eq!(got.len(), want.len(), "{context}");
    for (a, b) in got.iter().flatten().zip(want.iter().flatten()) {
        close(*a, *b, bound, context);
    }
}

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

type Composition = fn(
    &[f64],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    f64,
    f64,
    u32,
) -> Result<(), Error>;

const COMPOSITIONS: [(&str, Composition); 6] = [
    ("suzuki4", suzuki4),
    ("suzuki6", suzuki6),
    ("triple_jump6", triple_jump6),
    ("triple_jump8", triple_jump8),
    ("yoshida4", yoshida4),
    ("yoshida6", yoshida6),
];

// Tolerance source: src/composition.rs Float types (EPSILON rounding), and
// docs/methods/composition.md symmetric DKD flows, at most 27 kicks/28 drifts.
// Two runs of at most 3 steps have <=330 stages; 2048 eps times state scale
// allows their product/add rounding and force rounding on these separated, short paths.
#[test]
fn composition_forward_then_backward_returns_the_state() {
    let mut random = Random(101);
    for case in 0..CASES {
        let s = system(&mut random, 1);
        let dt = random.number(-0.001, 0.001);
        let steps = u32::from(random.count(1, 3));
        let softening = random.number(0.125, 1.0);
        for (name, integrate) in COMPOSITIONS {
            let context = format!(
                "seed=101 case={case} {name} {s:?} dt={dt} steps={steps} softening={softening}"
            );
            let (mut p, mut v) = (s.pos.clone(), s.vel.clone());
            let mut a = vec![[0.0; 3]; s.mu.len()];
            for h in [dt, -dt] {
                integrate(&s.mu, &mut p, &mut v, &mut a, softening, h, steps)
                    .unwrap_or_else(|e| panic!("{context}: {e}"));
            }
            let scale = s.pos.iter().flatten().fold(1.0_f64, |a, x| a.max(x.abs()));
            let bound = 2048.0 * f64::EPSILON * scale;
            close_vectors(&p, &s.pos, bound, &context);
            close_vectors(&v, &s.vel, bound, &context);
        }
    }
}

// Tolerance source: docs/methods/composition.md weights sum to one, and
// src/composition.rs Float types specifies EPSILON-scale rounding. With all
// masses zero, the closed form is x + steps*dt*v and unchanged v. Up to six
// steps of at most 28 drifts incur < 512 eps times (|x|+|steps*dt*v|+1),
// including coefficient rounding; 1024 eps also covers the closed-form sums.
#[test]
fn composition_zero_masses_follow_straight_paths() {
    let mut random = Random(108);
    for case in 0..CASES {
        let mut s = system(&mut random, 1);
        s.mu.fill(0.0);
        let dt = random.number(-0.125, 0.125);
        let steps = u32::from(random.count(0, 6));
        let duration = dt * f64::from(steps);
        let expected: Vec<_> = s
            .pos
            .iter()
            .zip(&s.vel)
            .map(|(p, v)| core::array::from_fn(|i| p[i] + duration * v[i]))
            .collect();
        let scale = s.pos.iter().flatten().fold(1.0_f64, |a, x| a.max(x.abs())) + 1.0;
        for (name, integrate) in COMPOSITIONS {
            let context = format!("seed=108 case={case} {name} {s:?} dt={dt} steps={steps}");
            let (mut p, mut v) = (s.pos.clone(), s.vel.clone());
            let mut acc = vec![[0.0; 3]; s.mu.len()];
            integrate(&s.mu, &mut p, &mut v, &mut acc, 0.0, dt, steps)
                .unwrap_or_else(|e| panic!("{context}: {e}"));
            close_vectors(&p, &expected, 1024.0 * f64::EPSILON * scale, &context);
            close_vectors(&v, &s.vel, 0.0, &context);
        }
    }
}

// Tolerance source: src/gravity_tiled.rs documents EPSILON-scale rounding and
// agreement with accelerations to a few rounding units. Each force magnitude is
// <= mu_j/softening^2, so 32 eps per source times sum(mu)/softening^2 bounds
// summation and the differing division order without assuming no cancellation.
#[test]
fn gravity_tiled_agrees_with_direct_gravity_and_scales_with_mass() {
    let mut random = Random(102);
    for case in 0..CASES {
        let s = system(&mut random, 1);
        let softening = random.number(0.125, 1.0);
        let tile = usize::from(random.count(1, 12));
        let context = format!("seed=102 case={case} {s:?} softening={softening} tile={tile}");
        let mut direct = vec![[0.0; 3]; s.mu.len()];
        let mut tiled = direct.clone();
        let mut scaled = direct.clone();
        accelerations(&s.mu, &s.pos, softening, &mut direct)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        accelerations_tiled_nhp07(&s.mu, &s.pos, softening, tile, &mut tiled)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        let doubled: Vec<_> = s.mu.iter().map(|m| 2.0 * m).collect();
        accelerations_tiled_nhp07(&doubled, &s.pos, softening, tile, &mut scaled)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        let bound = 32.0
            * f64::EPSILON
            * f64::from(u16::try_from(s.mu.len()).unwrap())
            * s.mu.iter().sum::<f64>()
            / (softening * softening);
        close_vectors(&tiled, &direct, bound, &context);
        // Power-of-two mass scaling is exact: all intermediate values stay normal.
        for (a, b) in scaled.iter().flatten().zip(tiled.iter().flatten()) {
            close(*a, 2.0 * b, 0.0, &context);
        }
    }
}

// Tolerance source: src/stages.rs Float types and docs/methods/stages.md:
// each flow is one product and one sum. Forward/backward incurs at most
// 4 eps * (|start| + |h rate|), bounded here by 8 eps for inputs in [-1,1].
#[test]
fn stages_kick_and_drift_have_inverse_signed_steps() {
    let mut random = Random(103);
    for case in 0..CASES {
        let n = usize::from(random.count(0, 12));
        let start: Vec<_> = (0..n).map(|_| random.vector(1.0)).collect();
        let rate: Vec<_> = (0..n).map(|_| random.vector(1.0)).collect();
        let h = random.number(-1.0, 1.0);
        let context = format!("seed=103 case={case} start={start:?} rate={rate:?} h={h}");
        let (mut p, mut v) = (start.clone(), start.clone());
        drift(&mut p, &rate, h);
        kick(&mut v, &rate, h);
        close_vectors(&p, &v, 0.0, &context);
        drift(&mut p, &rate, -h);
        kick(&mut v, &rate, -h);
        close_vectors(&p, &start, 8.0 * f64::EPSILON, &context);
        close_vectors(&v, &start, 8.0 * f64::EPSILON, &context);
    }
}

// Tolerance source: docs/methods/hybrid.md democratic coordinates and radial
// force splitting. Spatial inversion negates all vectors while every distance,
// dot product, encounter decision and scalar Kepler solve stays identical.
// Sign changes are exact in f64, so this symmetry needs zero tolerance (signed
// zeros are compared numerically). Positive radii exercise both encounters and
// Kepler paths; random integer substep counts and levels remain small.
#[test]
fn hybrid_spatial_inversion_negates_the_evolved_state() {
    let mut random = Random(104);
    for case in 0..CASES {
        let mut s = system(&mut random, 2);
        s.mu[0] = random.number(64.0, 128.0);
        let rc: Vec<_> = s.mu.iter().map(|_| random.number(0.125, 16.0)).collect();
        let dt = random.number(-0.001, 0.001);
        let steps = u32::from(random.count(1, 3));
        let substeps = u8::try_from(random.count(1, 3)).unwrap();
        let shells = Shells {
            levels: u8::try_from(random.count(0, 2)).unwrap(),
            substeps,
            ratio: random.number(0.25, 0.75),
        };
        for nested in [false, true] {
            let context = format!(
                "seed=104 case={case} {s:?} rc={rc:?} dt={dt} steps={steps} substeps={substeps} shells={shells:?} nested={nested}"
            );
            let mut results = Vec::new();
            for sign in [1.0, -1.0] {
                let mut p: Vec<_> = s.pos.iter().map(|p| p.map(|x| sign * x)).collect();
                let mut v: Vec<_> = s.vel.iter().map(|v| v.map(|x| sign * x)).collect();
                let n = s.mu.len();
                let (mut q, mut w, mut flags) =
                    (vec![[0.0; 3]; n], vec![[0.0; 3]; n], vec![false; n]);
                let work = HybridWork {
                    q: &mut q,
                    v: &mut w,
                    close: &mut flags,
                };
                let result = if nested {
                    hybrid_dll98(&s.mu, &mut p, &mut v, &rc, work, dt, steps, shells)
                } else {
                    hybrid_c99(
                        &s.mu,
                        &mut p,
                        &mut v,
                        &rc,
                        work,
                        dt,
                        steps,
                        u32::from(substeps),
                    )
                };
                result.unwrap_or_else(|e| panic!("{context}: {e}"));
                results.push((p, v));
            }
            let [(p, v), (rp, rv)] = results.as_slice() else {
                panic!("{context}: missing result");
            };
            for (got, original) in rp
                .iter()
                .chain(rv)
                .flatten()
                .zip(p.iter().chain(v).flatten())
            {
                close(*got, -*original, 0.0, &context);
            }
        }
    }
}

// Tolerance source: spec/timescales.yaml route P and the definitions in
// docs/methods/timescales.md: lengths x4 give fall times x8, crossing times x4
// at fixed velocity, and Hill radii x4. Eight eps is the documented Hill-radius
// example's bound; binary length scaling is exact for the other two formulas.
// Scaling velocities by 1/2 as lengths grow by 4 preserves orbital shape and
// gives periods x8 (same method notes); 64 eps covers the period operations.
#[test]
fn timescales_length_scaling_respects_their_dimensions() {
    let mut random = Random(105);
    for case in 0..CASES {
        let s = system(&mut random, 2);
        let scaled: Vec<_> = s.pos.iter().map(|p| p.map(|x| 4.0 * x)).collect();
        let a = random.number(0.125, 16.0);
        let e = random.number(0.0, 0.999);
        let body = random.number(0.0, 2.0);
        let central = random.number(1.0, 128.0);
        let context =
            format!("seed=105 case={case} {s:?} a={a} e={e} body={body} central={central}");
        let fall = min_free_fall_time(&s.mu, &s.pos).unwrap_or_else(|e| panic!("{context}: {e}"));
        let fall4 = min_free_fall_time(&s.mu, &scaled).unwrap_or_else(|e| panic!("{context}: {e}"));
        close(fall4, 8.0 * fall, 0.0, &context);
        let crossing =
            min_crossing_time(&s.pos, &s.vel).unwrap_or_else(|e| panic!("{context}: {e}"));
        let crossing4 =
            min_crossing_time(&scaled, &s.vel).unwrap_or_else(|e| panic!("{context}: {e}"));
        close(crossing4, 4.0 * crossing, 0.0, &context);
        // Small velocities keep every pair bound, including the longest pair.
        let slow: Vec<_> = s.vel.iter().map(|v| v.map(|x| x * 0.125)).collect();
        let slow4: Vec<_> = slow.iter().map(|v| v.map(|x| x * 0.5)).collect();
        let period =
            min_pair_period(&s.mu, &s.pos, &slow).unwrap_or_else(|e| panic!("{context}: {e}"));
        let period4 =
            min_pair_period(&s.mu, &scaled, &slow4).unwrap_or_else(|e| panic!("{context}: {e}"));
        close(
            period4,
            8.0 * period,
            64.0 * f64::EPSILON * period4,
            &context,
        );
        let hill = hill_radius(a, e, body, central).unwrap_or_else(|e| panic!("{context}: {e}"));
        let hill4 =
            hill_radius(4.0 * a, e, body, central).unwrap_or_else(|e| panic!("{context}: {e}"));
        close(
            hill4,
            4.0 * hill,
            8.0 * f64::EPSILON * hill4.abs(),
            &context,
        );
    }
}

// Tolerance source: docs/methods/timescales.md gives r_p=a(1-e),
// h^2=mu*a*(1-e^2), and period=2*pi*a*sqrt(a/mu). src/timescales.rs
// specifies EPSILON-scale errors. For e in [1/8,3/4) the energy subtraction
// has condition number <=7; 32 eps covers the <=20 operations plus that
// subtraction, and 64 eps covers the period's additional sqrt/products.
#[test]
fn timescales_pericentre_recovers_the_orbit_and_its_period() {
    let mut random = Random(106);
    for case in 0..CASES {
        let a = random.number(0.5, 8.0);
        let e = random.number(0.125, 0.75);
        let mu = random.number(0.25, 4.0);
        let r = [a * (1.0 - e), 0.0, 0.0];
        let v = [0.0, libm::sqrt(mu * (1.0 + e) / (a * (1.0 - e))), 0.0];
        let context = format!("seed=106 case={case} a={a} e={e} mu={mu} r={r:?} v={v:?}");
        let axis = pair_semi_major_axis(mu, r, v).unwrap_or_else(|e| panic!("{context}: {e}"));
        let ecc = pair_eccentricity(mu, r, v).unwrap_or_else(|e| panic!("{context}: {e}"));
        close(axis, a, 32.0 * f64::EPSILON * a, &context);
        close(ecc, e, 32.0 * f64::EPSILON, &context);
        let period = min_pair_period(&[mu, 0.0], &[[0.0; 3], r], &[[0.0; 3], v])
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        let expected = 2.0 * core::f64::consts::PI * a * libm::sqrt(a / mu);
        close(period, expected, 64.0 * f64::EPSILON * expected, &context);
    }
}

// Tolerance source: docs/methods/tree.md states theta=0 opens every cell and
// is the direct sum apart from summation order. As for tiled gravity, 32 eps
// per source times sum(mu)/softening^2 bounds rounding without cancellation
// assumptions. At positive theta only mass scaling is checked: doubling mu
// preserves cell centers/opening decisions exactly, so acceleration doubles
// exactly; no unproven bound on the monopole approximation is assumed.
#[test]
fn tree_zero_opening_angle_is_direct_and_mass_scaling_is_linear() {
    let mut random = Random(107);
    for case in 0..CASES {
        let s = system(&mut random, 1);
        let n = s.mu.len();
        let softening = random.number(0.125, 1.0);
        let theta = random.number(0.25, 1.5);
        let context = format!("seed=107 case={case} {s:?} softening={softening} theta={theta}");
        let mut direct = vec![[0.0; 3]; n];
        accelerations(&s.mu, &s.pos, softening, &mut direct)
            .unwrap_or_else(|e| panic!("{context}: {e}"));
        let doubled: Vec<_> = s.mu.iter().map(|m| 2.0 * m).collect();
        for angle in [0.0, theta] {
            let mut results = Vec::new();
            for mass in [&s.mu, &doubled] {
                // Separated bodies need at most 8n nodes (TreeWork contract),
                // plus spare nodes for subdivisions close to cell boundaries.
                let mut nodes = vec![TreeNode::EMPTY; 8 * n + 64];
                let mut order = vec![0; n];
                let mut acc = vec![[0.0; 3]; n];
                let work = TreeWork {
                    nodes: &mut nodes,
                    order: &mut order,
                };
                accelerations_tree_bh86(mass, &s.pos, softening, angle, work, &mut acc)
                    .unwrap_or_else(|e| panic!("{context} angle={angle}: {e}"));
                results.push(acc);
            }
            let [acc, twice] = results.as_slice() else {
                panic!("{context}: missing result");
            };
            if angle.to_bits() == 0.0_f64.to_bits() {
                let bound = 32.0
                    * f64::EPSILON
                    * f64::from(u16::try_from(n).unwrap())
                    * s.mu.iter().sum::<f64>()
                    / (softening * softening);
                close_vectors(acc, &direct, bound, &context);
            }
            for (a, b) in twice.iter().flatten().zip(acc.iter().flatten()) {
                close(*a, 2.0 * b, 0.0, &context);
            }
        }
    }
}
