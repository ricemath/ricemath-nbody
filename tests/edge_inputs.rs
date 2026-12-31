//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
use ricemath_nbody::units::{henon_units_hm86, to_henon_hm86};
use ricemath_nbody::vector::{add, cross, dot, norm, scale, sub};
use ricemath_nbody::*;
use std::panic::catch_unwind;

// not here: error_kind: C function that names the kind of an error; it has no number to test.
// not here: error_kind_name: C function that gives the name of an error kind; it has no number to test.
// not here: note_text: C function that gives a text; it has no number to test.
// not here: tree_node_align: C function that gives the alignment of a type; it has no number to test.
// not here: tree_node_size: C function that gives the size of a type; it has no number to test.
// not here: version: C function that gives the version text; it has no number to test.
// not here: batch_kernel: helper that gives the name of the kernel; it has no number to test.
// not here: new: constructor of a type; it has no number to test.
// not here: count: helper; it has no number to test.

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function. `nan_ok` is true for a function that
/// permits NaN as input or result.
fn run<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    nan_ok: bool,
    call: impl FnOnce() -> Result<R, E>,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        if !nan_ok {
            assert!(
                !a.iter().any(|x| x.is_nan()),
                "{name}{a:?}: NaN was accepted"
            );
            assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
        }
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    nan_ok: bool,
    used: &[usize],
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for &i in used {
        for &j in used.iter().filter(|&&j| j >= i) {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, nan_ok, || call(a));
                }
            }
        }
    }
}

fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    let all: Vec<usize> = (0..N).collect();
    sweep_with(name, false, &all, good, call);
}

/// Like `sweep`, but only the arguments with the given indices are used by the function.
fn sweep_on<const N: usize, R: Debug, E: Debug>(
    name: &str,
    used: &[usize],
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, false, used, good, call);
}

/// Indices of the numbers of `system`: masses, positions, velocities.
const MU: [usize; 2] = [0, 1];
const POS: [usize; 6] = [2, 3, 4, 5, 6, 7];
const VEL: [usize; 6] = [8, 9, 10, 11, 12, 13];

fn on(parts: &[&[usize]]) -> Vec<usize> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A system of two bodies from 14 numbers: two masses, two positions, two velocities.
fn system(a: &[f64]) -> ([f64; 2], [[f64; 3]; 2], [[f64; 3]; 2]) {
    (
        [a[0], a[1]],
        [[a[2], a[3], a[4]], [a[5], a[6], a[7]]],
        [[a[8], a[9], a[10]], [a[11], a[12], a[13]]],
    )
}

/// The good numbers of `system`.
const GOOD: [f64; 14] = [
    1.0, 0.001, 0.0, 0.0, 0.0, 1.0, 0.1, 0.2, 0.0, 0.0, 0.0, 0.0, 1.0, 0.1,
];

/// The good numbers of `system`, then two more numbers.
fn good2(x: f64, y: f64) -> [f64; 16] {
    let mut a = [0.0; 16];
    a[..14].copy_from_slice(&GOOD);
    a[14] = x;
    a[15] = y;
    a
}

fn pair(x: f64, y: f64, z: f64) -> [f64; 3] {
    [x, y, z]
}

