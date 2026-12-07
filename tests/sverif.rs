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

/// R3-2 (F3; D3.1-D3.4, D3.6-D3.16, D3.18-D3.20): table-driven boundary and error matrix.
///
/// Every spec function is one row of `cases`. Each argument is a slot: a scalar, a 3-vector, a
/// per-body slice, a per-body triple slice, or an output/scratch triple slice. The matrix
/// replaces one value or one slice length at a time and records each mismatch.
mod boundary_matrix {
    use super::Integrator;
    use ricemath_nbody as r;
    use ricemath_nbody::{Error, Float};

    /// Slot kind: scalar, 3-vector, per-body list, per-body triples, output or scratch triples.
    #[derive(Clone, Copy, PartialEq)]
    enum K {
        S,
        V,
        L,
        T,
        O,
    }

    struct A<T> {
        v: Vec<Vec<T>>,
    }

    impl<T: Float> A<T> {
        fn s(&self, k: usize) -> T {
            self.v[k][0]
        }
        fn v3(&self, k: usize) -> [T; 3] {
            [self.v[k][0], self.v[k][1], self.v[k][2]]
        }
        fn l(&self, k: usize) -> Vec<T> {
            self.v[k].clone()
        }
        fn t(&self, k: usize) -> Vec<[T; 3]> {
            self.v[k].chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
        }
        fn put(&mut self, k: usize, x: &[[T; 3]]) {
            self.v[k] = x.iter().flatten().copied().collect();
        }
        fn bits(&self) -> Vec<Vec<u64>> {
            self.v
                .iter()
                .map(|s| s.iter().map(|x| x.to_f64().to_bits()).collect())
                .collect()
        }
    }

