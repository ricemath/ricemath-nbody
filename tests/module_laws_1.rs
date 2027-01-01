//! Fixed-seed laws for compositions, tiled gravity, hybrid integration, stages, timescales and trees.
#![cfg(test)]

use ricemath_nbody::composition::{suzuki4, suzuki6, triple_jump6, triple_jump8, yoshida4, yoshida6};
use ricemath_nbody::gravity::accelerations;
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody::stages::{drift, kick};
use ricemath_nbody::timescales::{
    hill_radius, min_crossing_time, min_free_fall_time, min_pair_period, pair_eccentricity,
    pair_semi_major_axis,
};
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
use ricemath_nbody::Error;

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
        std::array::from_fn(|_| self.number(-size, size))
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
            let context = format!("seed=101 case={case} {name} {s:?} dt={dt} steps={steps} softening={softening}");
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
        let bound = 32.0 * f64::EPSILON * f64::from(u16::try_from(s.mu.len()).unwrap())
            * s.mu.iter().sum::<f64>() / (softening * softening);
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
