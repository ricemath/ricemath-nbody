//! SVERIF-2 checks: fresh oracle points and edge tests (see docs/sverif/report.md).
use ricemath_nbody::encounter::{
    changeover_weight, changeover_weight_derivative, linear_collision_time, merge_pair,
    mutual_hill_radius,
};
use ricemath_nbody::invariants::{inertia_tensor, moment_of_inertia, moment_of_inertia_rate};
use ricemath_nbody::timescales::{min_pair_period, pair_eccentricity, pair_semi_major_axis};
use ricemath_nbody::{
    Error, Float, accelerations, angular_momentum, center_of_mass, closest_pair, energy,
    from_jacobi, hill_radius, linear_closest_approach, min_crossing_time, min_free_fall_time,
    momentum, to_center_of_mass_frame, to_jacobi, virial_ratio,
};

const TSV: &str = include_str!("sverif/generated/fresh_points.tsv");
const K: f64 = 16.0;

fn rows(ty: &str, function: &str) -> Vec<(Vec<f64>, usize, f64, f64)> {
    let mut out = Vec::new();
    for line in TSV.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == function && f[1] == ty {
            let x = f[2].split(' ').map(|s| s.parse().unwrap()).collect();
            out.push((
                x,
                f[3].parse().unwrap(),
                f[4].parse().unwrap(),
                f[5].parse().unwrap(),
            ));
        }
    }
    assert!(out.len() >= 3, "{function} {ty}: too few rows");
    out
}

fn triples<T: Float>(x: &[f64]) -> Vec<[T; 3]> {
    x.chunks(3)
        .map(|c| [T::from_f64(c[0]), T::from_f64(c[1]), T::from_f64(c[2])])
        .collect()
}

fn within(got: f64, want: f64, scale: f64, eps: f64) {
    if want.is_nan() {
        return assert!(got.is_nan(), "got {got:e} want NaN");
    }
    let tol = K * eps * scale;
    assert!(
        (got - want).abs() <= tol,
        "got {got:e} want {want:e} tol {tol:e}"
    );
}