#[test]
fn plain_scalar_functions() {
    sweeps! {
        changeover_weight(r = 0.5, rc = 1.0) => changeover_weight(r, rc);
        changeover_weight_derivative(r = 0.5, rc = 1.0) => changeover_weight_derivative(r, rc);
        mutual_hill_radius(a1 = 1.0, a2 = 2.0, m1 = 1e-3, m2 = 1e-3, mc = 1.0)
            => mutual_hill_radius(a1, a2, m1, m2, mc);
        hill_radius(a = 1.0, e = 0.1, m = 1e-3, mc = 1.0) => hill_radius(a, e, m, mc);
        pair_semi_major_axis(mu = 1.0, x = 1.0, y = 0.0, vx = 0.0, vy = 1.0)
            => pair_semi_major_axis(mu, pair(x, y, 0.0), pair(vx, vy, 0.0));
        pair_eccentricity(mu = 1.0, x = 1.0, y = 0.0, vx = 0.0, vy = 0.9)
            => pair_eccentricity(mu, pair(x, y, 0.0), pair(vx, vy, 0.0));
        henon_units_hm86(m = 1.0, r = 1.0, g = 1.0) => henon_units_hm86(m, r, g).map(|u| format!("{u:?}"));
        linear_closest_approach(x = 1.0, y = 0.2, vx = -1.0, vy = 0.0, dt = 2.0)
            => linear_closest_approach(pair(x, y, 0.0), pair(vx, vy, 0.0), pair(-x, 0.0, 0.0), pair(0.0, vy, 0.0), dt);
        linear_collision_time(x = 1.0, y = 0.2, vx = -1.0, rs = 0.5, dt = 4.0)
            => linear_collision_time(pair(x, y, 0.0), pair(vx, 0.0, 0.0), pair(0.0, 0.0, 0.0), pair(0.0, 0.0, 0.0), rs, dt);
        merge_pair(m1 = 1.0, m2 = 2.0, x = 1.0, vx = 0.5, vy = -0.5)
            => merge_pair(m1, pair(x, 0.0, 0.0), pair(vx, vy, 0.0), m2, pair(0.0, 1.0, 0.0), pair(vy, vx, 0.0));
        kepler_drift(gm = 1.0, x = 1.0, vy = 1.0, vx = 0.1, dt = 0.5)
            => kepler_drift(gm, pair(x, 0.0, 0.0), pair(vx, vy, 0.0), dt);
    }
}

#[test]
fn plain_vector_helpers_permit_nan() {
    // NaN is permitted: the vector helpers are plain arithmetic with no error type; a NaN input gives a NaN result.
    let ok = |v: [f64; 3]| Ok::<_, ()>(v);
    sweep_with(
        "add",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 4.0],
        |[a, b, c, d]| ok(add(pair(a, b, c), pair(d, 1.0, 1.0))),
    );
    sweep_with(
        "sub",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 4.0],
        |[a, b, c, d]| ok(sub(pair(a, b, c), pair(d, 1.0, 1.0))),
    );
    sweep_with(
        "scale",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 4.0],
        |[a, b, c, d]| ok(scale(a, pair(b, c, d))),
    );
    sweep_with(
        "cross",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 4.0],
        |[a, b, c, d]| ok(cross(pair(a, b, c), pair(d, 1.0, 1.0))),
    );
    sweep_with(
        "dot",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 4.0],
        |[a, b, c, d]| Ok::<_, ()>(dot(pair(a, b, c), pair(d, 1.0, 1.0))),
    );
    sweep_with("norm", true, &[0, 1, 2], [1.0, 2.0, 3.0], |[a, b, c]| {
        Ok::<_, ()>(norm(pair(a, b, c)))
    });
    // NaN is permitted: kick and drift are plain arithmetic with no error type.
    sweep_with(
        "kick",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 0.5],
        |[a, b, c, h]| {
            let mut vel = [pair(a, b, c)];
            stages::kick(&mut vel, &[pair(1.0, 1.0, 1.0)], h);
            Ok::<_, ()>(vel)
        },
    );
    sweep_with(
        "drift",
        true,
        &[0, 1, 2, 3],
        [1.0, 2.0, 3.0, 0.5],
        |[a, b, c, h]| {
            let mut pos = [pair(a, b, c)];
            stages::drift(&mut pos, &[pair(1.0, 1.0, 1.0)], h);
            Ok::<_, ()>(pos)
        },
    );
}

