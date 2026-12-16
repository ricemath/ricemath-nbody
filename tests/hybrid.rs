//! Hybrid integrators against `tests/data/hybrid.tsv` (mpmath RK4, `tools/oracle/gen_hybrid.py`).

use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody::{Error, Float};

const DATA: &str = include_str!("data/hybrid.tsv");

struct Case<T> {
    mu: Vec<T>,
    pos: Vec<[T; 3]>,
    vel: Vec<[T; 3]>,
    want: Vec<[f64; 4]>,
}

fn case<T: Float>() -> Case<T> {
    let mut c = Case {
        mu: Vec::new(),
        pos: Vec::new(),
        vel: Vec::new(),
        want: Vec::new(),
    };
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let x: Vec<f64> = line.split('\t').map(|v| v.parse().unwrap()).collect();
        let t = |i: usize| T::from_f64(x[i]);
        c.mu.push(t(1));
        c.pos.push([t(2), t(3), T::ZERO]);
        c.vel.push([t(4), t(5), T::ZERO]);
        c.want.push([x[6], x[7], x[8], x[9]]);
    }
    c
}

#[derive(Clone, Copy)]
enum Method {
    C99(u32),
    Dll98(u8),
}

/// Integrates to t = 6 and returns the largest coordinate error.
fn error_of<T: Float>(method: Method, steps: u16, r_crit: f64) -> f64 {
    let mut c = case::<T>();
    let n = c.mu.len();
    let rc = vec![T::from_f64(r_crit); n];
    let (mut q, mut v, mut close) = (c.pos.clone(), c.pos.clone(), vec![false; n]);
    let work = HybridWork {
        q: &mut q,
        v: &mut v,
        close: &mut close,
    };
    let dt = T::from_f64(6.0 / f64::from(steps));
    let (p, u, steps) = (&mut c.pos, &mut c.vel, u32::from(steps));
    match method {
        Method::C99(sub) => hybrid_c99(&c.mu, p, u, &rc, work, dt, steps, sub),
        Method::Dll98(levels) => {
            let shells = Shells {
                levels,
                substeps: 3,
                ratio: T::HALF,
            };
            hybrid_dll98(&c.mu, p, u, &rc, work, dt, steps, shells)
        }
    }
    .unwrap();
    let mut worst = 0.0_f64;
    for ((p, u), w) in c.pos.iter().zip(&c.vel).zip(&c.want) {
        for (got, want) in [p[0], p[1], u[0], u[1]].iter().zip(w) {
            worst = worst.max((got.to_f64() - want).abs());
        }
    }
    worst
}

#[test]
fn encounter_matches_reference_and_beats_no_switching() {
    // Given an encounter at 0.02, when each method switches, then it matches the reference.
    let plain = error_of::<f64>(Method::Dll98(0), 60, 0.08);
    let c99 = error_of::<f64>(Method::C99(8), 60, 0.08);
    let dll = error_of::<f64>(Method::Dll98(4), 60, 0.08);
    println!("plain {plain:e} c99 {c99:e} dll {dll:e}");
    // Bounds: the measured second-order errors at dt = 0.1 are about 4e-5.
    assert!(c99 < 5e-5 && 3.0 * c99 < plain, "{c99:e} {plain:e}");
    assert!(dll < 5e-5 && 3.0 * dll < plain, "{dll:e} {plain:e}");
    for method in [Method::C99(8), Method::Dll98(4)] {
        let fine = error_of::<f64>(method, 240, 0.08);
        assert!(fine < 3e-6, "{fine:e}");
    }
}

#[test]
fn error_falls_with_the_step() {
    // Given half the step, when integrated, then the error is at most half.
    for method in [Method::C99(8), Method::Dll98(4)] {
        let coarse = error_of::<f64>(method, 60, 0.08);
        let fine = error_of::<f64>(method, 240, 0.08);
        println!("coarse {coarse:e} fine {fine:e}");
        assert!(fine < coarse / 2.0, "{coarse:e} {fine:e}");
    }
}

#[test]
fn f32_follows_the_reference() {
    for method in [Method::C99(8), Method::Dll98(4)] {
        let e = error_of::<f32>(method, 60, 0.08);
        println!("f32 {e:e}");
        assert!(e < 1e-4, "{e:e}");
    }
}

#[test]
fn bad_arguments_are_rejected_and_zero_steps_keep_the_state() {
    let mu = [1.0_f64, 1e-5];
    let (mut p, mut v) = (
        [[0.0; 3], [1.0, 0.0, 0.0]],
        [[0.0; 3], [0.0, 1.0, 0.0]],
    );
    let start = p;
    let (mut q, mut w, mut close) = (p, v, [false; 2]);
    macro_rules! work {
        () => {
            HybridWork {
                q: &mut q,
                v: &mut w,
                close: &mut close,
            }
        };
    }
    let name = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let rc = [0.1; 2];
    let r = hybrid_c99(&mu, &mut p, &mut v, &[0.0; 2], work!(), 0.1, 1, 8);
    assert_eq!(name(r), "r_crit");
    let r = hybrid_c99(&mu, &mut p, &mut v, &rc, work!(), f64::NAN, 1, 8);
    assert_eq!(name(r), "dt");
    let r = hybrid_c99(&mu, &mut p, &mut v, &rc, work!(), 0.1, 1, 0);
    assert_eq!(name(r), "substeps");
    for (levels, substeps, ratio, want) in [
        (9, 3, 0.5, "levels"),
        (2, 0, 0.5, "substeps"),
        (2, 3, 1.0, "ratio"),
    ] {
        let shells = Shells {
            levels,
            substeps,
            ratio,
        };
        let r = hybrid_dll98(&mu, &mut p, &mut v, &rc, work!(), 0.1, 1, shells);
        assert_eq!(name(r), want);
    }
    hybrid_c99(&mu, &mut p, &mut v, &rc, work!(), 0.1, 0, 8).unwrap();
    assert_eq!(p, start);
}

#[test]
fn negative_time_returns_to_the_start() {
    // Given a forward run, when run back with -dt, then the start state returns closely.
    let mut c = case::<f64>();
    let start = c.pos.clone();
    let rc = [0.08; 3];
    let (mut q, mut v, mut close) = (c.pos.clone(), c.pos.clone(), [false; 3]);
    for dt in [0.1, -0.1] {
        let work = HybridWork {
            q: &mut q,
            v: &mut v,
            close: &mut close,
        };
        hybrid_c99(&c.mu, &mut c.pos, &mut c.vel, &rc, work, dt, 60, 8).unwrap();
    }
    for (a, b) in c.pos.iter().flatten().zip(start.iter().flatten()) {
        assert!((a - b).abs() < 1e-5, "{a} {b}");
    }
}