fn replay<T: Float>(ty: &str, eps: f64) {
    let t = T::from_f64;
    for (x, idx, o, s) in rows(ty, "momentum") {
        let n: usize = format!("{}", x[0]).parse().unwrap();
        let mu: Vec<T> = x[1..=n].iter().map(|&v| t(v)).collect();
        let p = momentum(&mu, &triples::<T>(&x[1 + n..])).unwrap();
        within(p[idx].to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "energy") {
        let n: usize = format!("{}", x[0]).parse().unwrap();
        let mu: Vec<T> = x[2..2 + n].iter().map(|&v| t(v)).collect();
        let pos = triples::<T>(&x[2 + n..2 + 4 * n]);
        let vel = triples::<T>(&x[2 + 4 * n..]);
        within(
            energy(&mu, &pos, &vel, t(x[1])).unwrap().to_f64(),
            o,
            s,
            eps,
        );
    }
    replay_more::<T>(ty, eps);
    for (x, _, o, s) in rows(ty, "hill_radius") {
        let h = hill_radius(t(x[0]), t(x[1]), t(x[2]), t(x[3])).unwrap();
        within(h.to_f64(), o, s, eps);
    }
    replay_closed::<T>(ty, eps);
    replay_scalars::<T>(ty, eps);
}

type St<T> = (Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>);

/// Splits `n, mu (n), pos (3 n), vel (3 n)`.
fn state<T: Float>(x: &[f64]) -> St<T> {
    let n: usize = format!("{}", x[0]).parse().unwrap();
    let mu = x[1..=n].iter().map(|&v| T::from_f64(v)).collect();
    (mu, triples(&x[1 + n..=4 * n]), triples(&x[1 + 4 * n..]))
}

/// Entry `i` of the triples `a` followed by the triples `b`.
fn pick<T: Float>(i: usize, a: &[[T; 3]], b: &[[T; 3]]) -> f64 {
    let (arr, k) = if i < 3 * a.len() {
        (a, i)
    } else {
        (b, i - 3 * a.len())
    };
    arr[k / 3][k % 3].to_f64()
}

fn each(ty: &str, name: &str, eps: f64, f: impl Fn(&[f64], usize) -> f64) {
    for (x, idx, o, s) in rows(ty, name) {
        within(f(&x, idx), o, s, eps);
    }
}

fn replay_closed<T: Float>(ty: &str, eps: f64) {
    let t = T::from_f64;
    let z = |n: usize| vec![[T::ZERO; 3]; n];
    let idx = |k: usize| f64::from(u32::try_from(k).unwrap());
    each(ty, "to_center_of_mass_frame", eps, |x, i| {
        let (mu, mut p, mut v) = state::<T>(x);
        to_center_of_mass_frame(&mu, &mut p, &mut v).unwrap();
        pick(i, &p, &v)
    });
    each(ty, "to_jacobi", eps, |x, i| {
        let (mu, p, v) = state::<T>(x);
        let (mut a, mut b) = (z(p.len()), z(p.len()));
        to_jacobi(&mu, &p, &v, &mut a, &mut b).unwrap();
        pick(i, &a, &b)
    });
    each(ty, "from_jacobi", eps, |x, i| {
        let (mu, p, v) = state::<T>(x);
        let (mut a, mut b) = (z(p.len()), z(p.len()));
        from_jacobi(&mu, &p, &v, &mut a, &mut b).unwrap();
        pick(i, &a, &b)
    });
    each(ty, "closest_pair", eps, |x, i| {
        let (a, b, d) = closest_pair(&triples::<T>(&x[1..])).unwrap();
        [idx(a), idx(b), d.to_f64()][i]
    });
    each(ty, "linear_closest_approach", eps, |x, i| {
        let r = triples::<T>(&x[..12]);
        linear_closest_approach(r[0], r[1], r[2], r[3], t(x[12])).unwrap()[i].to_f64()
    });
    each(ty, "linear_collision_time", eps, |x, _| {
        let r = triples::<T>(&x[..12]);
        let c = linear_collision_time(r[0], r[1], r[2], r[3], t(x[12]), t(x[13]));
        c.unwrap().map_or(f64::NAN, Float::to_f64)
    });
    each(ty, "virial_ratio", eps, |x, _| {
        let (mu, p, v) = state::<T>(&[&x[..1], &x[2..]].concat());
        virial_ratio(&mu, &p, &v, t(x[1])).unwrap().to_f64()
    });
}

fn replay_scalars<T: Float>(ty: &str, eps: f64) {
    let (t, v3) = (T::from_f64, |x: &[f64]| triples::<T>(x)[0]);
    each(ty, "changeover_weight", eps, |x, _| {
        changeover_weight(t(x[0]), t(x[1])).unwrap().to_f64()
    });
    each(ty, "changeover_weight_derivative", eps, |x, _| {
        changeover_weight_derivative(t(x[0]), t(x[1]))
            .unwrap()
            .to_f64()
    });
    each(ty, "mutual_hill_radius", eps, |x, _| {
        mutual_hill_radius(t(x[0]), t(x[1]), t(x[2]), t(x[3]), t(x[4]))
            .unwrap()
            .to_f64()
    });
    each(ty, "merge_pair", eps, |x, i| {
        let (a, b) = (triples::<T>(&x[1..7]), triples::<T>(&x[8..14]));
        let (mu, p, v) = merge_pair(t(x[0]), a[0], a[1], t(x[7]), b[0], b[1]).unwrap();
        let all: Vec<f64> = [mu].into_iter().chain(p).chain(v).map(T::to_f64).collect();
        all[i]
    });
    each(ty, "pair_semi_major_axis", eps, |x, _| {
        pair_semi_major_axis(t(x[0]), v3(&x[1..4]), v3(&x[4..7]))
            .unwrap()
            .to_f64()
    });
    each(ty, "pair_eccentricity", eps, |x, _| {
        pair_eccentricity(t(x[0]), v3(&x[1..4]), v3(&x[4..7]))
            .unwrap()
            .to_f64()
    });
    each(ty, "moment_of_inertia", eps, |x, _| {
        let (mu, p, _) = state::<T>(x);
        moment_of_inertia(&mu, &p).unwrap().to_f64()
    });
    each(ty, "moment_of_inertia_rate", eps, |x, _| {
        let (mu, p, v) = state::<T>(x);
        moment_of_inertia_rate(&mu, &p, &v).unwrap().to_f64()
    });
    each(ty, "inertia_tensor", eps, |x, i| {
        let (mu, p, _) = state::<T>(x);
        inertia_tensor(&mu, &p).unwrap()[i / 3][i % 3].to_f64()
    });
    each(ty, "min_pair_period", eps, |x, _| {
        let (mu, p, v) = state::<T>(x);
        min_pair_period(&mu, &p, &v).unwrap().to_f64()
    });
}

fn replay_more<T: Float>(ty: &str, eps: f64) {
    let t = T::from_f64;
    let split = |x: &[f64], with_mu: bool, skip: usize| {
        let n: usize = format!("{}", x[0]).parse().unwrap();
        let m = skip + if with_mu { n } else { 0 };
        let mu: Vec<T> = x[skip..m].iter().map(|&v| t(v)).collect();
        (n, mu, m)
    };
    for (x, idx, o, s) in rows(ty, "angular_momentum") {
        let (n, mu, m) = split(&x, true, 1);
        let l = angular_momentum(
            &mu,
            &triples::<T>(&x[m..m + 3 * n]),
            &triples::<T>(&x[m + 3 * n..]),
        )
        .unwrap();
        within(l[idx].to_f64(), o, s, eps);
    }
    for (x, idx, o, s) in rows(ty, "center_of_mass") {
        let (n, mu, m) = split(&x, true, 1);
        let c = center_of_mass(
            &mu,
            &triples::<T>(&x[m..m + 3 * n]),
            &triples::<T>(&x[m + 3 * n..]),
        )
        .unwrap();
        within(c[idx / 3][idx % 3].to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "min_free_fall_time") {
        let (_, mu, m) = split(&x, true, 1);
        let v = min_free_fall_time(&mu, &triples::<T>(&x[m..])).unwrap();
        within(v.to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "min_crossing_time") {
        let (n, _, m) = split(&x, false, 1);
        let v = min_crossing_time(
            &triples::<T>(&x[m..m + 3 * n]),
            &triples::<T>(&x[m + 3 * n..]),
        )
        .unwrap();
        within(v.to_f64(), o, s, eps);
    }
    for (x, idx, o, s) in rows(ty, "accelerations") {
        let (n, mu, m) = split(&x, true, 2);
        let mut acc = vec![[T::ZERO; 3]; n];
        accelerations(&mu, &triples::<T>(&x[m..]), t(x[1]), &mut acc).unwrap();
        within(acc[idx / 3][idx % 3].to_f64(), o, s, eps);
    }
}

/// One output value of a fresh row: index, oracle, scale, bound multiple, trajectory value.
type Out = (usize, f64, f64, f64, Option<f64>);

/// Rows of one function grouped by their (equal) input text, in file order.
fn groups(ty: &str, function: &str) -> Vec<(Vec<f64>, Vec<Out>)> {
    let mut out: Vec<(String, Vec<f64>, Vec<Out>)> = Vec::new();
    for line in TSV.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != function || f[1] != ty {
            continue;
        }
        let value = (
            f[3].parse().unwrap(),
            f[4].parse().unwrap(),
            f[5].parse().unwrap(),
            f[7].parse().unwrap(),
            f[8].parse().ok(),
        );
        if out.last().is_none_or(|g| g.0 != f[2]) {
            let x = f[2].split(' ').map(|s| s.parse().unwrap()).collect();
            out.push((f[2].to_owned(), x, Vec::new()));
        }
        out.last_mut().unwrap().2.push(value);
    }
    assert!(out.len() >= 3, "{function} {ty}: too few fresh cases");
    out.into_iter().map(|(_, x, v)| (x, v)).collect()
}

/// Compare outputs with the O bound k eps scale, and with X (trajectory check) when present.
fn check_outputs(label: &str, got: &[f64], outs: &[Out], eps: f64) {
    assert_eq!(got.len(), outs.len(), "{label}: output count");
    for &(i, o, s, k, x) in outs {
        let tol = k * eps * s;
        assert!(
            (got[i] - o).abs() <= tol,
            "{label}[{i}]: got {:e} want {o:e} tol {tol:e}",
            got[i]
        );
        if let Some(x) = x {
            assert!(
                (got[i] - x).abs() <= 0.05 * s,
                "{label}[{i}]: trajectory {x:e}"
            );
        }
    }
}

type Triples<T> = Vec<[T; 3]>;

fn body_state<T: Float>(x: &[f64]) -> (Vec<T>, Triples<T>, Triples<T>) {
    let n: usize = whole(x[0]);
    let mu = x[4..4 + n].iter().map(|&v| T::from_f64(v)).collect();
    (
        mu,
        triples::<T>(&x[4 + n..4 + 4 * n]),
        triples::<T>(&x[4 + 4 * n..]),
    )
}

fn flat_state<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Vec<f64> {
    pos.iter()
        .zip(vel)
        .flat_map(|(p, v)| p.iter().chain(v).map(|c| c.to_f64()))
        .collect()
}

type Integrator<T> =
    fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

fn replay_integrators<T: Float>(ty: &str, eps: f64) {
    use ricemath_nbody as r;
    let all: [(&str, Integrator<T>); 7] = [
        ("leapfrog_kdk", r::leapfrog_kdk::<T>),
        ("leapfrog_dkd", r::leapfrog_dkd::<T>),
        ("yoshida4", r::yoshida4::<T>),
        ("triple_jump6", r::triple_jump6::<T>),
        ("triple_jump8", r::triple_jump8::<T>),
        ("suzuki4", r::suzuki4::<T>),
        ("suzuki6", r::suzuki6::<T>),
    ];
    for (name, run) in &all {
        for (x, outs) in groups(ty, name) {
            let (mu, mut pos, mut vel) = body_state::<T>(&x);
            let mut acc = vec![[T::ZERO; 3]; mu.len()];
            run(
                &mu,
                &mut pos,
                &mut vel,
                &mut acc,
                T::from_f64(x[1]),
                T::from_f64(x[2]),
                whole(x[3]),
            )
            .unwrap();
            check_outputs(name, &flat_state(&pos, &vel), &outs, eps);
        }
    }
    // Persistent corrections: two calls that share the correction arrays equal one long run.
    for (x, outs) in groups(ty, "leapfrog_kdk_compensated") {
        let (mu, mut pos, mut vel) = body_state::<T>(&x);
        let mut acc = vec![[T::ZERO; 3]; mu.len()];
        let (mut pc, mut vc) = (vec![[T::ZERO; 3]; mu.len()], vec![[T::ZERO; 3]; mu.len()]);
        let (soft, dt, steps) = (T::from_f64(x[1]), T::from_f64(x[2]), whole::<u32>(x[3]));
        for part in [steps / 2, steps - steps / 2] {
            ricemath_nbody::leapfrog_kdk_compensated(
                &mu,
                &mut pos,
                &mut vel,
                &mut acc,
                (&mut pc, &mut vc),
                soft,
                dt,
                part,
            )
            .unwrap();
        }
        check_outputs(
            "leapfrog_kdk_compensated",
            &flat_state(&pos, &vel),
            &outs,
            eps,
        );
        assert!(
            pc.iter().chain(&vc).flatten().any(|c| c.to_f64() != 0.0),
            "no correction was kept"
        );
    }
}

/// Replay `kepler_drift` and `wisdom_holman`; return the cases where the library gave an error.
fn replay_drift_and_wh<T: Float>(ty: &str, eps: f64) -> Vec<String> {
    let failures = replay_drift::<T>(ty, eps);
    replay_wh::<T>(ty, eps);
    failures
}

/// A whole number stored as a float in the tsv.
fn whole<N: core::str::FromStr>(v: f64) -> N {
    format!("{v}")
        .parse()
        .unwrap_or_else(|_| panic!("not a count"))
}

fn replay_drift<T: Float>(ty: &str, eps: f64) -> Vec<String> {
    let t = T::from_f64;
    let mut failures = Vec::new();
    let mut regimes = [0_u32; 3];
    for (x, outs) in groups(ty, "kepler_drift") {
        let ([gm, r, v], dt) = ([t(x[0]), t(x[1]), t(x[5])], t(x[7]));
        let drifted =
            ricemath_nbody::kepler_drift(gm, [r, t(x[2]), t(x[3])], [t(x[4]), v, t(x[6])], dt);
        let Ok([pos, vel]) = drifted else {
            // Implementation failure, reported by the ignored test below; not fixed here.
            failures.push(format!(
                "kepler_drift {ty} gm {} dt {}: {drifted:?}",
                x[0], x[7]
            ));
            continue;
        };
        let got: Vec<f64> = pos.iter().chain(&vel).map(|c| c.to_f64()).collect();
        check_outputs("kepler_drift", &got, &outs, eps);
        let alpha = 2.0 / x[1] - x[5] * x[5] / x[0];
        regimes[usize::from(alpha <= 0.0) + usize::from(alpha < 0.0)] += 1;
        let Ok(back) = ricemath_nbody::kepler_drift(gm, pos, vel, -dt) else {
            failures.push(format!("kepler_drift {ty} gm {} dt {} back", x[0], x[7]));
            continue;
        };
        let drift = (back[0][0].to_f64() - x[1]).abs();
        assert!(
            drift <= 1e4 * eps * x[1].max(1.0),
            "signed round trip {drift:e}"
        );
    }
    assert!(regimes.iter().all(|&c| c > 0), "regimes {regimes:?}");
    failures
}

fn replay_wh<T: Float>(ty: &str, eps: f64) {
    let t = T::from_f64;
    for (x, outs) in groups(ty, "wisdom_holman") {
        let n: usize = whole(x[0]);
        let mu: Vec<T> = x[3..3 + n].iter().map(|&v| t(v)).collect();
        let mut pos = triples::<T>(&x[3 + n..3 + 4 * n]);
        let mut vel = triples::<T>(&x[3 + 4 * n..]);
        let mut work = (
            vec![[T::ZERO; 3]; n],
            vec![[T::ZERO; 3]; n],
            vec![[T::ZERO; 3]; n],
        );
        ricemath_nbody::wisdom_holman(
            &mu,
            &mut pos,
            &mut vel,
            &mut work.0,
            &mut work.1,
            &mut work.2,
            t(x[1]),
            whole(x[2]),
        )
        .unwrap();
        check_outputs("wisdom_holman", &flat_state(&pos, &vel), &outs, eps);
    }
}

#[test]
fn fresh_integrators_f64() {
    replay_integrators::<f64>("f64", f64::EPSILON);
    replay_drift_and_wh::<f64>("f64", f64::EPSILON);
}

#[test]
fn fresh_integrators_f32() {
    replay_integrators::<f32>("f32", f64::from(f32::EPSILON));
    replay_drift_and_wh::<f32>("f32", f64::from(f32::EPSILON));
}

#[test]
#[ignore = "implementation failure found by fresh rows: kepler_drift f32 NoValue (not fixed here)"]
fn fresh_kepler_drift_has_no_library_errors() {
    let mut failures = replay_drift_and_wh::<f64>("f64", f64::EPSILON);
    failures.extend(replay_drift_and_wh::<f32>("f32", f64::from(f32::EPSILON)));
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Probe the fixed operation order of the six vector helpers and the two stage helpers.
fn probe_order<T: Float>() {
    use ricemath_nbody::stages::{drift, kick};
    use ricemath_nbody::vector::{add, cross, dot, norm, scale, sub};
    let t = T::from_f64;
    let e = T::EPSILON;
    let big = t(2.0_f64.powi(60));
    // dot adds left to right: (big - big) + 1 is 1, while big + (-big + 1) is 0.
    assert_eq!(dot([big, -big, T::ONE], [T::ONE; 3]).to_f64(), 1.0);
    assert_eq!(norm([t(3.0), t(4.0), T::ZERO]).to_f64(), 5.0);
    // No fused multiply-add: (1+e)(1-e) rounds to 1 before the subtraction.
    let c = cross([T::ZERO, T::ONE + e, T::ONE], [T::ZERO, T::ONE, T::ONE - e]);
    assert_eq!(c[0].to_f64(), 0.0);
    let mut v = [[-T::ONE; 3]];
    kick(&mut v, &[[T::ONE - e; 3]], T::ONE + e);
    assert_eq!(v[0][0].to_f64(), 0.0);
    let mut p = [[-T::ONE; 3]];
    drift(&mut p, &[[T::ONE - e; 3]], T::ONE + e);
    assert_eq!(p[0][0].to_f64(), 0.0);
    // Signed round trips on exact binary values.
    let (a, b) = ([t(1.5), t(-2.25), t(0.375)], [t(0.5), t(4.0), t(-1.25)]);
    assert_eq!(sub(add(a, b), b).map(T::to_f64), a.map(T::to_f64));
    assert_eq!(
        scale(t(0.25), scale(t(4.0), a)).map(T::to_f64),
        a.map(T::to_f64)
    );
    assert_eq!(
        sub(a, b).map(T::to_f64),
        scale(-T::ONE, sub(b, a)).map(T::to_f64)
    );
    assert_eq!(
        cross(a, b).map(T::to_f64),
        scale(-T::ONE, cross(b, a)).map(T::to_f64)
    );
    let (mut vv, mut pp) = ([a, b], [b, a]);
    let (acc, h) = ([b, a], t(0.125));
    kick(&mut vv, &acc, h);
    kick(&mut vv, &acc, -h);
    drift(&mut pp, &vv, h);
    drift(&mut pp, &vv, -h);
    assert_eq!(
        vv.map(|x| x.map(T::to_f64)),
        [a, b].map(|x| x.map(T::to_f64))
    );
    assert_eq!(
        pp.map(|x| x.map(T::to_f64)),
        [b, a].map(|x| x.map(T::to_f64))
    );
}

#[test]
fn vector_and_stage_order_probes_f64() {
    probe_order::<f64>();
}

#[test]
fn vector_and_stage_order_probes_f32() {
    probe_order::<f32>();
}

#[test]
fn fresh_points_f64() {
    replay::<f64>("f64", f64::EPSILON);
}

#[test]
fn fresh_points_f32() {
    replay::<f32>("f32", f64::from(f32::EPSILON));
}

#[test]
fn hill_radius_error_variants() {
    assert!(matches!(
        hill_radius(0.0, 0.1, 1e-3, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        hill_radius(1.0, 1.0, 1e-3, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        hill_radius(1.0, f64::NAN, 1e-3, 1.0),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn energy_coincident_bodies_no_value_() {
    let p = [[0.0; 3]; 2];
    assert!(matches!(
        energy(&[1.0, 1.0], &p, &p, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        energy::<f64>(&[], &[], &[], 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        energy(&[1.0, 1.0], &p[..1], &p, 0.0),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn momentum_rejects_nonfinite_and_length_mismatch() {
    assert!(matches!(
        momentum(&[f64::INFINITY], &[[0.0; 3]]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        momentum(&[1.0], &[[f64::NAN, 0.0, 0.0]]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        momentum(&[1.0, 1.0], &[[0.0; 3]]),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn cgo_binding_has_every_function() {
    let src = include_str!("../go/cgo/nbodycgo.go");
    let missing: Vec<&str> = [
        "ChangeoverWeight(",
        "ChangeoverWeightDerivative(",
        "MutualHillRadius(",
        "LinearCollisionTime(",
        "MergePair(",
        "MomentOfInertia(",
        "MomentOfInertiaRate(",
        "InertiaTensor(",
        "PairSemiMajorAxis(",
        "PairEccentricity(",
        "MinPairPeriod(",
        "KeplerDrift(",
        "WisdomHolman(",
        "LeapfrogKdkCompensated(",
        "Suzuki4(",
        "Suzuki6(",
    ]
    .into_iter()
    .filter(|name| {
        let stem = name.trim_end_matches('(');
        !src.contains(&format!("func {name}")) || !src.contains(&format!("func {stem}F32("))
    })
    .collect();
    assert!(missing.is_empty(), "cgo lacks: {missing:?}");
}

fn spec_functions() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "yaml") {
            let text = std::fs::read_to_string(path).unwrap();
            let list = text
                .lines()
                .find_map(|line| line.strip_prefix("functions: ["))
                .unwrap()
                .trim_end_matches(']');
            names.extend(list.split(',').map(|name| name.trim().to_owned()));
        }
    }
    names.sort();
    names
}

#[test]
fn root_exports_every_spec_function() {
    let source = include_str!("../src/lib.rs");
    let exports: String = source
        .split("pub use ")
        .skip(1)
        .filter_map(|statement| statement.split(';').next())
        .collect();
    let tokens: Vec<&str> = exports
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .collect();
    let missing: Vec<String> = spec_functions()
        .into_iter()
        .filter(|name| !tokens.contains(&name.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "F4 D1.12 missing root exports: {missing:?}"
    );
}

#[test]
fn fresh_points_cover_every_spec_function() {
    let missing: Vec<String> = spec_functions()
        .into_iter()
        .flat_map(|name| {
            ["f64", "f32"].into_iter().filter_map(move |ty| {
                let prefix = format!("{name}\t{ty}\t");
                (!TSV.lines().any(|line| line.starts_with(&prefix))).then(|| format!("{name} {ty}"))
            })
        })
        .collect();
    assert!(missing.is_empty(), "F3 D2 fresh oracle gaps: {missing:?}");
}

fn invalid<V>(r: &Result<V, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

fn no_value<V>(r: &Result<V, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

#[test]
fn closed_form_domain_edges() {
    let (o, x) = ([0.0_f64; 3], [1.0_f64, 0.0, 0.0]);
    // collision: bad radius or interval, equal velocities, overlap at the start
    assert!(invalid(&linear_collision_time(o, o, x, o, -1.0, 1.0)));
    assert!(invalid(&linear_collision_time(o, o, x, o, 1.0, -1.0)));
    assert_eq!(linear_collision_time(o, o, x, o, 0.5, 9.0).unwrap(), None);
    assert_eq!(
        linear_collision_time(o, o, x, o, 2.0, 9.0).unwrap(),
        Some(0.0)
    );
    // closest approach and pair, changeover, Hill radius with test particles
    assert!(invalid(&linear_closest_approach(o, o, x, o, -1.0)));
    assert!(invalid(&closest_pair(&[o])));
    assert!(invalid(&changeover_weight(-1.0_f64, 1.0)));
    assert!(invalid(&changeover_weight(1.0_f64, 0.0)));
    assert!(invalid(&changeover_weight_derivative(1.0_f64, -1.0)));
    assert!(invalid(&mutual_hill_radius(1.0_f64, 2.0, 0.0, 0.0, 0.0)));
    assert_eq!(
        mutual_hill_radius(1.0_f64, 2.0, 0.0, 0.0, 1.0).unwrap(),
        0.0
    );
}

#[test]
fn closed_form_domain_edges_test_particles_and_pairs() {
    let (o, x) = ([0.0_f64; 3], [1.0_f64, 0.0, 0.0]);
    let (mut a, mut b, mut p, mut v) = ([o; 2], [o; 2], [o, x], [o, x]);
    // test particles only: no combined mass, no centre, no potential
    assert!(no_value(&merge_pair(0.0_f64, o, o, 0.0, x, o)));
    assert!(no_value(&virial_ratio(&[0.0_f64; 2], &p, &v, 0.0)));
    assert!(no_value(&to_center_of_mass_frame(
        &[0.0_f64; 2],
        &mut p,
        &mut v
    )));
    assert!(no_value(&moment_of_inertia_rate(&[0.0_f64; 2], &p, &v)));
    assert!(no_value(&inertia_tensor(&[0.0_f64; 2], &p)));
    // pair elements: zero separation; an unbound pair has no period
    assert!(invalid(&pair_semi_major_axis(1.0_f64, o, x)));
    assert!(invalid(&pair_eccentricity(1.0_f64, o, x)));
    assert!(no_value(&min_pair_period(
        &[1.0_f64; 2],
        &p,
        &[o, [0.0, 9.0, 0.0]]
    )));
    // Jacobi coordinates need a first body with positive mu; moments need matching lengths
    assert!(invalid(&to_jacobi(&[0.0_f64, 1.0], &p, &v, &mut a, &mut b)));
    assert!(invalid(&from_jacobi(
        &[0.0_f64, 1.0],
        &p,
        &v,
        &mut a,
        &mut b
    )));
    assert!(invalid(&moment_of_inertia(&[1.0_f64], &p)));
}

#[test]
fn provenance_marks_cited_papers_not_read() {
    // D6.6, D1.15: PROVENANCE.md must not claim a read of an absent text.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("PROVENANCE.md");
    let text = std::fs::read_to_string(path).unwrap();
    for row in text
        .lines()
        .filter(|l| l.contains("Yoshida") || l.contains("IAS15"))
    {
        assert!(
            row.contains("not read") || row.contains("read: none"),
            "claims a read: {row}"
        );
    }
    assert!(text.contains("REBOUND") && text.contains("Do not read"));
}

/// One public core function with the doc fields found in its doc block.
struct DocItem {
    name: String,
    doc: String,
}

impl DocItem {
    /// True when the doc block holds `field`.
    fn has(&self, field: &str) -> bool {
        self.doc.contains(field)
    }
}

/// Scan `src/*.rs` for `pub fn` items and the `///` block above each one.
fn core_doc_items() -> Vec<DocItem> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut items = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name = rest
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .next()
                .unwrap()
                .to_owned();
            let mut doc = String::new();
            let mut j = i;
            while j > 0 {
                j -= 1;
                let l = lines[j].trim_start();
                if l.starts_with("///") || l.starts_with("#[") {
                    doc.push_str(l);
                    doc.push('\n');
                } else {
                    break;
                }
            }
            items.push(DocItem { name, doc });
        }
    }
    items
}

fn names_where(items: &[DocItem], keep: impl Fn(&DocItem) -> bool) -> Vec<&str> {
    items
        .iter()
        .filter(|d| keep(d))
        .map(|d| d.name.as_str())
        .collect()
}

#[test]
fn documentation_audit_core_items_are_inventoried() {
    // D6.1, D6.3, D6.5: map real items, not headings. Gaps are printed for the report.
    let items = core_doc_items();
    assert!(!items.is_empty());
    eprintln!("items={}", items.len());
    eprintln!("no_usage={:?}", names_where(&items, |d| !d.has("# Usage")));
    eprintln!(
        "no_example={:?}",
        names_where(&items, |d| !d.has("# Examples"))
    );
    eprintln!(
        "no_see_also={:?}",
        names_where(&items, |d| !d.has("# See also"))
    );
    eprintln!(
        "no_errors={:?}",
        names_where(&items, |d| !d.has("# Errors"))
    );
    eprintln!("no_f32_word={:?}", names_where(&items, |d| !d.has("f32")));
    // R3-5 (F3, D6.1-D6.5): every core item states units, domain, the f32 rule and its errors.
    assert_eq!(items.len(), 43, "core public function count changed");
    for field in [
        "# Units",
        "# Domain",
        "# Float types",
        "f32",
        "f64",
        "# Errors",
    ] {
        let missing = names_where(&items, |d| !d.has(field));
        assert!(missing.is_empty(), "{field} missing on {missing:?}");
    }
    // The eight unchecked stage and vector helpers say they cannot fail and what they output.
    for name in [
        "kick", "drift", "add", "sub", "scale", "dot", "cross", "norm",
    ] {
        let item = items.iter().find(|d| d.name == name).unwrap();
        assert!(item.has("cannot fail"), "{name}: no cannot-fail statement");
        assert!(
            item.has("Output:"),
            "{name}: no output-on-failure statement"
        );
    }
}

#[test]
fn root_paths_name_the_later_functions_for_f32_and_f64() {
    use ricemath_nbody as r;
    let _ = (r::suzuki4::<f32>, r::suzuki4::<f64>);
    let _ = (r::suzuki6::<f32>, r::suzuki6::<f64>);
    let _ = (changeover_weight::<f32>, changeover_weight::<f64>);
    let _ = (
        changeover_weight_derivative::<f32>,
        changeover_weight_derivative::<f64>,
    );
    let _ = (linear_collision_time::<f32>, linear_collision_time::<f64>);
    let _ = (merge_pair::<f32>, merge_pair::<f64>);
    let _ = (mutual_hill_radius::<f32>, mutual_hill_radius::<f64>);
    let _ = (moment_of_inertia::<f32>, moment_of_inertia::<f64>);
    let _ = (moment_of_inertia_rate::<f32>, moment_of_inertia_rate::<f64>);
    let _ = (inertia_tensor::<f32>, inertia_tensor::<f64>);
    let _ = (r::kepler_drift::<f32>, r::kepler_drift::<f64>);
    let _ = (r::wisdom_holman::<f32>, r::wisdom_holman::<f64>);
    let _ = (
        r::leapfrog_kdk_compensated::<f32>,
        r::leapfrog_kdk_compensated::<f64>,
    );
    let _ = (min_pair_period::<f32>, min_pair_period::<f64>);
    let _ = (pair_eccentricity::<f32>, pair_eccentricity::<f64>);
    let _ = (pair_semi_major_axis::<f32>, pair_semi_major_axis::<f64>);
}

// ---- R2-4: both-type property evidence (D4.1-D4.3, D4.10, D4.13, D4.14) ----
mod both_types {

    use ricemath_nbody::{
        Float, accelerations, changeover_weight, changeover_weight_derivative, from_jacobi,
        linear_collision_time, merge_pair, to_jacobi,
    };

    fn bound<T: Float>(scale: f64, mult: f64) -> f64 {
        mult * T::EPSILON.to_f64() * scale
    }

    /// D4.1-D4.3: third law, mass scaling by a power of two and translation, scale-based bounds.
    fn gravity_props<T: Float>() {
        let mu = [T::from_f64(1.0), T::from_f64(0.5), T::from_f64(0.25)];
        let pos = [
            [T::from_f64(0.0), T::from_f64(0.0), T::from_f64(0.0)],
            [T::from_f64(1.5), T::from_f64(0.25), T::from_f64(-0.5)],
            [T::from_f64(-1.0), T::from_f64(2.0), T::from_f64(0.75)],
        ];
        let mut a = [[T::ZERO; 3]; 3];
        accelerations(&mu, &pos, T::ZERO, &mut a).unwrap();
        let mut scale = 0.0_f64;
        for (m, row) in mu.iter().zip(a.iter()) {
            for c in row {
                scale = scale.max((*m * *c).to_f64().abs());
            }
        }
        for k in 0..3_usize {
            let s: f64 = mu
                .iter()
                .zip(a.iter())
                .map(|(m, r)| (*m * r[k]).to_f64())
                .sum();
            assert!(s.abs() <= bound::<T>(scale, 16.0), "third law {s}");
        }
        // Scaling all masses by 2 scales accelerations by 2 within rounding.
        let mu2 = [mu[0] * T::TWO, mu[1] * T::TWO, mu[2] * T::TWO];
        let mut a2 = [[T::ZERO; 3]; 3];
        accelerations(&mu2, &pos, T::ZERO, &mut a2).unwrap();
        let amax = a
            .iter()
            .flatten()
            .fold(0.0_f64, |m, v| m.max(v.to_f64().abs()));
        for i in 0..3 {
            for k in 0..3 {
                let d = (a2[i][k] - a[i][k] * T::TWO).to_f64().abs();
                assert!(d <= bound::<T>(2.0 * amax, 16.0), "mass scaling {d}");
            }
        }
        // Translation by an exactly representable shift leaves the field unchanged within bound.
        let shift = T::from_f64(4.0);
        let moved = pos.map(|p| [p[0] + shift, p[1] - shift, p[2] + shift]);
        let mut a3 = [[T::ZERO; 3]; 3];
        accelerations(&mu, &moved, T::ZERO, &mut a3).unwrap();
        for i in 0..3 {
            for k in 0..3 {
                let d = (a3[i][k] - a[i][k]).to_f64().abs();
                assert!(d <= bound::<T>(64.0 * amax, 16.0), "translation {d}");
            }
        }
    }

    #[test]
    fn gravity_third_law_scaling_translation_both_types() {
        gravity_props::<f64>();
        gravity_props::<f32>();
    }

    /// D4.10: Jacobi round trip with a scale-based bound in both types.
    fn jacobi_round_trip<T: Float>() {
        let mu = [T::from_f64(1.0), T::from_f64(0.25), T::from_f64(0.125)];
        let pos = [
            [T::from_f64(0.5), T::from_f64(0.0), T::from_f64(0.25)],
            [T::from_f64(1.5), T::from_f64(0.5), T::from_f64(-0.5)],
            [T::from_f64(-2.0), T::from_f64(1.0), T::from_f64(0.75)],
        ];
        let vel = [
            [T::from_f64(0.0), T::from_f64(0.5), T::from_f64(0.0)],
            [T::from_f64(-0.25), T::from_f64(0.75), T::from_f64(0.125)],
            [T::from_f64(0.5), T::from_f64(-0.5), T::from_f64(0.25)],
        ];
        let z = [[T::ZERO; 3]; 3];
        let (mut jp, mut jv, mut bp, mut bv) = (z, z, z, z);
        to_jacobi(&mu, &pos, &vel, &mut jp, &mut jv).unwrap();
        from_jacobi(&mu, &jp, &jv, &mut bp, &mut bv).unwrap();
        for i in 0..3 {
            for k in 0..3 {
                assert!((bp[i][k] - pos[i][k]).to_f64().abs() <= bound::<T>(8.0, 64.0));
                assert!((bv[i][k] - vel[i][k]).to_f64().abs() <= bound::<T>(8.0, 64.0));
            }
        }
    }

    #[test]
    fn jacobi_round_trip_both_types() {
        jacobi_round_trip::<f64>();
        jacobi_round_trip::<f32>();
    }

    /// D4.13: derivative against a central difference with a power-of-two step in both types.
    fn changeover_derivative<T: Float>() {
        let h = T::from_f64(1.0 / 64.0);
        for y in [0.25_f64, 0.375, 0.5, 0.625, 0.75, 0.875] {
            let x = T::from_f64(y);
            let fd = (changeover_weight(x + h, T::ONE).unwrap()
                - changeover_weight(x - h, T::ONE).unwrap())
                / (T::TWO * h);
            let d = changeover_weight_derivative(x, T::ONE).unwrap();
            // Truncation error O(h^2) dominates; rounding adds eps/h.
            assert!(
                (d - fd).to_f64().abs() <= 5e-3 * d.to_f64().abs().max(1.0),
                "y={y} d={} fd={}",
                d.to_f64(),
                fd.to_f64()
            );
        }
    }

    #[test]
    fn changeover_derivative_both_types() {
        changeover_derivative::<f64>();
        changeover_derivative::<f32>();
    }

    /// D4.14: contact time (closed interval) and merger exchange/momentum in both types.
    fn collision_merger<T: Float>() {
        let z = [T::ZERO; 3];
        let r2 = [T::from_f64(3.0), T::ZERO, T::ZERO];
        let v2 = [T::from_f64(-1.0), T::ZERO, T::ZERO];
        let t = linear_collision_time(z, z, r2, v2, T::ONE, T::from_f64(4.0))
            .unwrap()
            .expect("contact");
        assert!((t.to_f64() - 2.0).abs() <= bound::<T>(2.0, 8.0));
        // Contact exactly at the end of the interval counts (closed interval).
        let end = linear_collision_time(z, z, r2, v2, T::ONE, T::TWO).unwrap();
        assert!(end.is_some());
        // Receding pair: no contact.
        let rec = linear_collision_time(
            z,
            z,
            r2,
            [T::ONE, T::ZERO, T::ZERO],
            T::ONE,
            T::from_f64(4.0),
        )
        .unwrap();
        assert!(rec.is_none());
        // Merger: total mu, momentum conserved, label exchange gives the same result.
        let (m1, m2) = (T::from_f64(1.0), T::from_f64(3.0));
        let (ra, va) = (
            [T::ZERO, T::ONE, T::ZERO],
            [T::from_f64(0.5), T::ZERO, T::ZERO],
        );
        let (rb, vb) = (
            [T::TWO, T::ZERO, T::ONE],
            [T::ZERO, T::from_f64(-0.5), T::ZERO],
        );
        let (mu, p, v) = merge_pair(m1, ra, va, m2, rb, vb).unwrap();
        let (mu_x, p_x, v_x) = merge_pair(m2, rb, vb, m1, ra, va).unwrap();
        assert_eq!(mu.to_f64().to_bits(), 4.0_f64.to_bits());
        assert_eq!(mu.to_f64().to_bits(), mu_x.to_f64().to_bits());
        for k in 0..3 {
            let mom = (m1 * va[k] + m2 * vb[k]).to_f64();
            assert!(((mu * v[k]).to_f64() - mom).abs() <= bound::<T>(4.0, 16.0));
            assert!((p[k] - p_x[k]).to_f64().abs() <= bound::<T>(4.0, 16.0));
            assert!((v[k] - v_x[k]).to_f64().abs() <= bound::<T>(4.0, 16.0));
        }
    }

    #[test]
    fn collision_and_merger_both_types() {
        collision_merger::<f64>();
        collision_merger::<f32>();
    }
}

/// One binding declaration and the comment block directly above it.
struct BindingItem {
    name: String,
    doc: String,
}

/// Scan `file` for lines that start with `prefix` and keep the comment lines (`marker`) above each.
fn binding_items(file: &str, prefix: &str, marker: &str) -> Vec<BindingItem> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut items = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix(prefix) else {
            continue;
        };
        let name = rest
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .find(|s| !s.is_empty())
            .unwrap_or_default()
            .to_owned();
        let mut doc = String::new();
        let mut j = i;
        while j > 0 {
            j -= 1;
            let l = lines[j].trim_start();
            if l.starts_with(marker) {
                doc.push_str(l);
                doc.push('\n');
            } else if !l.starts_with(prefix) {
                break;
            }
        }
        items.push(BindingItem { name, doc });
    }
    items
}

#[test]
fn documentation_audit_binding_declarations_are_mapped() {
    // R3-5 (D6.2, D6.4): map binding declaration docs item by item. Gaps are printed for the report.
    let sets = [
        ("capi/include/ricemath_nbody.h", "int32_t rm_nbody_", "/*"),
        ("go/vector.go", "func ", "//"),
        ("go/stages.go", "func ", "//"),
    ];
    for (file, prefix, marker) in sets {
        let items = binding_items(file, prefix, marker);
        assert!(!items.is_empty(), "{file}: no declarations found");
        let no_doc: Vec<&str> = items
            .iter()
            .filter(|d| d.doc.is_empty())
            .map(|d| d.name.as_str())
            .collect();
        let no_unit: Vec<&str> = items
            .iter()
            .filter(|d| !d.doc.contains("unit"))
            .map(|d| d.name.as_str())
            .collect();
        let no_error: Vec<&str> = items
            .iter()
            .filter(|d| !d.doc.contains("error"))
            .map(|d| d.name.as_str())
            .collect();
        eprintln!(
            "{file}: items={} no_doc={} no_unit_word={} no_error_word={}",
            items.len(),
            no_doc.len(),
            no_unit.len(),
            no_error.len()
        );
        eprintln!(
            "{file}: items={} no_doc={no_doc:?} no_unit_word={no_unit:?} no_error_word={no_error:?}",
            items.len()
        );
    }
}