#[test]
fn plain_system_functions() {
    sweep_on(
        "accelerations",
        &on(&[&MU, &POS, &[14]]),
        good2(0.0, 0.0),
        |a| {
            let (mu, pos, _) = system(&a);
            let mut acc = [[0.0; 3]; 2];
            accelerations(&mu, &pos, a[14], &mut acc).map(|()| acc)
        },
    );
    sweep_on(
        "accelerations_tiled_nhp07",
        &on(&[&MU, &POS, &[14]]),
        good2(0.0, 0.0),
        |a| {
            let (mu, pos, _) = system(&a);
            let mut acc = [[0.0; 3]; 2];
            accelerations_tiled_nhp07(&mu, &pos, a[14], 1, &mut acc).map(|()| acc)
        },
    );
    sweep_on(
        "accelerations_tree_bh86",
        &on(&[&MU, &POS, &[14, 15]]),
        good2(0.0, 0.5),
        |a| {
            let (mu, pos, _) = system(&a);
            let mut acc = [[0.0; 3]; 2];
            let mut nodes = [TreeNode::EMPTY; 64];
            let mut order = [0_usize; 2];
            let work = TreeWork {
                nodes: &mut nodes,
                order: &mut order,
            };
            accelerations_tree_bh86(&mu, &pos, a[14], a[15], work, &mut acc).map(|()| acc)
        },
    );
    sweep_on(
        "energy",
        &on(&[&MU, &POS, &VEL, &[14]]),
        good2(0.0, 0.0),
        |a| {
            let (mu, pos, vel) = system(&a);
            energy(&mu, &pos, &vel, a[14])
        },
    );
    sweep_on(
        "virial_ratio",
        &on(&[&MU, &POS, &VEL, &[14]]),
        good2(0.0, 0.0),
        |a| {
            let (mu, pos, vel) = system(&a);
            virial_ratio(&mu, &pos, &vel, a[14])
        },
    );
}

#[test]
fn plain_invariant_functions() {
    sweep_on("momentum", &on(&[&MU, &VEL]), GOOD, |a| {
        let (mu, _, vel) = system(&a);
        momentum(&mu, &vel)
    });
    sweep("angular_momentum", GOOD, |a| {
        let (mu, pos, vel) = system(&a);
        angular_momentum(&mu, &pos, &vel)
    });
    sweep("center_of_mass", GOOD, |a| {
        let (mu, pos, vel) = system(&a);
        center_of_mass(&mu, &pos, &vel)
    });
    sweep("to_center_of_mass_frame", GOOD, |a| {
        let (mu, mut pos, mut vel) = system(&a);
        to_center_of_mass_frame(&mu, &mut pos, &mut vel).map(|()| (pos, vel))
    });
    sweep_on("moment_of_inertia", &on(&[&MU, &POS]), GOOD, |a| {
        let (mu, pos, _) = system(&a);
        moment_of_inertia(&mu, &pos)
    });
    sweep("moment_of_inertia_rate", GOOD, |a| {
        let (mu, pos, vel) = system(&a);
        moment_of_inertia_rate(&mu, &pos, &vel)
    });
    sweep_on("inertia_tensor", &on(&[&MU, &POS]), GOOD, |a| {
        let (mu, pos, _) = system(&a);
        inertia_tensor(&mu, &pos)
    });
    sweep_on("closest_pair", &POS, GOOD, |a| {
        let (_, pos, _) = system(&a);
        closest_pair(&pos)
    });
    sweep_on("min_free_fall_time", &on(&[&MU, &POS]), GOOD, |a| {
        let (mu, pos, _) = system(&a);
        min_free_fall_time(&mu, &pos)
    });
    sweep_on("min_crossing_time", &on(&[&POS, &VEL]), GOOD, |a| {
        let (_, pos, vel) = system(&a);
        min_crossing_time(&pos, &vel)
    });
    sweep("min_pair_period", GOOD, |a| {
        let (mu, pos, vel) = system(&a);
        min_pair_period(&mu, &pos, &vel)
    });
    sweep("to_jacobi", GOOD, |a| {
        let (mu, pos, vel) = system(&a);
        let (mut jp, mut jv) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
        to_jacobi(&mu, &pos, &vel, &mut jp, &mut jv).map(|()| (jp, jv))
    });
    sweep("from_jacobi", GOOD, |a| {
        let (mu, pos, vel) = system(&a);
        let (mut jp, mut jv) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
        from_jacobi(&mu, &pos, &vel, &mut jp, &mut jv).map(|()| (jp, jv))
    });
    sweep("to_henon_hm86", GOOD, |a| {
        let (mut mu, mut pos, mut vel) = system(&a);
        to_henon_hm86(&mut mu, &mut pos, &mut vel).map(|u| format!("{u:?}{mu:?}{pos:?}{vel:?}"))
    });
    sweep_on("to_physical", &on(&[&POS, &VEL]), GOOD, |a| {
        let (_, mut pos, mut vel) = system(&a);
        let units = henon_units_hm86(1.0, 1.0, 1.0).unwrap();
        units.to_physical(&mut pos, &mut vel).map(|()| (pos, vel))
    });
    sweep_on("from_physical", &on(&[&POS, &VEL]), GOOD, |a| {
        let (_, mut pos, mut vel) = system(&a);
        let units = henon_units_hm86(1.0, 1.0, 1.0).unwrap();
        units.from_physical(&mut pos, &mut vel).map(|()| (pos, vel))
    });
}