    type Call<T> = fn(&mut A<T>) -> Result<Vec<T>, Error>;
    type Tri<T> = [[T; 3]];
    type JacobiFn<T> = fn(&[T], &Tri<T>, &Tri<T>, &mut Tri<T>, &mut Tri<T>) -> Result<(), Error>;
    type Slot = (&'static str, K, Vec<f64>);

    struct Case<T> {
        name: &'static str,
        slots: Vec<Slot>,
        call: Call<T>,
    }

    fn mu() -> Slot {
        ("mu", K::L, vec![1.0, 1e-3, 2e-3])
    }
    fn pos() -> Slot {
        (
            "pos",
            K::T,
            vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.5],
        )
    }
    fn vel() -> Slot {
        (
            "vel",
            K::T,
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.7, 0.0, 0.1],
        )
    }
    fn out(name: &'static str) -> Slot {
        (name, K::O, vec![0.5; 9])
    }
    fn s(name: &'static str, x: f64) -> Slot {
        (name, K::S, vec![x])
    }
    fn v(name: &'static str, x: [f64; 3]) -> Slot {
        (name, K::V, x.to_vec())
    }
    fn none<T>(r: Result<(), Error>) -> Result<Vec<T>, Error> {
        r.map(|()| Vec::new())
    }

    fn integ<T: Float>(a: &mut A<T>, f: Integrator<T>) -> Result<Vec<T>, Error> {
        let (mu, mut p, mut v, mut acc) = (a.l(0), a.t(1), a.t(2), a.t(3));
        let res = f(&mu, &mut p, &mut v, &mut acc, a.s(4), a.s(5), 2);
        a.put(1, &p);
        a.put(2, &v);
        a.put(3, &acc);
        none(res)
    }

    fn jac<T: Float>(a: &mut A<T>, f: JacobiFn<T>) -> Result<Vec<T>, Error> {
        let (mut op, mut ov) = (a.t(3), a.t(4));
        let res = f(&a.l(0), &a.t(1), &a.t(2), &mut op, &mut ov);
        a.put(3, &op);
        a.put(4, &ov);
        none(res)
    }

    fn sys(extra: &[Slot]) -> Vec<Slot> {
        let mut v = vec![mu(), pos(), vel()];
        v.extend(extra.iter().cloned());
        v
    }

    fn integ_slots() -> Vec<Slot> {
        sys(&[out("acc"), s("softening", 0.01), s("dt", 0.01)])
    }

    fn pair_slots(first: &'static str) -> Vec<Slot> {
        vec![
            s(first, 1.0),
            v("dr", [1.0, 0.0, 0.0]),
            v("dv", [0.0, 1.0, 0.0]),
        ]
    }

    fn line_slots() -> Vec<Slot> {
        vec![
            v("r1", [0.0; 3]),
            v("v1", [0.0; 3]),
            v("r2", [2.0, 1.0, 0.0]),
            v("v2", [-1.0, 0.0, 0.0]),
        ]
    }

    /// One table row for each of the 35 spec functions, in four groups.
    fn cases<T: Float>() -> Vec<Case<T>> {
        let mut all = cases_system::<T>();
        all.extend(cases_encounter::<T>());
        all.extend(cases_timescales::<T>());
        all.extend(cases_integrators::<T>());
        all
    }

    fn cases_system<T: Float>() -> Vec<Case<T>> {
        let c = |name, slots, call: Call<T>| Case { name, slots, call };
        vec![
            c(
                "accelerations",
                vec![mu(), pos(), s("softening", 0.01), out("acc")],
                |a| {
                    let mut acc = a.t(3);
                    let res = r::accelerations(&a.l(0), &a.t(1), a.s(2), &mut acc);
                    a.put(3, &acc);
                    none(res)
                },
            ),
            c("energy", sys(&[s("softening", 0.01)]), |a| {
                r::energy(&a.l(0), &a.t(1), &a.t(2), a.s(3)).map(|e| vec![e])
            }),
            c("momentum", vec![mu(), vel()], |a| {
                r::momentum(&a.l(0), &a.t(1)).map(|p| p.to_vec())
            }),
            c("angular_momentum", sys(&[]), |a| {
                r::angular_momentum(&a.l(0), &a.t(1), &a.t(2)).map(|p| p.to_vec())
            }),
            c("center_of_mass", sys(&[]), |a| {
                r::center_of_mass(&a.l(0), &a.t(1), &a.t(2))
                    .map(|p| p.iter().flatten().copied().collect())
            }),
            c("to_center_of_mass_frame", sys(&[]), |a| {
                let (mut p, mut v) = (a.t(1), a.t(2));
                let res = r::to_center_of_mass_frame(&a.l(0), &mut p, &mut v);
                a.put(1, &p);
                a.put(2, &v);
                none(res)
            }),
            c("moment_of_inertia", vec![mu(), pos()], |a| {
                r::invariants::moment_of_inertia(&a.l(0), &a.t(1)).map(|x| vec![x])
            }),
            c("moment_of_inertia_rate", sys(&[]), |a| {
                r::invariants::moment_of_inertia_rate(&a.l(0), &a.t(1), &a.t(2)).map(|x| vec![x])
            }),
            c("inertia_tensor", vec![mu(), pos()], |a| {
                r::invariants::inertia_tensor(&a.l(0), &a.t(1))
                    .map(|m| m.iter().flatten().copied().collect())
            }),
            c("to_jacobi", sys(&[out("out_pos"), out("out_vel")]), |a| {
                jac(a, r::to_jacobi::<T>)
            }),
            c("from_jacobi", sys(&[out("out_pos"), out("out_vel")]), |a| {
                jac(a, r::from_jacobi::<T>)
            }),
        ]
    }

    fn cases_encounter<T: Float>() -> Vec<Case<T>> {
        let c = |name, slots, call: Call<T>| Case { name, slots, call };
        let mut lc = line_slots();
        lc.push(s("dt", 4.0));
        let mut lt = line_slots();
        lt.extend([s("radius_sum", 0.5), s("dt", 4.0)]);
        vec![
            c("closest_pair", vec![pos()], |a| {
                r::closest_pair(&a.t(0)).map(|(_, _, d)| vec![d])
            }),
            c("linear_closest_approach", lc, |a| {
                r::linear_closest_approach(a.v3(0), a.v3(1), a.v3(2), a.v3(3), a.s(4))
                    .map(|x| x.to_vec())
            }),
            c("linear_collision_time", lt, |a| {
                r::encounter::linear_collision_time(
                    a.v3(0),
                    a.v3(1),
                    a.v3(2),
                    a.v3(3),
                    a.s(4),
                    a.s(5),
                )
                .map(|x| x.into_iter().collect())
            }),
            c(
                "merge_pair",
                vec![
                    s("mu1", 1.0),
                    v("r1", [0.0; 3]),
                    v("v1", [0.0, 1.0, 0.0]),
                    s("mu2", 0.5),
                    v("r2", [1.0, 0.0, 0.0]),
                    v("v2", [0.0, -1.0, 0.0]),
                ],
                |a| {
                    r::encounter::merge_pair(a.s(0), a.v3(1), a.v3(2), a.s(3), a.v3(4), a.v3(5))
                        .map(|(m, p, v)| [vec![m], p.to_vec(), v.to_vec()].concat())
                },
            ),
            c(
                "changeover_weight",
                vec![s("r", 0.5), s("r_crit", 1.0)],
                |a| r::encounter::changeover_weight(a.s(0), a.s(1)).map(|x| vec![x]),
            ),
            c(
                "changeover_weight_derivative",
                vec![s("r", 0.5), s("r_crit", 1.0)],
                |a| r::encounter::changeover_weight_derivative(a.s(0), a.s(1)).map(|x| vec![x]),
            ),
        ]
    }

    fn cases_timescales<T: Float>() -> Vec<Case<T>> {
        let c = |name, slots, call: Call<T>| Case { name, slots, call };
        vec![
            c(
                "mutual_hill_radius",
                vec![
                    s("a1", 1.0),
                    s("a2", 1.2),
                    s("mu1", 1e-3),
                    s("mu2", 2e-3),
                    s("mu_central", 1.0),
                ],
                |a| {
                    r::encounter::mutual_hill_radius(a.s(0), a.s(1), a.s(2), a.s(3), a.s(4))
                        .map(|x| vec![x])
                },
            ),
            c("min_free_fall_time", vec![mu(), pos()], |a| {
                r::min_free_fall_time(&a.l(0), &a.t(1)).map(|x| vec![x])
            }),
            c("min_crossing_time", vec![pos(), vel()], |a| {
                r::min_crossing_time(&a.t(0), &a.t(1)).map(|x| vec![x])
            }),
            c(
                "hill_radius",
                vec![
                    s("a", 1.0),
                    s("e", 0.1),
                    s("mu_body", 1e-3),
                    s("mu_central", 1.0),
                ],
                |a| r::hill_radius(a.s(0), a.s(1), a.s(2), a.s(3)).map(|x| vec![x]),
            ),
            c("virial_ratio", sys(&[s("softening", 0.01)]), |a| {
                r::virial_ratio(&a.l(0), &a.t(1), &a.t(2), a.s(3)).map(|x| vec![x])
            }),
            c("pair_semi_major_axis", pair_slots("mu_pair"), |a| {
                r::timescales::pair_semi_major_axis(a.s(0), a.v3(1), a.v3(2)).map(|x| vec![x])
            }),
            c("pair_eccentricity", pair_slots("mu_pair"), |a| {
                r::timescales::pair_eccentricity(a.s(0), a.v3(1), a.v3(2)).map(|x| vec![x])
            }),
            c("min_pair_period", sys(&[]), |a| {
                r::timescales::min_pair_period(&a.l(0), &a.t(1), &a.t(2)).map(|x| vec![x])
            }),
        ]
    }

    fn cases_integrators<T: Float>() -> Vec<Case<T>> {
        let c = |name, slots, call: Call<T>| Case { name, slots, call };
        vec![
            c("leapfrog_kdk", integ_slots(), |a| {
                integ(a, r::leapfrog_kdk::<T>)
            }),
            c("leapfrog_dkd", integ_slots(), |a| {
                integ(a, r::leapfrog_dkd::<T>)
            }),
            c("yoshida4", integ_slots(), |a| integ(a, r::yoshida4::<T>)),
            c("triple_jump6", integ_slots(), |a| {
                integ(a, r::triple_jump6::<T>)
            }),
            c("triple_jump8", integ_slots(), |a| {
                integ(a, r::triple_jump8::<T>)
            }),
            c("suzuki4", integ_slots(), |a| integ(a, r::suzuki4::<T>)),
            c("suzuki6", integ_slots(), |a| integ(a, r::suzuki6::<T>)),
            c(
                "leapfrog_kdk_compensated",
                sys(&[
                    out("acc"),
                    ("pos_c", K::T, vec![0.0; 9]),
                    ("vel_c", K::T, vec![0.0; 9]),
                    s("softening", 0.01),
                    s("dt", 0.01),
                ]),
                |a| {
                    let (mu, mut p, mut v, mut acc) = (a.l(0), a.t(1), a.t(2), a.t(3));
                    let (mut pc, mut vc) = (a.t(4), a.t(5));
                    let res = r::leapfrog_kdk_compensated(
                        &mu,
                        &mut p,
                        &mut v,
                        &mut acc,
                        (&mut pc, &mut vc),
                        a.s(6),
                        a.s(7),
                        2,
                    );
                    for (k, x) in [(1, &p), (2, &v), (3, &acc), (4, &pc), (5, &vc)] {
                        a.put(k, x);
                    }
                    none(res)
                },
            ),
            c(
                "wisdom_holman",
                sys(&[out("acc"), out("jpos"), out("jvel"), s("dt", 0.01)]),
                |a| {
                    let (mu, mut p, mut v) = (a.l(0), a.t(1), a.t(2));
                    let (mut w0, mut w1, mut w2) = (a.t(3), a.t(4), a.t(5));
                    let res =
                        r::wisdom_holman(&mu, &mut p, &mut v, &mut w0, &mut w1, &mut w2, a.s(6), 2);
                    for (k, x) in [(1, &p), (2, &v), (3, &w0), (4, &w1), (5, &w2)] {
                        a.put(k, x);
                    }
                    none(res)
                },
            ),
            c(
                "kepler_drift",
                vec![
                    s("gm", 1.0),
                    v("pos", [1.0, 0.0, 0.0]),
                    v("vel", [0.0, 1.0, 0.0]),
                    s("dt", 0.1),
                ],
                |a| {
                    r::kepler_drift(a.s(0), a.v3(1), a.v3(2), a.s(3))
                        .map(|[p, v]| [p, v].iter().flatten().copied().collect())
                },
            ),
        ]
    }

    fn build<T: Float>(slots: &[Slot]) -> A<T> {
        A {
            v: slots
                .iter()
                .map(|sl| sl.2.iter().map(|&x| T::from_f64(x)).collect())
                .collect(),
        }
    }

    fn label(res: &Result<Vec<impl Float>, Error>) -> String {
        match res {
            Ok(_) => "Ok".into(),
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput({name})"),
            Err(Error::NoValue { .. }) => "NoValue".into(),
            Err(e) => format!("{e:?}"),
        }
    }

    fn all_finite<T: Float>(res: &[T], a: &A<T>) -> bool {
        res.iter()
            .chain(a.v.iter().flatten())
            .all(|x| x.to_f64().is_finite())
    }

    /// D3.1 and D3.3: each input value set to NaN, +inf and -inf, and each slice length set to
    /// n-1 and n+1 and the whole system to zero length, gives `InvalidInput` naming that argument,
    /// before any write to an output, scratch or in-place slice.
    fn nonfinite_and_lengths<T: Float>(ty: &str) -> Vec<String> {
        let mut bad = Vec::new();
        for case in cases::<T>() {
            let mut a = build::<T>(&case.slots);
            if let Err(e) = (case.call)(&mut a) {
                bad.push(format!("{ty} {} baseline {e:?}", case.name));
                continue;
            }
            let mut probe = |a: &mut A<T>, what: String, want: &str| {
                let before = a.bits();
                let res = (case.call)(a);
                let got = label(&res);
                if got != format!("InvalidInput({want})") {
                    bad.push(format!("{ty} {} {what}: {got}, want {want}", case.name));
                } else if a.bits() != before {
                    bad.push(format!("{ty} {} {what}: wrote before error", case.name));
                }
            };
            for (k, (name, kind, base)) in case.slots.iter().enumerate() {
                if *kind == K::O {
                    continue;
                }
                for j in 0..base.len() {
                    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                        let mut a = build::<T>(&case.slots);
                        a.v[k][j] = T::from_f64(x);
                        probe(&mut a, format!("{name}[{j}]={x}"), name);
                    }
                }
            }
            let lists: Vec<usize> = (0..case.slots.len())
                .filter(|&k| matches!(case.slots[k].1, K::L | K::T | K::O))
                .collect();
            if lists.len() >= 2 {
                for &k in &lists {
                    let (name, kind, base) = &case.slots[k];
                    let w = if *kind == K::L { 1 } else { 3 };
                    for grow in [false, true] {
                        let mut a = build::<T>(&case.slots);
                        if grow {
                            let extra = [3.0, -4.0, 5.0];
                            a.v[k].extend(extra[..w].iter().map(|&x| T::from_f64(x.abs())));
                        } else {
                            a.v[k].truncate(base.len() - w);
                        }
                        let n = a.v[k].len() / w;
                        // The first list sets n; a wrong n is reported on the next list checked.
                        let want = if k == lists[0] {
                            case.slots[lists[1]].0
                        } else {
                            name
                        };
                        probe(&mut a, format!("{name} len {n}"), want);
                    }
                }
            }
            if !lists.is_empty() {
                let mut a = build::<T>(&case.slots);
                for &k in &lists {
                    a.v[k].clear();
                }
                let before = a.bits();
                let res = (case.call)(&mut a);
                if !matches!(res, Err(Error::InvalidInput { .. })) || a.bits() != before {
                    bad.push(format!("{ty} {} empty: {}", case.name, label(&res)));
                }
            }
        }
        bad
    }

    /// D3.2, D3.6 and D3.8: each input value set to +0, -0, -1, the smallest signed subnormal and
    /// the signed largest finite value. Ok results must be finite; `InvalidInput` names the
    /// argument and writes nothing; `NoValue` from `to_center_of_mass_frame` writes nothing.
    fn boundary<T: Float>(ty: &str, tiny: f64, max: f64) -> (Vec<String>, [usize; 3]) {
        let mut bad = Vec::new();
        let mut tally = [0_usize; 3];
        for case in cases::<T>() {
            for (k, (name, kind, base)) in case.slots.iter().enumerate() {
                if *kind == K::O {
                    continue;
                }
                for j in 0..base.len() {
                    for x in [0.0, -0.0, -1.0, tiny, -tiny, max, -max] {
                        let mut a = build::<T>(&case.slots);
                        a.v[k][j] = T::from_f64(x);
                        let before = a.bits();
                        let res = (case.call)(&mut a);
                        let what = format!("{ty} {} {name}[{j}]={x:e}", case.name);
                        match &res {
                            Ok(out) => {
                                tally[0] += 1;
                                if !all_finite(out, &a) {
                                    bad.push(format!("{what}: Ok with a nonfinite value"));
                                }
                            }
                            Err(Error::InvalidInput { name: got, .. }) => {
                                tally[1] += 1;
                                if a.bits() != before {
                                    bad.push(format!("{what}: InvalidInput({got}) after a write"));
                                }
                            }
                            Err(Error::NoValue { .. }) => {
                                tally[2] += 1;
                                if case.name == "to_center_of_mass_frame" && a.bits() != before {
                                    bad.push(format!("{what}: NoValue after a write"));
                                }
                            }
                            Err(e) => bad.push(format!("{what}: unknown error {e:?}")),
                        }
                    }
                }
            }
        }
        (bad, tally)
    }

    #[test]
    fn d3_nonfinite_and_length_matrix_f64() {
        let bad = nonfinite_and_lengths::<f64>("f64");
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn d3_nonfinite_and_length_matrix_f32() {
        let bad = nonfinite_and_lengths::<f32>("f32");
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Implementation failures found by the boundary matrix (not fixed here; src/ is out of scope).
    /// F6: an invariant routine returns Ok with an infinite value when one input is the largest
    /// finite value. F7: a fixed-step integrator given dt = +-MAX writes the state, then reports
    /// the arithmetic overflow as `InvalidInput("pos")` instead of `NoValue`.
    fn finding(msg: &str) -> Option<&'static str> {
        if msg.ends_with("Ok with a nonfinite value") {
            Some("F6")
        } else if msg.ends_with("InvalidInput(pos) after a write") {
            Some("F7")
        } else {
            None
        }
    }

    fn both_boundary() -> Vec<String> {
        let (mut bad, tally) = boundary::<f64>("f64", f64::from_bits(1), f64::MAX);
        println!("f64 Ok/InvalidInput/NoValue: {tally:?}");
        let (bad32, tally) =
            boundary::<f32>("f32", f64::from(f32::from_bits(1)), f64::from(f32::MAX));
        println!("f32 Ok/InvalidInput/NoValue: {tally:?}");
        bad.extend(bad32);
        bad
    }

    #[test]
    fn d3_boundary_matrix_both_types() {
        let bad: Vec<String> = both_boundary()
            .into_iter()
            .filter(|m| finding(m).is_none())
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    #[ignore = "F6 implementation failure: Ok with an infinite value at the largest finite input (not fixed here)"]
    fn f6_invariants_overflow_returns_ok_infinite() {
        let bad: Vec<String> = both_boundary()
            .into_iter()
            .filter(|m| finding(m) == Some("F6"))
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    #[ignore = "F7 implementation failure: integrator overflow at dt = MAX writes state and reports InvalidInput (not fixed here)"]
    fn f7_integrator_overflow_reports_invalid_input_after_write() {
        let bad: Vec<String> = both_boundary()
            .into_iter()
            .filter(|m| finding(m) == Some("F7"))
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    fn close(got: f64, want: f64, eps: f64) {
        assert!(
            (got - want).abs() <= 8.0 * eps * want.abs().max(1.0),
            "got {got:e}, want {want:e}"
        );
    }

    fn name<T>(res: Result<T, Error>) -> String {
        res.err().map_or_else(
            || "Ok".into(),
            |e| match e {
                Error::InvalidInput { name, .. } => name.into(),
                Error::NoValue { .. } => "NoValue".into(),
                e => format!("{e:?}"),
            },
        )
    }

    const PO: [f64; 3] = [0.0; 3];
    const PA: [f64; 3] = [1.0, 0.0, 0.0];
    const PB: [f64; 3] = [5.0, 0.0, 0.0];
    const PC: [f64; 3] = [6.0, 0.0, 0.0];

    fn tr<T: Float>(v: &[[f64; 3]]) -> Vec<[T; 3]> {
        v.iter().map(|p| p.map(T::from_f64)).collect()
    }

    fn bits<T: Float>(x: [T; 3]) -> [u64; 3] {
        x.map(|c| c.to_f64().to_bits())
    }

    /// D3.10-D3.16 and D3.18-D3.20: domain endpoints with the exact outcome of each case.
    fn endpoints<T: Float>(max: f64) {
        d3_10::<T>();
        d3_11::<T>();
        d3_12::<T>();
        d3_13::<T>();
        d3_14::<T>();
        d3_15::<T>();
        d3_16::<T>(max);
        d3_18::<T>();
        d3_19::<T>();
        d3_20::<T>();
    }

    /// D3.10: ties give the first pair in (i, j) order, i < j.
    fn d3_10<T: Float>() {
        let (o, a, b, c) = (PO, PA, PB, PC);
        let cp = |v: &[[f64; 3]]| {
            let (i, j, d) = r::closest_pair(&tr::<T>(v)).unwrap();
            (i, j, d.to_f64())
        };
        assert_eq!(cp(&[o, a, [2.0, 0.0, 0.0]]), (0, 1, 1.0));
        assert_eq!(cp(&[o, b, c, a]), (0, 3, 1.0));
        assert_eq!(cp(&[b, c, o, a]), (0, 1, 1.0));
        assert_eq!(name(r::closest_pair(&tr::<T>(&[o]))), "pos");
    }

    /// D3.11: root before 0, at 0, inside, at dt and beyond dt; parallel paths; dt = 0.
    fn d3_11<T: Float>() {
        let (t, z, eps) = (T::from_f64, [T::ZERO; 3], T::EPSILON.to_f64());
        let lca = |x: f64, vx: f64, dt: f64| {
            r::linear_closest_approach(
                z,
                z,
                [t(x), T::ONE, T::ZERO],
                [t(vx), T::ZERO, T::ZERO],
                t(dt),
            )
            .map(|[a, b]| [a.to_f64(), b.to_f64()])
        };
        for (x, vx, dt, want_t) in [
            (-1.0, -1.0, 1.0, 0.0),
            (0.0, -1.0, 1.0, 0.0),
            (0.5, -1.0, 1.0, 0.5),
            (1.0, -1.0, 1.0, 1.0),
            (2.0, -1.0, 1.0, 1.0),
            (2.0, 0.0, 1.0, 0.0),
            (2.0, -1.0, 0.0, 0.0),
        ] {
            let [got_t, got_d] = lca(x, vx, dt).unwrap();
            let gap = x + vx * want_t;
            close(got_t, want_t, eps);
            close(got_d, (gap * gap + 1.0).sqrt(), eps);
        }
        assert_eq!(name(lca(1.0, -1.0, -1.0)), "dt");
    }

    /// D3.12: no eligible pair or zero potential gives `NoValue`; massless pairs are skipped.
    fn d3_12<T: Float>() {
        let (o, a, c, z) = (PO, PA, PC, [T::ZERO; 3]);
        let two = tr::<T>(&[o, a]);
        assert_eq!(name(r::min_free_fall_time(&[T::ZERO; 2], &two)), "NoValue");
        assert_eq!(name(r::min_crossing_time(&two, &[z, z])), "NoValue");
        assert_eq!(
            name(r::virial_ratio(&[T::ZERO; 2], &two, &[z, z], T::ZERO)),
            "NoValue"
        );
        assert_eq!(
            name(r::virial_ratio(
                &[T::ONE; 2],
                &tr::<T>(&[o, o]),
                &[z, z],
                T::ZERO
            )),
            "NoValue"
        );
        let mixed =
            r::min_free_fall_time(&[T::ONE, T::ZERO, T::ZERO], &tr::<T>(&[o, a, c])).unwrap();
        assert!(mixed.to_f64().is_finite() && mixed.to_f64() > 0.0);
    }

    /// D3.13: Hill radius endpoints.
    fn d3_13<T: Float>() {
        let (t, eps) = (T::from_f64, T::EPSILON.to_f64());
        let h = |a: f64, e: f64, m: f64, mc: f64| r::hill_radius(t(a), t(e), t(m), t(mc));
        close(h(1.0, 0.0, 3e-3, 1.0).unwrap().to_f64(), 0.1, 2.0 * eps);
        close(h(2.0, 0.5, 3e-3, 1.0).unwrap().to_f64(), 0.1, 2.0 * eps);
        assert_eq!(h(1.0, 0.1, 0.0, 1.0).unwrap().to_f64(), 0.0);
        assert!(h(1.0, 1.0 - eps, 1e-3, 1.0).unwrap().to_f64() > 0.0);
        for (args, want) in [
            ((1.0, 1.0, 1e-3, 1.0), "e"),
            ((1.0, -eps, 1e-3, 1.0), "e"),
            ((0.0, 0.1, 1e-3, 1.0), "a"),
            ((1.0, 0.1, -1e-3, 1.0), "mu_body"),
            ((1.0, 0.1, 1e-3, 0.0), "mu_central"),
        ] {
            assert_eq!(name(h(args.0, args.1, args.2, args.3)), want, "{args:?}");
        }
    }

    /// D3.14: changeover joins its clamped values at 0.1 `r_crit` and `r_crit`.
    fn d3_14<T: Float>() {
        use r::encounter::{
            changeover_weight as w, changeover_weight_derivative as dw, mutual_hill_radius,
        };
        let (t, eps) = (T::from_f64, T::EPSILON.to_f64());
        let rc = T::ONE;
        assert_eq!(w(T::ZERO, rc).unwrap().to_f64(), 0.0);
        assert_eq!(w(t(2.0), rc).unwrap().to_f64(), 1.0);
        for (b, side) in [(0.1, 0.0), (1.0, 1.0)] {
            let b = t(b);
            for x in [b - b * T::EPSILON, b, b + b * T::EPSILON] {
                close(w(x, rc).unwrap().to_f64(), side, 4.0 * eps);
                assert!(
                    dw(x, rc).unwrap().to_f64().abs() <= 64.0 * eps,
                    "slope {x:?}"
                );
            }
        }
        assert_eq!(name(w(-T::ONE, rc)), "r");
        assert_eq!(name(w(T::ONE, T::ZERO)), "r_crit");
        assert_eq!(name(dw(T::ONE, -T::ZERO)), "r_crit");
        let mh = |a1: f64, a2: f64, m1: f64, m2: f64, mc: f64| {
            name(mutual_hill_radius(t(a1), t(a2), t(m1), t(m2), t(mc)))
        };
        assert_eq!(mh(1.0, 1.2, 0.0, 0.0, 1.0), "Ok");
        assert_eq!(mh(0.0, 1.2, 1e-3, 1e-3, 1.0), "a1");
        assert_eq!(mh(1.0, -1.2, 1e-3, 1e-3, 1.0), "a2");
        assert_eq!(mh(1.0, 1.2, -1e-3, 1e-3, 1.0), "mu1");
        assert_eq!(mh(1.0, 1.2, 1e-3, 1e-3, 0.0), "mu_central");
    }

    /// D3.15: closed interval [0, dt]; overlap, tangent, exact dt, stationary, receding, miss.
    fn d3_15<T: Float>() {
        use r::encounter::linear_collision_time;
        let (t, z) = (T::from_f64, [T::ZERO; 3]);
        let lct = |x: f64, vx: f64, y: f64, rs: f64, dt: f64| {
            linear_collision_time(
                z,
                z,
                [t(x), t(y), T::ZERO],
                [t(vx), T::ZERO, T::ZERO],
                t(rs),
                t(dt),
            )
            .map(|o| o.map(T::to_f64))
        };
        assert_eq!(lct(0.0625, 0.0, 0.0, 0.125, 1.0).unwrap(), Some(0.0));
        assert_eq!(lct(1.125, -1.0, 0.0, 0.125, 1.0).unwrap(), Some(1.0));
        assert_eq!(lct(1.0, -1.0, 0.0, 0.0, 2.0).unwrap(), Some(1.0));
        // Tangent contact (distance equals radius_sum at t = 2) is F8; see the ignored test.
        assert_eq!(lct(1.0, 0.0, 0.0, 0.125, 4.0).unwrap(), None);
        assert_eq!(lct(1.0, 1.0, 0.0, 0.125, 4.0).unwrap(), None);
        assert_eq!(lct(2.0, -1.0, 0.25, 0.125, 4.0).unwrap(), None);
        assert_eq!(lct(1.25, -1.0, 0.0, 0.125, 1.0).unwrap(), None);
        assert_eq!(name(lct(1.0, -1.0, 0.0, -0.125, 1.0)), "radius_sum");
        assert_eq!(name(lct(1.0, -1.0, 0.0, 0.125, -1.0)), "dt");
    }

    /// D3.16: one zero mass keeps the other body; zero total is `NoValue`; bad masses are named.
    fn d3_16<T: Float>(max: f64) {
        use r::encounter::merge_pair;
        let t = T::from_f64;
        let (ra, va, rb, vb) = (
            [t(1.0), t(2.0), t(3.0)],
            [t(-1.0), T::ZERO, t(0.5)],
            [t(4.0); 3],
            [t(-2.0); 3],
        );
        let m = |m1: f64, m2: f64| merge_pair(t(m1), ra, va, t(m2), rb, vb);
        let (mm, p, v) = m(2.0, 0.0).unwrap();
        assert_eq!((mm.to_f64(), bits(p), bits(v)), (2.0, bits(ra), bits(va)));
        let (mm, p, v) = m(0.0, 2.0).unwrap();
        assert_eq!((mm.to_f64(), bits(p), bits(v)), (2.0, bits(rb), bits(vb)));
        assert_eq!(name(m(0.0, 0.0)), "NoValue");
        assert_eq!(name(m(-1.0, 1.0)), "mu1");
        assert_eq!(name(m(1.0, f64::NAN)), "mu2");
        assert_eq!(name(m(max, max)), "NoValue");
    }

    /// D3.18: hard Kepler solves end quickly with a state or `NoValue`; inner failures propagate.
    fn d3_18<T: Float>() {
        let (t, z) = (T::from_f64, [T::ZERO; 3]);
        let (o, a, b) = (PO, PA, PB);
        let start = std::time::Instant::now();
        for (vy, dt) in [
            (1e-3, 1e6),
            (1.0, 1e30),
            (2.0, -1e30),
            (core::f64::consts::SQRT_2, 1e12),
        ] {
            let got = r::kepler_drift(
                T::ONE,
                [T::ONE, T::ZERO, T::ZERO],
                [T::ZERO, t(vy), T::ZERO],
                t(dt),
            );
            let ok = match got {
                Ok(s) => s.iter().flatten().all(|c| c.to_f64().is_finite()),
                Err(e) => matches!(e, Error::NoValue { .. }),
            };
            assert!(ok, "kepler_drift vy {vy} dt {dt}: {got:?}");
        }
        assert_eq!(
            name(r::kepler_drift(
                T::ZERO,
                [T::ONE, T::ZERO, T::ZERO],
                z,
                T::ONE
            )),
            "gm"
        );
        assert_eq!(
            name(r::kepler_drift(
                T::ONE,
                z,
                [T::ONE, T::ZERO, T::ZERO],
                T::ONE
            )),
            "pos"
        );
        let (mut p, mut v) = (tr::<T>(&[o, o, b]), tr::<T>(&[o, a, a]));
        let mut work = (vec![z; 3], vec![z; 3], vec![z; 3]);
        let wh = r::wisdom_holman(
            &[T::ONE, t(1e-3), t(1e-3)],
            &mut p,
            &mut v,
            &mut work.0,
            &mut work.1,
            &mut work.2,
            t(0.01),
            1_000_000,
        );
        assert!(wh.is_err(), "coincident inner body: {wh:?}");
        assert!(start.elapsed().as_secs_f64() < 5.0, "unbounded work");
    }

    /// D3.19: invalid correction buffers fail in order, `pos_c` before `vel_c`, before any write.
    fn d3_19<T: Float>() {
        let (t, z, o, a) = (T::from_f64, [T::ZERO; 3], PO, PA);
        let mu3 = [T::ONE, t(1e-3)];
        let (mut p, mut v, mut acc) =
            (tr::<T>(&[o, a]), tr::<T>(&[o, [0.0, 1.0, 0.0]]), vec![z; 2]);
        let nan = [t(f64::NAN); 3];
        for (pc, vc, want) in [
            (vec![nan, z], vec![nan, z], "pos_c"),
            (vec![z], vec![nan, z], "pos_c"),
            (vec![z, z], vec![z, nan], "vel_c"),
            (vec![z, z], vec![z; 3], "vel_c"),
        ] {
            let (mut pc, mut vc) = (pc, vc);
            let before = (bits(p[1]), bits(v[1]));
            let res = r::leapfrog_kdk_compensated(
                &mu3,
                &mut p,
                &mut v,
                &mut acc,
                (&mut pc, &mut vc),
                T::ZERO,
                t(0.01),
                3,
            );
            assert_eq!(name(res), want);
            assert_eq!((bits(p[1]), bits(v[1])), before);
        }
    }

    /// D3.20: bound a > 0, hyperbolic a < 0, parabolic `NoValue`, radial e = 1, no bound pair.
    fn d3_20<T: Float>() {
        let (t, eps, o, a) = (T::from_f64, T::EPSILON.to_f64(), PO, PA);
        let two = tr::<T>(&[o, a]);
        let x = [T::ONE, T::ZERO, T::ZERO];
        let sma = |r0: f64, vy: f64| {
            r::timescales::pair_semi_major_axis(
                T::ONE,
                [t(r0), T::ZERO, T::ZERO],
                [T::ZERO, t(vy), T::ZERO],
            )
        };
        close(sma(1.0, 1.0).unwrap().to_f64(), 1.0, eps);
        close(sma(1.0, 1.5).unwrap().to_f64(), -4.0, eps);
        assert_eq!(name(sma(2.0, 1.0)), "NoValue");
        let e = r::timescales::pair_eccentricity(T::ONE, x, [t(0.5), T::ZERO, T::ZERO]).unwrap();
        close(e.to_f64(), 1.0, 16.0 * eps);
        let fast = tr::<T>(&[o, [0.0, 3.0, 0.0]]);
        assert_eq!(
            name(r::timescales::min_pair_period(&[T::ONE; 2], &two, &fast)),
            "NoValue"
        );
        let slow = tr::<T>(&[o, [0.0, 0.5, 0.0]]);
        assert!(
            r::timescales::min_pair_period(&[T::ONE; 2], &two, &slow)
                .unwrap()
                .to_f64()
                > 0.0
        );
    }

    fn tangent<T: Float>() -> Option<f64> {
        let (t, z) = (T::from_f64, [T::ZERO; 3]);
        r::encounter::linear_collision_time(
            z,
            z,
            [t(2.0), t(0.125), T::ZERO],
            [-T::ONE, T::ZERO, T::ZERO],
            t(0.125),
            t(4.0),
        )
        .unwrap()
        .map(T::to_f64)
    }

    #[test]
    #[ignore = "F8 implementation failure: tangent contact at |d| = radius_sum gives None (not fixed here)"]
    fn f8_tangent_contact_is_a_collision() {
        assert_eq!((tangent::<f64>(), tangent::<f32>()), (Some(2.0), Some(2.0)));
    }

    #[test]
    fn d3_endpoints_both_types() {
        endpoints::<f64>(f64::MAX);
        endpoints::<f32>(f64::from(f32::MAX));
    }
}