/// The integrators that take `mu, pos, vel, acc, softening, dt, steps`.
macro_rules! integrators {
    ($($name:ident),+) => {
        $(sweep(stringify!($name), good2(0.0, 0.01), |a| {
            let (mu, mut pos, mut vel) = system(&a);
            let mut acc = [[0.0; 3]; 2];
            $name(&mu, &mut pos, &mut vel, &mut acc, a[14], a[15], 2).map(|()| (pos, vel))
        });)+
    };
}

#[test]
fn plain_integrators() {
    integrators!(
        leapfrog_kdk,
        leapfrog_dkd,
        yoshida4,
        yoshida6,
        triple_jump6,
        triple_jump8,
        suzuki4,
        suzuki6
    );
    sweep("leapfrog_kdk_compensated", good2(0.0, 0.01), |a| {
        let (mu, mut pos, mut vel) = system(&a);
        let mut acc = [[0.0; 3]; 2];
        let (mut cp, mut cv) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
        leapfrog_kdk_compensated(
            &mu,
            &mut pos,
            &mut vel,
            &mut acc,
            (&mut cp, &mut cv),
            a[14],
            a[15],
            2,
        )
        .map(|()| (pos, vel))
    });
    sweep_on(
        "wisdom_holman",
        &on(&[&MU, &POS, &VEL, &[15]]),
        good2(0.0, 0.01),
        |a| {
            let (mu, mut pos, mut vel) = system(&a);
            let mut acc = [[0.0; 3]; 2];
            let (mut jp, mut jv) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
            wisdom_holman(
                &mu, &mut pos, &mut vel, &mut acc, &mut jp, &mut jv, a[15], 2,
            )
            .map(|()| (pos, vel))
        },
    );
}

#[test]
fn plain_hybrid_integrators() {
    sweep("hybrid_c99", good2(0.5, 0.01), |a| {
        let (mu, mut pos, mut vel) = system(&a);
        let (mut q, mut v, mut close) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [false; 2]);
        let work = HybridWork {
            q: &mut q,
            v: &mut v,
            close: &mut close,
        };
        hybrid_c99(&mu, &mut pos, &mut vel, &[a[14], a[14]], work, a[15], 2, 2).map(|()| (pos, vel))
    });
    sweep("hybrid_dll98", good2(0.5, 0.01), |a| {
        let (mu, mut pos, mut vel) = system(&a);
        let (mut q, mut v, mut close) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [false; 2]);
        let work = HybridWork {
            q: &mut q,
            v: &mut v,
            close: &mut close,
        };
        let shells = Shells {
            levels: 1,
            substeps: 2,
            ratio: 0.5,
        };
        hybrid_dll98(
            &mu,
            &mut pos,
            &mut vel,
            &[a[14], a[14]],
            work,
            a[15],
            2,
            shells,
        )
        .map(|()| (pos, vel))
    });
}

#[test]
fn whole_numbers_at_the_limits() {
    for steps in [0_u32, 1, u32::MAX >> 30, 1 << 20] {
        let (mu, mut pos, mut vel) = system(&GOOD);
        let mut acc = [[0.0; 3]; 2];
        let name = "leapfrog_kdk";
        if steps <= 4 {
            run(name, &[], false, || {
                leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.0, steps)
            });
        }
    }
    for tile in [0_usize, 1, 2, 3, usize::MAX] {
        let (mu, pos, _) = system(&GOOD);
        let mut acc = [[0.0; 3]; 2];
        run("accelerations_tiled_nhp07", &[], false, || {
            accelerations_tiled_nhp07(&mu, &pos, 0.0, tile, &mut acc)
        });
    }
    for substeps in [0_u32, 1, 65_535, 65_536, u32::MAX] {
        let (mu, mut pos, mut vel) = system(&GOOD);
        let (mut q, mut v, mut close) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [false; 2]);
        let work = HybridWork {
            q: &mut q,
            v: &mut v,
            close: &mut close,
        };
        if substeps <= 2 || substeps > 65_535 {
            run("hybrid_c99", &[], false, || {
                hybrid_c99(&mu, &mut pos, &mut vel, &[0.5, 0.5], work, 0.0, 0, substeps)
            });
        }
    }
    for levels in [0_u8, 1, 8, 9, u8::MAX] {
        let (mu, mut pos, mut vel) = system(&GOOD);
        let (mut q, mut v, mut close) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [false; 2]);
        let work = HybridWork {
            q: &mut q,
            v: &mut v,
            close: &mut close,
        };
        let shells = Shells {
            levels,
            substeps: u8::MAX,
            ratio: 0.5,
        };
        run("hybrid_dll98", &[], false, || {
            hybrid_dll98(&mu, &mut pos, &mut vel, &[0.5, 0.5], work, 0.0, 0, shells)
        });
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let mu3 = [1.0, 1.0, 1.0];
    let pos2 = [[0.0; 3], [1.0, 0.0, 0.0]];
    let mut acc1 = [[0.0; 3]; 1];
    let mut acc2 = [[0.0; 3]; 2];
    let none: [[f64; 3]; 0] = [];
    let mut none_mut: [[f64; 3]; 0] = [];
    let m: [f64; 0] = [];
    let a = &[];
    run("accelerations", a, false, || {
        accelerations(&m, &none, 0.0, &mut none_mut)
    });
    run("accelerations", a, false, || {
        accelerations(&mu3, &pos2, 0.0, &mut acc2)
    });
    run("accelerations", a, false, || {
        accelerations(&[1.0, 1.0], &pos2, 0.0, &mut acc1)
    });
    run("energy", a, false, || energy(&m, &none, &none, 0.0));
    run("energy", a, false, || energy(&mu3, &pos2, &pos2, 0.0));
    run("momentum", a, false, || momentum(&m, &none));
    run("momentum", a, false, || momentum(&mu3, &pos2));
    run("angular_momentum", a, false, || {
        angular_momentum(&m, &none, &none)
    });
    run("angular_momentum", a, false, || {
        angular_momentum(&mu3, &pos2, &pos2)
    });
    run("center_of_mass", a, false, || {
        center_of_mass(&m, &none, &none)
    });
    run("center_of_mass", a, false, || {
        center_of_mass(&mu3, &pos2, &pos2)
    });
    run("moment_of_inertia", a, false, || {
        moment_of_inertia(&m, &none)
    });
    run("moment_of_inertia", a, false, || {
        moment_of_inertia(&mu3, &pos2)
    });
    run("moment_of_inertia_rate", a, false, || {
        moment_of_inertia_rate(&m, &none, &none)
    });
    run("inertia_tensor", a, false, || inertia_tensor(&m, &none));
    run("closest_pair", a, false, || closest_pair(&none));
    run("closest_pair", a, false, || closest_pair(&pos2[..1]));
    run("min_free_fall_time", a, false, || {
        min_free_fall_time(&m, &none)
    });
    run("min_crossing_time", a, false, || {
        min_crossing_time(&none, &none)
    });
    run("min_crossing_time", a, false, || {
        min_crossing_time(&pos2, &pos2[..1])
    });
    run("min_pair_period", a, false, || {
        min_pair_period(&m, &none, &none)
    });
    run("virial_ratio", a, false, || {
        virial_ratio(&m, &none, &none, 0.0)
    });
}

#[test]
fn empty_lists_and_wrong_lengths_of_integrators() {
    let mu3 = [1.0, 1.0, 1.0];
    let pos2 = [[0.0; 3], [1.0, 0.0, 0.0]];
    let mut acc1 = [[0.0; 3]; 1];
    let mut acc2 = [[0.0; 3]; 2];
    let none: [[f64; 3]; 0] = [];
    let mut none_mut: [[f64; 3]; 0] = [];
    let m: [f64; 0] = [];
    let a = &[];
    run("to_jacobi", a, false, || {
        to_jacobi(&m, &none, &none, &mut none_mut, &mut [])
    });
    run("from_jacobi", a, false, || {
        from_jacobi(&mu3, &pos2, &pos2, &mut acc1, &mut acc2)
    });
    run("to_center_of_mass_frame", a, false, || {
        to_center_of_mass_frame(&m, &mut none_mut, &mut [])
    });
    run("to_henon_hm86", a, false, || {
        to_henon_hm86(&mut [], &mut none_mut, &mut [])
    });
    run("leapfrog_kdk", a, false, || {
        leapfrog_kdk(&m, &mut none_mut, &mut [], &mut [], 0.0, 0.1, 1)
    });
    run("leapfrog_dkd", a, false, || {
        leapfrog_dkd(
            &mu3,
            &mut acc2.clone(),
            &mut acc2.clone(),
            &mut acc1.clone(),
            0.0,
            0.1,
            1,
        )
    });
    run("yoshida4", a, false, || {
        yoshida4(&m, &mut none_mut, &mut [], &mut [], 0.0, 0.1, 1)
    });
    run("wisdom_holman", a, false, || {
        wisdom_holman(
            &m,
            &mut none_mut,
            &mut [],
            &mut [],
            &mut [],
            &mut [],
            0.1,
            1,
        )
    });
    run("accelerations_tiled_nhp07", a, false, || {
        accelerations_tiled_nhp07(&m, &none, 0.0, 1, &mut none_mut)
    });
    let mut nodes = [TreeNode::EMPTY; 1];
    let mut order = [0_usize; 1];
    run("accelerations_tree_bh86", a, false, || {
        let work = TreeWork {
            nodes: &mut nodes,
            order: &mut order,
        };
        accelerations_tree_bh86(&mu3, &pos2, 0.0, 0.5, work, &mut acc2)
    });
    run("hybrid_c99", a, false, || {
        let (mut q, mut v, mut close) = ([[0.0; 3]; 1], [[0.0; 3]; 1], [false; 1]);
        let work = HybridWork {
            q: &mut q,
            v: &mut v,
            close: &mut close,
        };
        hybrid_c99(
            &mu3,
            &mut acc2.clone(),
            &mut acc2.clone(),
            &[0.5],
            work,
            0.1,
            1,
            1,
        )
    });
}
