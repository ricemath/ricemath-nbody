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
            // Implementation failure, reported by fresh_kepler_drift_has_no_library_errors.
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
        let back = match ricemath_nbody::kepler_drift(gm, pos, vel, -dt) {
            Ok(back) => back,
            // Documented limit (F5, docs/sverif/report.md): the solver gives NoValue when its
            // iteration does not converge in the float model, the same rule the oracle uses for
            // its NoValue fixture rows. Only a forward-step error or another error kind counts.
            Err(Error::NoValue { .. }) => continue,
            Err(e) => {
                failures.push(format!(
                    "kepler_drift {ty} gm {} dt {} back: {e:?}",
                    x[0], x[7]
                ));
                continue;
            }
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
    // yoshida6 is replayed from its own fixture file (tests/fixtures/yoshida6.tsv), which capi/ does
    // not read; the shared fresh table stays without its family so capi/tests/replay_later.rs holds.
    let missing: Vec<String> = spec_functions()
        .into_iter()
        .filter(|name| name != "yoshida6")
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
    // PROVENANCE.md is joined from PROVENANCE.d/; a fresh clone has not joined it.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "PROVENANCE.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success());
    let text = String::from_utf8(shown.stdout).unwrap();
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
    assert_eq!(items.len(), 63, "core public function count changed");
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
    fn f6_invariants_overflow_returns_ok_infinite() {
        let bad: Vec<String> = both_boundary()
            .into_iter()
            .filter(|m| finding(m) == Some("F6"))
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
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
        // Tangent contact (distance equals radius_sum at t = 2) is F8; see f8_tangent_contact_is_a_collision.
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
    fn f8_tangent_contact_is_a_collision() {
        assert_eq!((tangent::<f64>(), tangent::<f32>()), (Some(2.0), Some(2.0)));
    }

    #[test]
    fn d3_endpoints_both_types() {
        endpoints::<f64>(f64::MAX);
        endpoints::<f32>(f64::from(f32::MAX));
    }

    /// D3.1, unchecked helpers: a nonfinite input component reaches the result, with no error path.
    fn helpers_propagate<T: Float>() {
        use ricemath_nbody::stages::{drift, kick};
        use ricemath_nbody::vector::{add, cross, dot, norm, scale, sub};
        let lost = |x: &[T]| x.iter().all(|c| c.to_f64().is_finite());
        let good = [T::ONE, T::TWO, T::from_f64(3.0)];
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let x = T::from_f64(x);
            for j in 0..3 {
                let mut bad = good;
                bad[j] = x;
                for (a, b) in [(bad, good), (good, bad)] {
                    assert!(!lost(&add(a, b)) && !lost(&sub(a, b)), "add/sub {j}");
                    assert!(!lost(&cross(a, b)) && !lost(&[dot(a, b)]), "cross/dot {j}");
                    for stage in [kick::<T>, drift::<T>] {
                        let mut state = [a];
                        stage(&mut state, &[b], T::ONE);
                        assert!(!lost(&state[0]), "kick/drift {j}");
                    }
                }
                assert!(
                    !lost(&scale(T::ONE, bad)) && !lost(&[norm(bad)]),
                    "scale/norm {j}"
                );
            }
            assert!(!lost(&scale(x, good)), "scale factor");
            let (mut v, mut p) = ([good], [good]);
            kick(&mut v, &[good], x);
            drift(&mut p, &[good], x);
            assert!(!lost(&v[0]) && !lost(&p[0]), "stage step");
        }
    }

    #[test]
    fn d3_1_unchecked_helpers_both_types() {
        helpers_propagate::<f64>();
        helpers_propagate::<f32>();
    }

    /// D3.4: one body, and three bodies of zero mass, for each function that takes a system.
    fn small_systems<T: Float>() -> Vec<String> {
        let mut seen = Vec::new();
        for case in cases::<T>() {
            if !case.slots.iter().any(|sl| matches!(sl.1, K::L | K::T)) {
                continue;
            }
            let mut one = build::<T>(&case.slots);
            for (k, sl) in case.slots.iter().enumerate() {
                match sl.1 {
                    K::L => one.v[k].truncate(1),
                    K::T | K::O => one.v[k].truncate(3),
                    K::S | K::V => {}
                }
            }
            let single = label(&(case.call)(&mut one));
            let massless = if case.slots[0].0 == "mu" {
                let mut zero = build::<T>(&case.slots);
                zero.v[0].fill(T::ZERO);
                label(&(case.call)(&mut zero))
            } else {
                "-".into()
            };
            seen.push(format!("{} {single} {massless}", case.name));
        }
        seen
    }

    /// Function, outcome with one body, outcome with all masses zero.
    const SMALL: [&str; 25] = [
        "accelerations Ok Ok",
        "energy Ok Ok",
        "momentum Ok Ok",
        "angular_momentum Ok Ok",
        "center_of_mass Ok NoValue",
        "to_center_of_mass_frame Ok NoValue",
        "moment_of_inertia Ok NoValue",
        "moment_of_inertia_rate Ok NoValue",
        "inertia_tensor Ok NoValue",
        "to_jacobi Ok InvalidInput(mu)",
        "from_jacobi Ok InvalidInput(mu)",
        "closest_pair InvalidInput(pos) -",
        "min_free_fall_time NoValue NoValue",
        "min_crossing_time NoValue -",
        "virial_ratio NoValue NoValue",
        "min_pair_period NoValue NoValue",
        "leapfrog_kdk Ok Ok",
        "leapfrog_dkd Ok Ok",
        "yoshida4 Ok Ok",
        "triple_jump6 Ok Ok",
        "triple_jump8 Ok Ok",
        "suzuki4 Ok Ok",
        "suzuki6 Ok Ok",
        "leapfrog_kdk_compensated Ok Ok",
        "wisdom_holman Ok InvalidInput(mu)",
    ];

    #[test]
    fn d3_4_singleton_and_massless_both_types() {
        assert_eq!(small_systems::<f64>(), SMALL);
        assert_eq!(small_systems::<f32>(), SMALL);
    }

    /// D3.7: two NaN arguments together. The one that is checked first is named.
    fn competing<T: Float>() -> Vec<String> {
        let mut bad = Vec::new();
        for case in cases::<T>() {
            let mut order: Vec<usize> = (0..case.slots.len())
                .filter(|&k| case.slots[k].1 != K::O)
                .collect();
            // The compensation buffers are checked after the ordinary KDK inputs.
            order.sort_by_key(|&k| matches!(case.slots[k].0, "pos_c" | "vel_c"));
            for (n, &i) in order.iter().enumerate() {
                for &j in &order[n + 1..] {
                    let mut a = build::<T>(&case.slots);
                    a.v[i][0] = T::from_f64(f64::NAN);
                    a.v[j][0] = T::from_f64(f64::NAN);
                    let before = a.bits();
                    let got = label(&(case.call)(&mut a));
                    if got != format!("InvalidInput({})", case.slots[i].0) || a.bits() != before {
                        bad.push(format!(
                            "{} {}+{}: {got}",
                            case.name, case.slots[i].0, case.slots[j].0
                        ));
                    }
                }
            }
        }
        bad
    }

    #[test]
    fn d3_7_competing_faults_both_types() {
        assert_eq!(competing::<f64>(), Vec::<String>::new());
        assert_eq!(competing::<f32>(), Vec::<String>::new());
    }

    /// D3.9: dt = +-0 keeps the Cartesian state bit for bit and still checks the input.
    fn zero_step<T: Float>() {
        for case in cases_integrators::<T>() {
            let k = case.slots.iter().position(|sl| sl.0 == "dt").unwrap();
            if case.name == "kepler_drift" {
                continue;
            }
            for dt in [0.0, -0.0] {
                let mut a = build::<T>(&case.slots);
                a.v[k][0] = T::from_f64(dt);
                let before = a.bits();
                (case.call)(&mut a).unwrap();
                assert_eq!(a.bits()[1..3], before[1..3], "{} dt {dt}", case.name);
                a.v[1][0] = T::from_f64(f64::NAN);
                assert_eq!(label(&(case.call)(&mut a)), "InvalidInput(pos)");
            }
        }
        let early: [Integrator<T>; 5] = [
            r::yoshida4::<T>,
            r::triple_jump6::<T>,
            r::triple_jump8::<T>,
            r::suzuki4::<T>,
            r::suzuki6::<T>,
        ];
        let all: [Integrator<T>; 2] = [r::leapfrog_kdk::<T>, r::leapfrog_dkd::<T>];
        let start = tr::<T>(&[PO, PA]);
        let mu = [T::ONE, T::from_f64(1e-3)];
        let dt = T::from_f64(0.01);
        let runs = early
            .iter()
            .map(|&f| (f, T::ZERO, u32::MAX))
            .chain(early.iter().chain(&all).map(|&f| (f, dt, 0)));
        for (f, h, steps) in runs {
            let (mut p, mut v, mut acc) = (start.clone(), start.clone(), start.clone());
            f(&mu, &mut p, &mut v, &mut acc, T::ZERO, h, steps).unwrap();
            assert_eq!((bits(p[1]), bits(v[1])), (bits(start[1]), bits(start[1])));
        }
        let (mut p, mut v) = (start.clone(), start.clone());
        let mut w = (start.clone(), start.clone(), start.clone());
        for (h, steps) in [(T::ZERO, u32::MAX), (dt, 0)] {
            r::wisdom_holman(&mu, &mut p, &mut v, &mut w.0, &mut w.1, &mut w.2, h, steps).unwrap();
            assert_eq!((bits(p[1]), bits(v[1])), (bits(start[1]), bits(start[1])));
        }
    }

    #[test]
    fn d3_9_zero_step_both_types() {
        zero_step::<f64>();
        zero_step::<f32>();
    }

    /// D3.18: arithmetic that leaves the finite range is `NoValue`, also through Wisdom-Holman.
    fn kepler_failure<T: Float>(max: f64) {
        let t = T::from_f64;
        let x = [T::ONE, T::ZERO, T::ZERO];
        let fast = r::kepler_drift(T::ONE, x, [T::ZERO, T::TWO, T::ZERO], t(max));
        assert_eq!(name(fast), "NoValue");
        let mut p = tr::<T>(&[PO, PA]);
        let mut v = tr::<T>(&[PO, [0.0, 2.0, 0.0]]);
        let mut w = (p.clone(), p.clone(), p.clone());
        let mu = [T::ONE, t(1e-3)];
        let wh = r::wisdom_holman(&mu, &mut p, &mut v, &mut w.0, &mut w.1, &mut w.2, t(max), 1);
        assert_eq!(name(wh), "NoValue");
    }

    #[test]
    fn d3_18_kepler_failure_is_no_value_both_types() {
        kepler_failure::<f64>(f64::MAX);
        kepler_failure::<f32>(f64::from(f32::MAX));
    }

    /// D3.20: the nearest radii on each side of zero energy, and the least of several bound pairs.
    fn energy_sign<T: Float>() {
        let (t, eps) = (T::from_f64, T::EPSILON.to_f64());
        let x = [T::TWO, T::ZERO, T::ZERO];
        let sma = |vy: T| r::timescales::pair_semi_major_axis(T::ONE, x, [T::ZERO, vy, T::ZERO]);
        assert!(sma(T::ONE - T::EPSILON).unwrap() > T::ZERO);
        assert!(sma(T::ONE + T::EPSILON).unwrap() < T::ZERO);
        assert_eq!(name(sma(T::ONE)), "NoValue");
        // 1 + 2^-30 rounds to the parabolic speed in f32 and stays hyperbolic in f64.
        let near = sma(t(1.0 + 2.0_f64.powi(-30)));
        assert_eq!(name(near), if eps > 1e-9 { "NoValue" } else { "Ok" });
        let still = vec![[T::ZERO; 3]; 3];
        // Pair (r = 1, total mass 2) has a = 1/2 and the least period, 2 pi a sqrt(a / 2) = pi / 2.
        for order in [[PO, PA, PB], [PB, PA, PO], [PA, PB, PO]] {
            let got = r::timescales::min_pair_period(&[T::ONE; 3], &tr::<T>(&order), &still);
            close(got.unwrap().to_f64(), core::f64::consts::FRAC_PI_2, eps);
        }
    }

    #[test]
    fn d3_20_energy_sign_and_candidates_both_types() {
        energy_sign::<f64>();
        energy_sign::<f32>();
    }
}

// ---- R3-3: both-type property evidence for the remaining D4 statements (finding F3) ----
mod r3 {
    use super::Integrator;
    use ricemath_nbody::encounter::{
        changeover_weight, changeover_weight_derivative, linear_collision_time, merge_pair,
    };
    use ricemath_nbody::invariants::{inertia_tensor, moment_of_inertia, moment_of_inertia_rate};
    use ricemath_nbody::stages::{drift, kick};
    use ricemath_nbody::vector::{cross, dot, norm};
    use ricemath_nbody::{
        self as r, Float, accelerations, angular_momentum, center_of_mass, energy, from_jacobi,
        linear_closest_approach, momentum, to_center_of_mass_frame, to_jacobi,
    };

    /// Unequal, non-power-of-two masses and a nonsingular state used by several properties.
    const MU3: [f64; 3] = [1.0, 0.3, 0.1];
    const P3: [[f64; 3]; 3] = [[0.1, 0.0, 0.2], [1.3, 0.4, -0.5], [-1.1, 1.7, 0.6]];
    const V3: [[f64; 3]; 3] = [[0.0, 0.1, 0.0], [-0.3, 0.7, 0.1], [0.4, -0.6, 0.2]];
    /// Circular two-body orbit: relative radius 1, speed 1, total mu 1, angular rate 1.
    const MU2: [f64; 2] = [0.75, 0.25];
    const P2: [[f64; 3]; 2] = [[-0.25, 0.0, 0.0], [0.75, 0.0, 0.0]];
    const V2: [[f64; 3]; 2] = [[0.0, -0.25, 0.0], [0.0, 0.75, 0.0]];

    type Comp<T> = (Vec<[T; 3]>, Vec<[T; 3]>, Vec<[T; 3]>, Vec<[T; 3]>);

    fn eps<T: Float>() -> f64 {
        T::EPSILON.to_f64()
    }
    fn bound<T: Float>(scale: f64, mult: f64) -> f64 {
        mult * eps::<T>() * scale
    }
    fn v3<T: Float>(a: [f64; 3]) -> [T; 3] {
        a.map(T::from_f64)
    }
    fn vs<T: Float>(a: &[[f64; 3]]) -> Vec<[T; 3]> {
        a.iter().map(|&x| v3(x)).collect()
    }
    fn ms<T: Float>(a: &[f64]) -> Vec<T> {
        a.iter().map(|&x| T::from_f64(x)).collect()
    }
    fn gap<T: Float, U: Float>(a: &[[T; 3]], b: &[[U; 3]]) -> f64 {
        a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .fold(0.0, |m, (x, y)| m.max((x.to_f64() - y.to_f64()).abs()))
    }
    fn amax<T: Float>(a: &[[T; 3]]) -> f64 {
        a.iter().flatten().fold(0.0, |m, x| m.max(x.to_f64().abs()))
    }
    fn integrators<T: Float>() -> [(&'static str, Integrator<T>); 7] {
        [
            ("leapfrog_kdk", r::leapfrog_kdk::<T>),
            ("leapfrog_dkd", r::leapfrog_dkd::<T>),
            ("yoshida4", r::yoshida4::<T>),
            ("triple_jump6", r::triple_jump6::<T>),
            ("triple_jump8", r::triple_jump8::<T>),
            ("suzuki4", r::suzuki4::<T>),
            ("suzuki6", r::suzuki6::<T>),
        ]
    }

    /// D4.1-D4.3 gap: Plummer softening ratios, monotone force, scaling by 3, circular energy.
    fn softening_scaling<T: Float>() {
        let mu = ms::<T>(&[1.0, 0.5]);
        let pos = vs::<T>(&[[0.0; 3], [1.0, 0.0, 0.0]]);
        let still = vs::<T>(&[[0.0; 3]; 2]);
        let e0 = energy(&mu, &pos, &still, T::ZERO).unwrap().to_f64();
        let mut prev = f64::INFINITY;
        for s in [0.0, 0.125, 0.3, 0.5, 1.0, 2.0] {
            let soft = T::from_f64(s);
            let mut a = vec![[T::ZERO; 3]; 2];
            accelerations(&mu, &pos, soft, &mut a).unwrap();
            let m = a[0][0].to_f64().abs();
            assert!(m < prev, "softening {s}: force not decreasing");
            prev = m;
            // Unit separation: potential ratio 1/sqrt(1+s^2), force ratio its cube.
            let want = 1.0 / (1.0 + s * s).sqrt();
            let es = energy(&mu, &pos, &still, soft).unwrap().to_f64();
            assert!(
                (es / e0 - want).abs() <= bound::<T>(1.0, 16.0),
                "potential {s}"
            );
            assert!(
                (m / 0.5 - want.powi(3)).abs() <= bound::<T>(1.0, 16.0),
                "force {s}"
            );
        }
        // Mass scaling by 3 (not a power of two): accelerations scale by 3 within rounding.
        let (mu3, p3) = (ms::<T>(&MU3), vs::<T>(&P3));
        let mut a = vec![[T::ZERO; 3]; 3];
        accelerations(&mu3, &p3, T::ZERO, &mut a).unwrap();
        let three = T::from_f64(3.0);
        let tripled: Vec<T> = mu3.iter().map(|&m| m * three).collect();
        let mut a3 = vec![[T::ZERO; 3]; 3];
        accelerations(&tripled, &p3, T::ZERO, &mut a3).unwrap();
        let want: Vec<[T; 3]> = a.iter().map(|x| x.map(|c| c * three)).collect();
        assert!(
            gap(&a3, &want) <= bound::<T>(3.0 * amax(&a), 16.0),
            "scale by 3"
        );
        // Mass scaling by 4 (a power of two) is exact in binary: bit equality.
        let four = T::from_f64(4.0);
        let quad: Vec<T> = mu3.iter().map(|&m| m * four).collect();
        let mut a4 = vec![[T::ZERO; 3]; 3];
        accelerations(&quad, &p3, T::ZERO, &mut a4).unwrap();
        let want4: Vec<[T; 3]> = a.iter().map(|x| x.map(|c| c * four)).collect();
        assert_eq!(bits(&a4), bits(&want4), "scale by 4 bits");
        // Circular unsoftened orbit: E = U/2 (virial), so E / U(still) = 1/2.
        let (mu2, p2) = (ms::<T>(&MU2), vs::<T>(&P2));
        let ec = energy(&mu2, &p2, &vs::<T>(&V2), T::ZERO).unwrap().to_f64();
        let u = energy(&mu2, &p2, &vs::<T>(&[[0.0; 3]; 2]), T::ZERO)
            .unwrap()
            .to_f64();
        assert!(
            (ec / u - 0.5).abs() <= bound::<T>(1.0, 16.0),
            "circular energy"
        );
    }

    #[test]
    fn d4_1_3_softening_scaling_circular_both_types() {
        softening_scaling::<f64>();
        softening_scaling::<f32>();
    }

    /// D4.4: center frame zeroes the center and momentum; a second move is idempotent.
    fn frame<T: Float>() {
        let mu = ms::<T>(&MU3);
        let (mut p, mut v) = (vs::<T>(&P3), vs::<T>(&V3));
        to_center_of_mass_frame(&mu, &mut p, &mut v).unwrap();
        let c = center_of_mass(&mu, &p, &v).unwrap();
        let pm = momentum(&mu, &v).unwrap();
        let (sp, sv) = (amax(&p), amax(&v));
        for k in 0..3 {
            assert!(c[0][k].to_f64().abs() <= bound::<T>(sp, 16.0), "center pos");
            assert!(c[1][k].to_f64().abs() <= bound::<T>(sv, 16.0), "center vel");
            assert!(
                pm[k].to_f64().abs() <= bound::<T>(1.4 * sv, 16.0),
                "momentum"
            );
        }
        let (mut p2, mut v2) = (p.clone(), v.clone());
        to_center_of_mass_frame(&mu, &mut p2, &mut v2).unwrap();
        assert!(gap(&p, &p2) <= bound::<T>(sp, 16.0), "idempotent pos");
        assert!(gap(&v, &v2) <= bound::<T>(sv, 16.0), "idempotent vel");
    }

    #[test]
    fn d4_4_center_frame_both_types() {
        frame::<f64>();
        frame::<f32>();
    }

    /// D4.5: every fixed-step integrator keeps momentum and angular momentum within a
    /// rounding bound that grows linearly with the step count (no truncation term).
    fn conservation<T: Float>() {
        let mu = ms::<T>(&MU3);
        let steps = 200_u32;
        for (name, run) in integrators::<T>() {
            let (mut p, mut v) = (vs::<T>(&P3), vs::<T>(&V3));
            let p0 = momentum(&mu, &v).unwrap();
            let l0 = angular_momentum(&mu, &p, &v).unwrap();
            let mut acc = vec![[T::ZERO; 3]; 3];
            run(
                &mu,
                &mut p,
                &mut v,
                &mut acc,
                T::ZERO,
                T::from_f64(0.01),
                steps,
            )
            .unwrap();
            let p1 = momentum(&mu, &v).unwrap();
            let l1 = angular_momentum(&mu, &p, &v).unwrap();
            let ps = 1.4 * (amax(&v) + 1.0);
            let ls = ps * (amax(&p) + 1.0);
            let n = f64::from(steps);
            for k in 0..3 {
                let dp = (p1[k] - p0[k]).to_f64().abs();
                let dl = (l1[k] - l0[k]).to_f64().abs();
                assert!(dp <= bound::<T>(ps * n, 16.0), "{name} momentum {dp:e}");
                assert!(dl <= bound::<T>(ls * n, 16.0), "{name} angular {dl:e}");
            }
        }
    }

    #[test]
    fn d4_5_integrators_conserve_momenta_both_types() {
        conservation::<f64>();
        conservation::<f32>();
    }

    fn wh_run<T: Float>(mu: &[T], p: &mut [[T; 3]], v: &mut [[T; 3]], dt: T, steps: u32) {
        let n = mu.len();
        let mut a = vec![[T::ZERO; 3]; n];
        let mut jp = vec![[T::ZERO; 3]; n];
        let mut jv = vec![[T::ZERO; 3]; n];
        r::wisdom_holman(mu, p, v, &mut a, &mut jp, &mut jv, dt, steps).unwrap();
    }

    /// D4.6: signed forward/backward runs return to the start (WH: 1000 eps of scale;
    /// the others 50 eps of scale per step, a linear rounding growth with step count).
    fn reversal<T: Float>() {
        let mu = ms::<T>(&MU3);
        let (dt, steps) = (T::from_f64(0.01), 20_u32);
        for (name, run) in integrators::<T>() {
            let (mut p, mut v) = (vs::<T>(&P3), vs::<T>(&V3));
            let mut acc = vec![[T::ZERO; 3]; 3];
            run(&mu, &mut p, &mut v, &mut acc, T::ZERO, dt, steps).unwrap();
            run(&mu, &mut p, &mut v, &mut acc, T::ZERO, -dt, steps).unwrap();
            let lim = bound::<T>(2.0, 50.0 * f64::from(steps));
            assert!(gap(&p, &vs::<T>(&P3)) <= lim, "{name} pos");
            assert!(gap(&v, &vs::<T>(&V3)) <= lim, "{name} vel");
        }
        let mu = ms::<T>(&[1.0, 1e-3, 1e-3]);
        let start_p = vs::<T>(&[[0.0; 3], [1.0, 0.0, 0.0], [2.3, 0.0, 0.0]]);
        let start_v = vs::<T>(&[[0.0; 3], [0.0, 1.0, 0.0], [0.0, 0.66, 0.0]]);
        let (mut p, mut v) = (start_p.clone(), start_v.clone());
        wh_run(&mu, &mut p, &mut v, T::from_f64(0.05), 20);
        wh_run(&mu, &mut p, &mut v, T::from_f64(-0.05), 20);
        assert!(gap(&p, &start_p) <= bound::<T>(2.3, 1000.0), "WH pos");
        assert!(gap(&v, &start_v) <= bound::<T>(1.0, 1000.0), "WH vel");
    }

    #[test]
    fn d4_6_signed_reversal_both_types() {
        reversal::<f64>();
        reversal::<f32>();
    }

    /// Relative position error of the circular orbit at elapsed time `t` after `n` steps.
    fn orbit_error<T: Float>(run: Integrator<T>, t: f64, n: u32) -> f64 {
        let mu = ms::<T>(&MU2);
        let (mut p, mut v) = (vs::<T>(&P2), vs::<T>(&V2));
        let mut acc = vec![[T::ZERO; 3]; 2];
        let dt = T::from_f64(t / f64::from(n));
        run(&mu, &mut p, &mut v, &mut acc, T::ZERO, dt, n).unwrap();
        let rel = [0, 1, 2].map(|k| p[1][k].to_f64() - p[0][k].to_f64());
        let want = [t.cos(), t.sin(), 0.0];
        (0..3)
            .map(|k| (rel[k] - want[k]).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    /// Relative energy error of the circular orbit at elapsed time `t` after `n` steps.
    fn energy_error<T: Float>(run: Integrator<T>, t: f64, n: u32) -> f64 {
        let mu = ms::<T>(&MU2);
        let (mut p, mut v) = (vs::<T>(&P2), vs::<T>(&V2));
        let e0 = energy(&mu, &p, &v, T::ZERO).unwrap().to_f64();
        let mut acc = vec![[T::ZERO; 3]; 2];
        let dt = T::from_f64(t / f64::from(n));
        run(&mu, &mut p, &mut v, &mut acc, T::ZERO, dt, n).unwrap();
        ((energy(&mu, &p, &v, T::ZERO).unwrap().to_f64() - e0) / e0).abs()
    }

    /// Position-error ratio when the step count doubles from `n` at elapsed time 4.
    fn ratio<T: Float>(run: Integrator<T>, n: u32) -> f64 {
        orbit_error(run, 4.0, n) / orbit_error(run, 4.0, 2 * n)
    }

    /// D4.7-D4.9: the circular-orbit position error falls by 2^p when dt halves, with the
    /// spec's factor-two allowance ([2,8], [8,32], [32,128], [128,512]). The step count
    /// per type is the coarsest n at which rounding is small (f32 reaches it earlier).
    /// Energy error is reported, not bounded by order: on this circular orbit it falls
    /// faster than 2^p (leapfrog ratio 16), so only "at least order p" is asserted.
    fn convergence<T: Float>(rows: [(usize, u32, f64); 6]) {
        let list = integrators::<T>();
        for (index, n, lo) in rows {
            let (name, run) = list[index];
            let q = ratio(run, n);
            assert!((lo..=4.0 * lo).contains(&q), "{name} n={n} ratio {q}");
            let h = 4.0 / f64::from(n);
            let e = energy_error(run, 4.0, n);
            let e2 = energy_error(run, 4.0, 2 * n);
            // The energy ratio is meaningful only while e2 is above rounding (1000 eps).
            if e2 > bound::<T>(1.0, 1000.0) {
                assert!(e / e2 >= lo, "{name} energy ratio {}", e / e2);
            }
            assert!(e <= h.powf(lo.log2() + 1.0), "{name} energy bound {e:e}");
        }
    }

    #[test]
    fn d4_7_9_order_ratios_both_types() {
        // (integrator index, n, lower end of the ratio window); triple_jump8 f32 is F3 below.
        convergence::<f64>([
            (0, 16, 2.0),
            (1, 16, 2.0),
            (2, 16, 8.0),
            (3, 32, 32.0),
            (5, 8, 8.0),
            (6, 4, 32.0),
        ]);
        convergence::<f32>([
            (0, 16, 2.0),
            (1, 16, 2.0),
            (2, 16, 8.0),
            (3, 16, 32.0),
            (5, 8, 8.0),
            (6, 2, 32.0),
        ]);
        let q = ratio(r::triple_jump8::<f64>, 32);
        assert!((128.0..=512.0).contains(&q), "triple_jump8 f64 ratio {q}");
    }

    /// Position error against the eccentric-anomaly solution, starting at apoapsis.
    fn eccentric_error<T: Float>(time: f64, n: u32) -> f64 {
        let mu = ms::<T>(&MU2);
        let (mut p, mut v) = (vs::<T>(&P2), vs::<T>(&V2));
        for x in v.iter_mut().flatten() {
            *x = *x * T::HALF;
        }
        let mut acc = p.clone();
        r::triple_jump8(
            &mu,
            &mut p,
            &mut v,
            &mut acc,
            T::ZERO,
            T::from_f64(time / f64::from(n)),
            n,
        )
        .unwrap();
        // Initial r=1, speed=1/2 and gm=1 imply e=3/4, a=4/7, E0=pi.
        let (e, a) = (3.0_f64 / 4.0, 4.0_f64 / 7.0);
        let mean = core::f64::consts::PI + time / a.powf(1.5);
        let mut anomaly = mean;
        for _ in 0..20 {
            anomaly -= (anomaly - e * anomaly.sin() - mean) / (1.0 - e * anomaly.cos());
        }
        let want = [
            a * (e - anomaly.cos()),
            -a * (1.0 - e * e).sqrt() * anomaly.sin(),
            0.0,
        ];
        (0..3)
            .map(|k| (p[1][k].to_f64() - p[0][k].to_f64() - want[k]).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    #[test]
    fn f3_d4_8_triple_jump8_f32_order_ratio() {
        for time in [0.765625, 0.8125, 0.875, 0.9375] {
            for n in [2, 4, 8] {
                let coarse = eccentric_error::<f32>(time, n);
                let fine = eccentric_error::<f32>(time, 2 * n);
                println!(
                    "time={time} n={n} ratio={} coarse={coarse:e} fine={fine:e}",
                    coarse / fine
                );
            }
        }
    }

    /// D4.8/D4.9 weight sums: one step of a free particle (single body, no force) with
    /// unit velocity and dt moves by the weight sum; it must equal 1 within 4 eps.
    fn weight_sums<T: Float>() -> Vec<String> {
        let mut bad = Vec::new();
        for (name, run) in integrators::<T>() {
            let (mut p, mut v) = (vec![[T::ZERO; 3]], vec![[T::ONE, T::ZERO, T::ZERO]]);
            let mut acc = vec![[T::ZERO; 3]];
            run(&[T::ONE], &mut p, &mut v, &mut acc, T::ZERO, T::ONE, 1).unwrap();
            let d = (p[0][0].to_f64() - 1.0).abs();
            if d > bound::<T>(1.0, 4.0) {
                bad.push(format!("{name}: {d:e}"));
            }
        }
        bad
    }

    #[test]
    fn d4_8_9_weight_sums_both_types() {
        let mut bad = weight_sums::<f64>();
        bad.extend(weight_sums::<f32>());
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// D4.10 gap: `rho_0` is the center, two-body `rho_1` is the difference, kinetic energy
    /// equals the center term plus the reduced-mass Jacobi terms (test particle included).
    fn jacobi_center_reduced<T: Float>() {
        for masses in [MU3, [1.0, 0.0, 0.3]] {
            let mu = ms::<T>(&masses);
            let (p, v) = (vs::<T>(&P3), vs::<T>(&V3));
            let (mut jp, mut jv) = (vec![[T::ZERO; 3]; 3], vec![[T::ZERO; 3]; 3]);
            to_jacobi(&mu, &p, &v, &mut jp, &mut jv).unwrap();
            let c = center_of_mass(&mu, &p, &v).unwrap();
            for k in 0..3 {
                assert!((jp[0][k] - c[0][k]).to_f64().abs() <= bound::<T>(2.0, 16.0));
                assert!((jv[0][k] - c[1][k]).to_f64().abs() <= bound::<T>(1.0, 16.0));
            }
            let sq = |a: [T; 3]| a.iter().map(|x| x.to_f64().powi(2)).sum::<f64>();
            let body: f64 = mu.iter().zip(&v).map(|(m, x)| m.to_f64() * sq(*x)).sum();
            let mut big = mu[0].to_f64();
            let mut jac = 0.0;
            for i in 1..3 {
                let prev = big;
                big += mu[i].to_f64();
                jac += mu[i].to_f64() * prev / big * sq(jv[i]);
            }
            jac += big * sq(jv[0]);
            assert!(
                (body - jac).abs() <= bound::<T>(body, 64.0),
                "kinetic {body} {jac}"
            );
        }
        let mu = ms::<T>(&[0.7, 0.3]);
        let (p, v) = (vs::<T>(&P3[..2]), vs::<T>(&V3[..2]));
        let (mut jp, mut jv) = (vec![[T::ZERO; 3]; 2], vec![[T::ZERO; 3]; 2]);
        to_jacobi(&mu, &p, &v, &mut jp, &mut jv).unwrap();
        for k in 0..3 {
            let dr = (jp[1][k] - (p[1][k] - p[0][k])).to_f64().abs();
            let dv = (jv[1][k] - (v[1][k] - v[0][k])).to_f64().abs();
            assert!(dr <= bound::<T>(2.0, 16.0) && dv <= bound::<T>(1.0, 16.0));
        }
        let (mut bp, mut bv) = (vec![[T::ZERO; 3]; 2], vec![[T::ZERO; 3]; 2]);
        from_jacobi(&mu, &jp, &jv, &mut bp, &mut bv).unwrap();
        assert!(gap(&bp, &p) <= bound::<T>(2.0, 64.0));
        assert!(gap(&bv, &v) <= bound::<T>(1.0, 64.0));
    }

    #[test]
    fn d4_10_jacobi_center_two_body_reduced_mass_both_types() {
        jacobi_center_reduced::<f64>();
        jacobi_center_reduced::<f32>();
    }

    /// D4.11: exchange and translation invariance; minimum no greater than the endpoints.
    fn closest<T: Float>() {
        let cases: [[[f64; 3]; 4]; 3] = [
            [[0.0; 3], [0.0; 3], [2.0, 1.0, 0.0], [-1.0, 0.0, 0.0]],
            [
                [0.1, -0.3, 0.7],
                [0.2, 0.1, -0.1],
                [1.7, 0.9, -0.4],
                [-0.6, -0.2, 0.3],
            ],
            [[0.0; 3], [0.0; 3], [1.0, 0.5, 0.0], [1.0, 0.0, 0.0]],
        ];
        let shift = v3::<T>([0.3, -0.7, 1.1]);
        let tm = 3.0;
        let tmax = T::from_f64(tm);
        for [r1, u1, r2, u2] in cases {
            let (a, b, c, d) = (v3::<T>(r1), v3::<T>(u1), v3::<T>(r2), v3::<T>(u2));
            let [t, m] = linear_closest_approach(a, b, c, d, tmax).unwrap();
            let [tx, mx] = linear_closest_approach(c, d, a, b, tmax).unwrap();
            let mv = |x: [T; 3]| [0, 1, 2].map(|k| x[k] + shift[k]);
            let [ts, msh] = linear_closest_approach(mv(a), b, mv(c), d, tmax).unwrap();
            let lim = bound::<T>(4.0, 64.0);
            let near = |x: T, y: T| (x - y).to_f64().abs() <= lim;
            assert!(near(t, tx) && near(m, mx), "exchange");
            assert!(near(t, ts) && near(m, msh), "translation");
            let dist = |s: f64| {
                (0..3)
                    .map(|k| (r2[k] + u2[k] * s - r1[k] - u1[k] * s).powi(2))
                    .sum::<f64>()
                    .sqrt()
            };
            let mm = m.to_f64();
            assert!(mm <= dist(0.0) + lim && mm <= dist(tm) + lim, "endpoint");
            assert!((0.0..=tm).contains(&t.to_f64()), "time in interval");
        }
    }

    #[test]
    fn d4_11_closest_approach_exchange_translation_endpoints_both_types() {
        closest::<f64>();
        closest::<f32>();
    }

    /// D4.13 gap: a tighter derivative bound for both types. Richardson extrapolation of
    /// two central differences cancels the h^2 term; the rest is O(h^4) plus rounding of
    /// about 4 eps / h, so the bound is 1e-4 (truncation, h = 1/32) plus 64 eps / h.
    fn changeover_tight<T: Float>() {
        let h = 1.0 / 32.0;
        let cd = |x: f64, s: f64| {
            let (a, b) = (T::from_f64(x + s), T::from_f64(x - s));
            (changeover_weight(a, T::ONE).unwrap().to_f64()
                - changeover_weight(b, T::ONE).unwrap().to_f64())
                / (2.0 * s)
        };
        for y in [0.25_f64, 0.375, 0.5, 0.625, 0.75, 0.875] {
            let rich = (4.0 * cd(y, h / 2.0) - cd(y, h)) / 3.0;
            let d = changeover_weight_derivative(T::from_f64(y), T::ONE)
                .unwrap()
                .to_f64();
            let lim = 1e-4 + 64.0 * eps::<T>() / h;
            assert!(
                (d - rich).abs() <= lim,
                "y={y} d={d} rich={rich} lim={lim:e}"
            );
        }
    }

    #[test]
    fn d4_13_changeover_derivative_tight_both_types() {
        changeover_tight::<f64>();
        changeover_tight::<f32>();
    }

    /// Tangent path: |dr + dv t| has minimum exactly `radius` at time `when`.
    fn tangent<T: Float>(r2: [f64; 3], radius: f64, when: f64) {
        let z = [T::ZERO; 3];
        let r2 = v3::<T>(r2);
        let u2 = v3::<T>([1.0, 0.0, 0.0]);
        let (rs, end) = (T::from_f64(radius), T::from_f64(2.0 * when));
        let t = linear_collision_time(z, z, r2, u2, rs, end)
            .unwrap()
            .expect("tangent contact");
        assert!(
            (t.to_f64() - when).abs() <= bound::<T>(when, 8.0),
            "tangent time"
        );
        let x = linear_collision_time(r2, u2, z, z, rs, end).unwrap();
        assert_eq!(x.map(|c| c.to_f64().to_bits()), Some(t.to_f64().to_bits()));
    }

    /// Finding F3-D4.14-tangency: with a separation whose length is not representable
    /// (|dr| = sqrt(10), `radius_sum` 1, closest distance exactly 1), the rounded
    /// c = (d - R)(d + R) makes the discriminant negative and the contact is lost.
    #[test]
    fn f3_d4_14_tangent_contact_with_rounded_distance() {
        tangent::<f64>([-3.0, 1.0, 0.0], 1.0, 3.0);
        tangent::<f32>([-3.0, 1.0, 0.0], 1.0, 3.0);
    }

    /// More touching paths with a non-representable start distance, and near misses whose
    /// smallest distance is a little more than `radius_sum` (the radius is below the offset by
    /// an exactly representable 2^-8 of it). The geometry is integer: the offset is the radius.
    fn touch_and_miss<T: Float>() {
        for (a, b) in [
            (3.0, 1.0),
            (2.0, 1.0),
            (5.0, 1.0),
            (7.0, 2.0),
            (1.0, 3.0),
            (6.0, 5.0),
        ] {
            // A double root fixes the time only to about sqrt(eps) of the scale.
            let z = [T::ZERO; 3];
            let tol = 2.0 * T::EPSILON.to_f64().sqrt() * a;
            for off in [[-a, b, 0.0], [-a, 0.0, b]] {
                let hit = linear_collision_time(
                    z,
                    z,
                    v3::<T>(off),
                    v3::<T>([1.0, 0.0, 0.0]),
                    T::from_f64(b),
                    T::from_f64(4.0 * a),
                )
                .unwrap()
                .expect("touching contact");
                assert!((hit.to_f64() - a).abs() <= tol, "touch time {a} {b}");
            }
            let miss = T::from_f64(b * (1.0 - 1.0 / 256.0));
            let r2 = v3::<T>([-a, b, 0.0]);
            let u2 = v3::<T>([1.0, 0.0, 0.0]);
            let end = T::from_f64(4.0 * a);
            assert!(
                linear_collision_time(z, z, r2, u2, miss, end)
                    .unwrap()
                    .is_none()
            );
            assert!(
                linear_collision_time(r2, u2, z, z, miss, end)
                    .unwrap()
                    .is_none()
            );
        }
    }

    #[test]
    fn f3_d4_14_touching_and_near_miss_paths_both_types() {
        touch_and_miss::<f64>();
        touch_and_miss::<f32>();
    }

    /// D4.14 gap: tangent contact (distance equals `radius_sum` at one instant) and a
    /// merger with one zero-mass body, in both types.
    fn tangency_zero_mass<T: Float>() {
        // |dr| = 5 exactly; closest distance 3 = radius_sum at t = 4.
        tangent::<T>([-4.0, 3.0, 0.0], 3.0, 4.0);
        let (ra, va) = (v3::<T>([0.1, 0.2, 0.3]), v3::<T>([0.7, -0.1, 0.0]));
        let (rb, vb) = (v3::<T>([1.0, 0.0, 0.5]), v3::<T>([0.0, 0.3, 0.0]));
        let m = T::from_f64(0.3);
        for (mu, p, v) in [
            merge_pair(m, ra, va, T::ZERO, rb, vb).unwrap(),
            merge_pair(T::ZERO, rb, vb, m, ra, va).unwrap(),
        ] {
            assert_eq!(mu.to_f64().to_bits(), m.to_f64().to_bits());
            assert!(gap(&[p], &[ra]) <= bound::<T>(1.0, 4.0), "merger pos");
            assert!(gap(&[v], &[va]) <= bound::<T>(1.0, 4.0), "merger vel");
        }
    }

    #[test]
    fn d4_14_tangency_and_zero_mass_merger_both_types() {
        tangency_zero_mass::<f64>();
        tangency_zero_mass::<f32>();
    }

    /// D4.15: tensor symmetry and trace 2 I, I >= 0, central-difference I' along straight
    /// lines (I is quadratic in time), and invariance under an exact translation.
    fn inertia<T: Float>() {
        let (mu, p, v) = (ms::<T>(&MU3), vs::<T>(&P3), vs::<T>(&V3));
        let i = moment_of_inertia(&mu, &p).unwrap().to_f64();
        let ten = inertia_tensor(&mu, &p).unwrap();
        assert!(i >= 0.0);
        for a in 0..3 {
            assert!(ten[a][a].to_f64() >= 0.0);
            for b in 0..3 {
                assert_eq!(ten[a][b].to_f64().to_bits(), ten[b][a].to_f64().to_bits());
            }
        }
        let trace = (ten[0][0] + ten[1][1] + ten[2][2]).to_f64();
        assert!(
            (trace - 2.0 * i).abs() <= bound::<T>(2.0 * i, 32.0),
            "trace"
        );
        let h = 1.0 / 64.0;
        let at = |s: f64| {
            let q: Vec<[T; 3]> = p
                .iter()
                .zip(&v)
                .map(|(x, u)| [0, 1, 2].map(|k| x[k] + u[k] * T::from_f64(s)))
                .collect();
            moment_of_inertia(&mu, &q).unwrap().to_f64()
        };
        let fd = (at(h) - at(-h)) / (2.0 * h);
        let rate = moment_of_inertia_rate(&mu, &p, &v).unwrap().to_f64();
        assert!(
            (rate - fd).abs() <= 64.0 * eps::<T>() * i / h,
            "rate {rate} fd {fd}"
        );
        let two = T::from_f64(2.0);
        let moved: Vec<[T; 3]> = p.iter().map(|x| x.map(|c| c + two)).collect();
        let i2 = moment_of_inertia(&mu, &moved).unwrap().to_f64();
        assert!((i2 - i).abs() <= bound::<T>(i + 8.0, 32.0), "translated I");
        let t2 = inertia_tensor(&mu, &moved).unwrap();
        assert!(
            gap(&t2, &ten) <= bound::<T>(i + 8.0, 32.0),
            "translated tensor"
        );
    }

    #[test]
    fn d4_15_inertia_symmetry_trace_rate_translation_both_types() {
        inertia::<f64>();
        inertia::<f32>();
    }

    /// D4.17 two-body part: Wisdom-Holman of a pair equals one Kepler drift of the
    /// relative coordinate, within the 64 eps of the spec for the whole run.
    fn wh_two_body<T: Float>() {
        let mu = ms::<T>(&MU2);
        let mut p = vs::<T>(&P2);
        let mut v = vs::<T>(&[[0.0, -0.3, 0.0], [0.1, 0.9, 0.0]]);
        let rel = |a: &[[T; 3]]| [0, 1, 2].map(|k| a[1][k] - a[0][k]);
        let (r0, u0) = (rel(&p), rel(&v));
        let steps = 10_u32;
        wh_run(&mu, &mut p, &mut v, T::from_f64(0.1), steps);
        let total = T::from_f64(0.1) * T::from_f64(10.0);
        let [kp, kv] = r::kepler_drift(T::ONE, r0, u0, total).unwrap();
        let lim = bound::<T>(2.0, 64.0);
        let (dp, dv) = (gap(&[rel(&p)], &[kp]), gap(&[rel(&v)], &[kv]));
        assert!(dp <= lim && dv <= lim, "WH pos {dp:e} vel {dv:e}");
    }

    #[test]
    fn d4_17_wisdom_holman_two_body_kepler_both_types() {
        wh_two_body::<f64>();
        wh_two_body::<f32>();
    }

    fn kdk_comp<T: Float>(parts: &[u32], dt: f64) -> Comp<T> {
        let mu = ms::<T>(&MU2);
        let (mut p, mut v) = (vs::<T>(&P2), vs::<T>(&V2));
        let mut acc = vec![[T::ZERO; 3]; 2];
        let (mut pc, mut vc) = (vec![[T::ZERO; 3]; 2], vec![[T::ZERO; 3]; 2]);
        let h = T::from_f64(dt);
        for &n in parts {
            let corr = (pc.as_mut_slice(), vc.as_mut_slice());
            r::leapfrog_kdk_compensated(&mu, &mut p, &mut v, &mut acc, corr, T::ZERO, h, n)
                .unwrap();
        }
        (p, v, pc, vc)
    }

    fn bits<T: Float>(a: &[[T; 3]]) -> Vec<u64> {
        a.iter().flatten().map(|x| x.to_f64().to_bits()).collect()
    }

    /// D4.18 split-call part: the state and corrections of 37 + 63 steps equal 100 steps.
    fn split_calls<T: Float>() {
        let one = kdk_comp::<T>(&[100], 0.01);
        let two = kdk_comp::<T>(&[37, 63], 0.01);
        assert_eq!(bits(&one.0), bits(&two.0));
        assert_eq!(bits(&one.1), bits(&two.1));
        assert_eq!(bits(&one.2), bits(&two.2));
        assert_eq!(bits(&one.3), bits(&two.3));
    }

    #[test]
    fn d4_18_compensated_split_calls_both_types() {
        split_calls::<f64>();
        split_calls::<f32>();
    }

    /// D4.18 improvement part (f32 by the spec): 10000 steps of the circular orbit;
    /// compensated position error against the f64 KDK is at most a quarter of plain KDK's.
    #[test]
    fn d4_18_compensated_f32_improvement() {
        let (dt, n) = (0.01, 10_000_u32);
        let mut p64 = vs::<f64>(&P2);
        let mut v64 = vs::<f64>(&V2);
        let mut a64 = vec![[0.0; 3]; 2];
        r::leapfrog_kdk(&MU2, &mut p64, &mut v64, &mut a64, 0.0, dt, n).unwrap();
        let mu = ms::<f32>(&MU2);
        let (mut p, mut v) = (vs::<f32>(&P2), vs::<f32>(&V2));
        let mut a = vec![[0.0_f32; 3]; 2];
        r::leapfrog_kdk(&mu, &mut p, &mut v, &mut a, 0.0, 0.01, n).unwrap();
        let comp = kdk_comp::<f32>(&[n], dt).0;
        let (e_plain, e_comp) = (gap(&p, &p64), gap(&comp, &p64));
        assert!(
            e_comp <= 0.25 * e_plain,
            "comp {e_comp:e} plain {e_plain:e}"
        );
    }

    /// D4.20: cross antisymmetry and dot symmetry (exact: products commute and the sum
    /// order is fixed), norm^2 against dot within 4 eps, and signed stage round trips.
    fn vectors<T: Float>() {
        let a = v3::<T>([0.1, -1.0 / 3.0, 2.7]);
        let b = v3::<T>([-0.7, 0.45, 1.0 / 7.0]);
        let ab = cross(a, b).map(|x| x.to_f64().to_bits());
        let ba = cross(b, a).map(|x| (-x).to_f64().to_bits());
        assert_eq!(ab, ba, "cross antisymmetry");
        assert_eq!(dot(a, b).to_f64().to_bits(), dot(b, a).to_f64().to_bits());
        let n = norm(a).to_f64();
        let dd = dot(a, a).to_f64();
        assert!((n * n - dd).abs() <= bound::<T>(dd, 4.0), "norm^2 vs dot");
        let (mut vel, mut pos) = (vec![a, b], vec![b, a]);
        let (rate, h) = (vec![b, a], T::from_f64(0.3));
        kick(&mut vel, &rate, h);
        kick(&mut vel, &rate, -h);
        drift(&mut pos, &vel, h);
        drift(&mut pos, &vel, -h);
        let lim = bound::<T>(3.0, 4.0);
        assert!(gap(&vel, &[a, b]) <= lim, "kick round trip");
        assert!(gap(&pos, &[b, a]) <= lim, "drift round trip");
    }

    #[test]
    fn d4_20_vector_and_stage_symmetry_both_types() {
        vectors::<f64>();
        vectors::<f32>();
    }

    /// D4.6 and D3.9: compensated KDK keeps one correction state through a forward and a
    /// backward run; zero steps leaves state and corrections bit-equal.
    fn compensated<T: Float>() {
        let mu = ms::<T>(&MU3);
        let (mut p, mut v) = (vs::<T>(&P3), vs::<T>(&V3));
        let mut acc = vec![[T::ZERO; 3]; 3];
        let (mut pc, mut vc) = (acc.clone(), acc.clone());
        let (dt, steps) = (T::from_f64(0.01), 20_u32);
        for (h, n) in [(dt, steps), (-dt, steps), (dt, 0)] {
            let before = [bits(&p), bits(&v), bits(&pc), bits(&vc)];
            let corr = (pc.as_mut_slice(), vc.as_mut_slice());
            r::leapfrog_kdk_compensated(&mu, &mut p, &mut v, &mut acc, corr, T::ZERO, h, n)
                .unwrap();
            if n == 0 {
                assert_eq!(before, [bits(&p), bits(&v), bits(&pc), bits(&vc)]);
            }
        }
        let lim = bound::<T>(2.0, 50.0 * f64::from(steps));
        assert!(gap(&p, &vs::<T>(&P3)) <= lim, "compensated pos");
        assert!(gap(&v, &vs::<T>(&V3)) <= lim, "compensated vel");
    }

    #[test]
    fn d4_6_compensated_reversal_and_zero_steps_both_types() {
        compensated::<f64>();
        compensated::<f32>();
    }

    /// D4.17: 1000 steps of the hierarchical three-body row that `tests/wisdom_holman.rs`
    /// uses; the energy error is below 1e-6 and below that of leapfrog.
    fn hierarchical<T: Float>() {
        let data = include_str!("data/wisdom_holman.tsv");
        let line = data
            .lines()
            .find(|s| s.starts_with("wisdom_holman\tgiants_"));
        let row: Vec<&str> = line.unwrap().split('\t').collect();
        let list = |s: &str| -> Vec<T> {
            s.split([',', ';', ' '])
                .filter(|x| !x.is_empty())
                .map(|x| T::from_f64(x.parse().unwrap()))
                .collect()
        };
        let triples =
            |s: &str| -> Vec<[T; 3]> { list(s).chunks(3).map(|c| [c[0], c[1], c[2]]).collect() };
        let (mu, mut p, mut v) = (list(row[2]), triples(row[3]), triples(row[4]));
        assert_eq!((mu.len(), p.len(), v.len()), (3, 3, 3));
        let (mut lp, mut lv) = (p.clone(), v.clone());
        let mut acc = vec![[T::ZERO; 3]; 3];
        let dt = T::from_f64(2.0 * core::f64::consts::PI / 100.0);
        let e = |p: &[[T; 3]], v: &[[T; 3]]| energy(&mu, p, v, T::ZERO).unwrap().to_f64();
        let e0 = e(&p, &v);
        let (mut wh, mut lf) = (0.0_f64, 0.0_f64);
        for _ in 0..1000 {
            wh_run(&mu, &mut p, &mut v, dt, 1);
            wh = wh.max((e(&p, &v) - e0).abs());
            r::leapfrog_kdk(&mu, &mut lp, &mut lv, &mut acc, T::ZERO, dt, 1).unwrap();
            lf = lf.max((e(&lp, &lv) - e0).abs());
        }
        assert!(wh < 1e-6 && wh < lf, "WH {wh:e} leapfrog {lf:e} E0 {e0:e}");
    }

    #[test]
    fn d4_17_hierarchical_energy_both_types() {
        hierarchical::<f64>();
        hierarchical::<f32>();
    }

    /// D4.9 on the eccentric pair of `tests/suzuki.rs`: the energy error falls by 2^p, within
    /// a factor of two, when the step halves. f32 uses coarser steps to stay above rounding.
    fn suzuki_energy<T: Float>(rows: [(Integrator<T>, f64, u32, f64); 2]) {
        let mu = ms::<T>(&[0.6, 0.4]);
        for (run, t, n, order) in rows {
            let error = |n: u32| {
                let mut p = vs::<T>(&[[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]);
                let mut v = vs::<T>(&[[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]);
                let e0 = energy(&mu, &p, &v, T::ZERO).unwrap().to_f64();
                let mut acc = p.clone();
                let dt = T::from_f64(t / f64::from(n));
                run(&mu, &mut p, &mut v, &mut acc, T::ZERO, dt, n).unwrap();
                (energy(&mu, &p, &v, T::ZERO).unwrap().to_f64() - e0).abs()
            };
            let q = error(n) / error(2 * n);
            assert!((order / 2.0..=order * 2.0).contains(&q), "ratio {q}");
        }
    }

    #[test]
    fn d4_9_suzuki_energy_order_eccentric_both_types() {
        suzuki_energy::<f64>([(r::suzuki4, 1.0, 5, 16.0), (r::suzuki6, 1.0, 5, 64.0)]);
        suzuki_energy::<f32>([(r::suzuki4, 2.0, 4, 16.0), (r::suzuki6, 2.0, 1, 64.0)]);
    }
}

/// SVERIF-4: the functions added since 2026-12-08 (statements D1.17 to D7.12 of docs/sverif/dod.md).
/// Points: `fresh_points_added.tsv` (mpmath at 50 digits, never the crate). The bound is `k * eps *
/// scale`; the specs of these functions state no `k`, so `K_ADDED` is the verifier's choice and is
/// recorded as such in the report.
mod r5 {
    use super::*;
    use num_core::measured::Measured;
    use ricemath_nbody::batch::{
        changeover_weight_batch, changeover_weight_derivative_batch, pair_semi_major_axis_batch,
    };
    use ricemath_nbody::encounter::{
        changeover_weight_derivative_u, changeover_weight_propagate, changeover_weight_u,
        mutual_hill_radius_u,
    };
    use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
    use ricemath_nbody::timescales::{hill_radius_propagate, hill_radius_u};
    use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
    use ricemath_nbody::units::{
        henon_units_hm86, henon_units_hm86_propagate, henon_units_hm86_u, to_henon_hm86,
    };
    use ricemath_nbody::yoshida6;

    const ADDED: &str = include_str!("sverif/generated/fresh_points_added.tsv");
    const K_ADDED: f64 = 64.0;

    type Group = (Vec<f64>, Vec<(usize, f64, f64)>);

    /// Rows of one function and type, grouped by their (equal, consecutive) inputs.
    fn groups_added(ty: &str, function: &str) -> Vec<Group> {
        let mut out: Vec<Group> = Vec::new();
        for line in ADDED.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[0] != function || f[1] != ty {
                continue;
            }
            let x: Vec<f64> = f[2].split(' ').map(|s| s.parse().unwrap()).collect();
            let item = (
                f[3].parse().unwrap(),
                f[4].parse().unwrap(),
                f[5].parse().unwrap(),
            );
            match out.last_mut() {
                Some(g) if g.0 == x => g.1.push(item),
                _ => out.push((x, vec![item])),
            }
        }
        assert!(out.len() >= 3, "{function} {ty}: too few points");
        out
    }

    fn miss(bad: &mut Vec<String>, label: &str, got: f64, want: f64, scale: f64, eps: f64) {
        let tol = K_ADDED * eps * scale;
        if !matches!(
            (got - want).abs().partial_cmp(&tol),
            Some(core::cmp::Ordering::Less | core::cmp::Ordering::Equal)
        ) {
            bad.push(format!("{label}: got {got:e} want {want:e} tol {tol:e}"));
        }
    }

    fn done(bad: &[String]) {
        assert!(
            bad.is_empty(),
            "{} misses, first: {:?}",
            bad.len(),
            &bad[..bad.len().min(14)]
        );
    }

    fn count(x: f64) -> usize {
        format!("{x}").parse().unwrap()
    }

    fn t3<T: Float>(x: &[f64]) -> Vec<[T; 3]> {
        x.chunks(3)
            .map(|c| [T::from_f64(c[0]), T::from_f64(c[1]), T::from_f64(c[2])])
            .collect()
    }

    fn eps_of<T: Float>() -> f64 {
        if size_of::<T>() == 4 {
            f64::from(f32::EPSILON)
        } else {
            f64::EPSILON
        }
    }

    fn ty_of<T: Float>() -> &'static str {
        if size_of::<T>() == 4 { "f32" } else { "f64" }
    }

    fn flat<T: Float>(p: &[[T; 3]], v: &[[T; 3]]) -> Vec<f64> {
        p.iter().chain(v).flatten().map(|c| c.to_f64()).collect()
    }

    fn y6_run<T: Float>(x: &[f64], dt: f64, steps: u32) -> Result<Vec<f64>, Error> {
        let n = count(x[0]);
        let mu: Vec<T> = x[3..3 + n].iter().map(|&v| T::from_f64(v)).collect();
        let mut p = t3::<T>(&x[3 + n..3 + 4 * n]);
        let mut v = t3::<T>(&x[3 + 4 * n..]);
        let mut a = vec![[T::ZERO; 3]; n];
        yoshida6(&mu, &mut p, &mut v, &mut a, T::ZERO, T::from_f64(dt), steps)?;
        Ok(flat(&p, &v))
    }

    fn yoshida6_points<T: Float>() {
        let (ty, eps) = (ty_of::<T>(), eps_of::<T>());
        let mut bad = Vec::new();
        for (x, outs) in groups_added(ty, "yoshida6") {
            let got = y6_run::<T>(&x, x[1], u32::try_from(count(x[2])).unwrap()).unwrap();
            for (i, o, s) in outs {
                miss(&mut bad, &format!("yoshida6 {ty} {i}"), got[i], o, s, eps);
            }
        }
        done(&bad);
    }

    #[test]
    fn d2_18_yoshida6_fresh_points_f64() {
        yoshida6_points::<f64>();
    }

    #[test]
    fn d2_18_yoshida6_fresh_points_f32() {
        yoshida6_points::<f32>();
    }

    fn y6_edges<T: Float>() {
        let (ty, _) = (ty_of::<T>(), 0);
        let (x, _) = groups_added(ty, "yoshida6").remove(0);
        let start = y6_run::<T>(&x, 0.0, 0).unwrap();
        // dt = 0 and steps = 0 keep the state
        assert_eq!(y6_run::<T>(&x, 0.0, 3).unwrap(), start);
        assert_eq!(y6_run::<T>(&x, x[1], 0).unwrap(), start);
        // nonfinite dt is InvalidInput
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                invalid(&y6_run::<T>(&x, bad, 1).map(|_| ())),
                "{ty} dt {bad}"
            );
        }
        // reversal: dt then -dt returns the state within a loose multiple of eps
        let n = count(x[0]);
        let mut y = x.clone();
        let fwd = y6_run::<T>(&x, x[1], 2).unwrap();
        y[3 + n..].copy_from_slice(&fwd);
        // the reversed run needs the velocity flipped in sign of dt only: leapfrog is symmetric
        let back = y6_run::<T>(&y, -x[1], 2).unwrap();
        let scale = start.iter().fold(0.0_f64, |m, c| m.max(c.abs()));
        for (b, s) in back.iter().zip(&start) {
            assert!(
                (b - s).abs() <= 1e3 * eps_of::<T>() * scale,
                "{ty} reversal {b:e} {s:e}"
            );
        }
    }

    #[test]
    fn d3_22_yoshida6_edges_and_reversal_both_types() {
        y6_edges::<f64>();
        y6_edges::<f32>();
    }

    /// Error of a two-body run against the run with a quarter of the step (a self-convergence ratio).
    fn y6_order<T: Float>() -> f64 {
        let mu = [T::ONE, T::ZERO];
        let run = |dt: f64, steps: u32| {
            let mut p = [[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
            let mut v = [[T::ZERO; 3], [T::ZERO, T::ONE, T::ZERO]];
            let mut a = [[T::ZERO; 3]; 2];
            yoshida6(&mu, &mut p, &mut v, &mut a, T::ZERO, T::from_f64(dt), steps).unwrap();
            p[1][0].to_f64()
        };
        let (e1, e2) = (run(0.4, 4), run(0.2, 8));
        let reference = run(0.05, 32);
        (e1 - reference).abs() / (e2 - reference).abs()
    }

    #[test]
    fn d4_21_yoshida6_order_ratio_f64() {
        let ratio = y6_order::<f64>();
        assert!((32.0..=128.0).contains(&ratio), "ratio {ratio}");
    }

    fn tiled_and_tree<T: Float>() {
        let (ty, eps) = (ty_of::<T>(), eps_of::<T>());
        let mut bad = Vec::new();
        for (x, outs) in groups_added(ty, "accelerations_new") {
            let n = count(x[0]);
            let soft = T::from_f64(x[1]);
            let mu: Vec<T> = x[2..2 + n].iter().map(|&v| T::from_f64(v)).collect();
            let pos = t3::<T>(&x[2 + n..]);
            let mut direct = vec![[T::ZERO; 3]; n];
            accelerations(&mu, &pos, soft, &mut direct).unwrap();
            let mut tree_err = [0.0_f64; 2];
            for tile in [1, 2, n, n + 3] {
                let mut acc = vec![[T::ZERO; 3]; n];
                accelerations_tiled_nhp07(&mu, &pos, soft, tile, &mut acc).unwrap();
                for (i, o, s) in &outs {
                    let g = acc[i / 3][i % 3].to_f64();
                    miss(
                        &mut bad,
                        &format!("tiled {ty} tile {tile} {i}"),
                        g,
                        *o,
                        *s,
                        eps,
                    );
                    let d = direct[i / 3][i % 3].to_f64();
                    miss(
                        &mut bad,
                        &format!("tiled vs direct {ty} {i}"),
                        g,
                        d,
                        *s,
                        eps,
                    );
                }
            }
            for (k, theta) in [0.0_f64, 0.5].into_iter().enumerate() {
                let mut nodes = vec![TreeNode::<T>::EMPTY; 8 * n + 64];
                let mut order = vec![0_usize; n];
                let work = TreeWork {
                    nodes: &mut nodes,
                    order: &mut order,
                };
                let mut acc = vec![[T::ZERO; 3]; n];
                let r =
                    accelerations_tree_bh86(&mu, &pos, soft, T::from_f64(theta), work, &mut acc);
                if r.is_err() {
                    bad.push(format!("tree {ty} theta {theta}: {r:?}"));
                    continue;
                }
                for (i, o, s) in &outs {
                    let g = acc[i / 3][i % 3].to_f64();
                    if k == 0 {
                        miss(&mut bad, &format!("tree theta 0 {ty} {i}"), g, *o, *s, eps);
                    }
                    tree_err[k] = tree_err[k].max((g - o).abs() / s);
                }
            }
            if tree_err[1] > 0.2 {
                bad.push(format!("tree theta 0.5 error {:e}", tree_err[1]));
            }
        }
        done(&bad);
    }

    #[test]
    fn d2_19_d2_20_tiled_and_tree_fresh_points_both_types() {
        tiled_and_tree::<f64>();
        tiled_and_tree::<f32>();
    }

    fn tiled_edges<T: Float>() {
        let mu = [T::ONE, T::from_f64(0.5), T::from_f64(0.25)];
        let pos = t3::<T>(&[0.0, 0.0, 0.0, 1.0, 0.5, 0.2, -1.5, 0.3, 0.9]);
        let mut acc = vec![[T::ZERO; 3]; 3];
        let nan = T::from_f64(f64::NAN);
        assert!(
            accelerations_tiled_nhp07(&mu, &pos, T::ZERO, 0, &mut acc).is_err(),
            "tile 0"
        );
        assert!(
            accelerations_tiled_nhp07(&mu, &pos, nan, 2, &mut acc).is_err(),
            "NaN softening"
        );
        assert!(
            accelerations_tiled_nhp07(&mu, &pos, T::from_f64(-0.1), 2, &mut acc).is_err(),
            "negative softening"
        );
        assert!(accelerations_tiled_nhp07(&mu[..2], &pos, T::ZERO, 2, &mut acc).is_err());
        // an empty system is judged as `accelerations` judges it
        let plain_empty = accelerations::<T>(&[], &[], T::ZERO, &mut []);
        assert_eq!(
            accelerations_tiled_nhp07::<T>(&[], &[], T::ZERO, 2, &mut []).is_ok(),
            plain_empty.is_ok()
        );
        // sum mu_i a_i = 0 (Newton third law)
        accelerations_tiled_nhp07(&mu, &pos, T::from_f64(0.05), 2, &mut acc).unwrap();
        let scale: f64 = acc
            .iter()
            .flatten()
            .fold(0.0, |m, c| m.max(c.to_f64().abs()));
        for k in 0..3 {
            let s: f64 = mu
                .iter()
                .zip(&acc)
                .map(|(m, a)| m.to_f64() * a[k].to_f64())
                .sum();
            assert!(s.abs() <= 64.0 * eps_of::<T>() * scale, "momentum {s:e}");
        }
        // tree: bad theta
        for theta in [f64::NAN, -0.5, f64::INFINITY] {
            let mut nodes = vec![TreeNode::<T>::EMPTY; 100];
            let mut order = vec![0_usize; 3];
            let work = TreeWork {
                nodes: &mut nodes,
                order: &mut order,
            };
            let r = accelerations_tree_bh86(&mu, &pos, T::ZERO, T::from_f64(theta), work, &mut acc);
            assert!(r.is_err(), "theta {theta}");
        }
        // a work area that is too small
        let mut nodes = vec![TreeNode::<T>::EMPTY; 1];
        let mut order = vec![0_usize; 3];
        let work = TreeWork {
            nodes: &mut nodes,
            order: &mut order,
        };
        let r = accelerations_tree_bh86(&mu, &pos, T::ZERO, T::from_f64(0.5), work, &mut acc);
        assert!(r.is_err(), "small work");
    }

    #[test]
    fn d3_23_d3_24_tiled_and_tree_edges_both_types() {
        tiled_edges::<f64>();
        tiled_edges::<f32>();
    }

    fn meas<T: Float>(v: f64, s: f64) -> Measured<T> {
        Measured::new(T::from_f64(v), T::from_f64(s)).unwrap()
    }

    /// Check value, gradient and standard deviation of one `_u` point; `got` is `(value, std_dev)`.
    fn check_u(
        bad: &mut Vec<String>,
        label: &str,
        got: (f64, f64),
        outs: &[(usize, f64, f64)],
        eps: f64,
    ) {
        let last = outs.len() - 1;
        miss(
            bad,
            &format!("{label} value"),
            got.0,
            outs[0].1,
            outs[0].2,
            eps,
        );
        miss(
            bad,
            &format!("{label} std_dev"),
            got.1,
            outs[last].1,
            // a saturated weight has an exactly zero deviation: judge rounding noise by the value scale
            if outs[last].1 == 0.0 {
                outs[last].2.max(outs[0].2)
            } else {
                outs[last].2
            },
            eps,
        );
    }

    fn uncertain_henon<T: Float>(bad: &mut Vec<String>) {
        let (ty, eps) = (ty_of::<T>(), eps_of::<T>());
        let ud =
            |u: ricemath_nbody::uncertain::Uncertain<T>| (u.value.to_f64(), u.std_dev.to_f64());
        for (x, outs) in groups_added(ty, "henon_units_hm86_u") {
            let u = henon_units_hm86_u(
                meas::<T>(x[0], x[3]),
                meas::<T>(x[1], x[4]),
                meas::<T>(x[2], x[5]),
            )
            .unwrap();
            check_u(bad, "henon_units_hm86_u", ud(u.time.unwrap()), &outs, eps);
            let v = [x[0], x[1], x[2]].map(T::from_f64);
            let s = [x[3], x[4], x[5]].map(T::from_f64);
            let p = henon_units_hm86_propagate(v, s, None).unwrap();
            check_u(
                bad,
                "henon_units_hm86_propagate",
                ud(p.time.unwrap()),
                &outs,
                eps,
            );
            let plain = henon_units_hm86(v[0], v[1], v[2]).unwrap();
            if plain.time.to_f64().to_bits() != u.time.unwrap().value.to_f64().to_bits() {
                bad.push("henon plain time differs from _u value".into());
            }
        }
    }

    fn uncertain_points<T: Float>() {
        let (ty, eps) = (ty_of::<T>(), eps_of::<T>());
        let mut bad = Vec::new();
        let ud =
            |u: ricemath_nbody::uncertain::Uncertain<T>| (u.value.to_f64(), u.std_dev.to_f64());
        for (x, outs) in groups_added(ty, "changeover_weight_u") {
            let u = changeover_weight_u(meas::<T>(x[0], x[2]), meas::<T>(x[1], x[3])).unwrap();
            check_u(&mut bad, "changeover_weight_u", ud(u), &outs, eps);
            let vals = [T::from_f64(x[0]), T::from_f64(x[1])];
            let sds = [T::from_f64(x[2]), T::from_f64(x[3])];
            let p = changeover_weight_propagate(vals, sds, None).unwrap();
            check_u(
                &mut bad,
                "changeover_weight_propagate",
                ud(p.output),
                &outs,
                eps,
            );
            for k in 0..2 {
                miss(
                    &mut bad,
                    "changeover_weight gradient",
                    p.gradient[k].to_f64(),
                    outs[1 + k].1,
                    outs[1 + k].2.max(outs[0].2),
                    eps,
                );
            }
        }
        for (x, outs) in groups_added(ty, "changeover_weight_derivative_u") {
            let u = changeover_weight_derivative_u(meas::<T>(x[0], x[2]), meas::<T>(x[1], x[3]))
                .unwrap();
            check_u(
                &mut bad,
                "changeover_weight_derivative_u",
                ud(u),
                &outs,
                eps,
            );
        }
        for (x, outs) in groups_added(ty, "hill_radius_u") {
            let u = hill_radius_u(
                meas::<T>(x[0], x[4]),
                meas::<T>(x[1], x[5]),
                meas::<T>(x[2], x[6]),
                meas::<T>(x[3], x[7]),
            )
            .unwrap();
            check_u(&mut bad, "hill_radius_u", ud(u), &outs, eps);
            let v = [x[0], x[1], x[2], x[3]].map(T::from_f64);
            let s = [x[4], x[5], x[6], x[7]].map(T::from_f64);
            let p = hill_radius_propagate(v, s, None).unwrap();
            check_u(&mut bad, "hill_radius_propagate", ud(p.output), &outs, eps);
        }
        for (x, outs) in groups_added(ty, "mutual_hill_radius_u") {
            let m = |i: usize| meas::<T>(x[i], x[5 + i]);
            let u = mutual_hill_radius_u(m(0), m(1), m(2), m(3), m(4)).unwrap();
            check_u(&mut bad, "mutual_hill_radius_u", ud(u), &outs, eps);
        }
        uncertain_henon::<T>(&mut bad);
        done(&bad);
    }

    #[test]
    fn d2_24_d2_25_d2_26_uncertain_fresh_points_f64() {
        uncertain_points::<f64>();
    }

    #[test]
    fn d2_24_d2_25_d2_26_uncertain_fresh_points_f32() {
        uncertain_points::<f32>();
    }

    /// F9: just below the ramp start `r_crit / 10` the weight and the plain derivative are clamped to
    /// 0, so the gradient and the standard deviation of the `_u` forms must be 0 as well.
    fn below_ramp_start<T: Float>() -> Vec<String> {
        let mut bad = Vec::new();
        for ty_rc in [(1.0, 0.5), (3.7, 0.123), (20.0, 5.5e-3)] {
            for lo in [0.9999, 0.99, 0.5] {
                let rc = ty_rc.0;
                let r = T::from_f64(rc * 0.1 * lo);
                let (r_meas, crit_meas) = (
                    Measured::new(r, T::from_f64(1e-3)).unwrap(),
                    Measured::new(T::from_f64(rc), T::from_f64(1e-3)).unwrap(),
                );
                let w = changeover_weight_u(r_meas, crit_meas).unwrap();
                let d = changeover_weight_derivative_u(r_meas, crit_meas).unwrap();
                let values = [r, T::from_f64(rc)];
                let sds = [T::from_f64(1e-3); 2];
                for p in [
                    changeover_weight_propagate(values, sds, None).unwrap(),
                    ricemath_nbody::encounter::changeover_weight_derivative_propagate(
                        values, sds, None,
                    )
                    .unwrap(),
                ] {
                    assert!(
                        p.gradient
                            .iter()
                            .all(|g| g.to_f64().to_bits() == 0.0_f64.to_bits())
                    );
                    assert_eq!(p.output.std_dev.to_f64().to_bits(), 0.0_f64.to_bits());
                }
                if w.std_dev.to_f64() != 0.0 || d.std_dev.to_f64() != 0.0 || d.value.to_f64() != 0.0
                {
                    bad.push(format!(
                        "rc {rc} lo {lo}: w sd {:e} d {:e} d sd {:e}",
                        w.std_dev.to_f64(),
                        d.value.to_f64(),
                        d.std_dev.to_f64()
                    ));
                }
            }
        }
        bad
    }

    #[test]
    fn f9_changeover_u_gradient_below_ramp_start() {
        let mut bad = below_ramp_start::<f64>();
        bad.extend(below_ramp_start::<f32>());
        assert!(
            bad.is_empty(),
            "{} cases, first {:?}",
            bad.len(),
            &bad[..bad.len().min(3)]
        );
    }

    fn batch_points<T: Float>() {
        let (ty, eps) = (ty_of::<T>(), eps_of::<T>());
        let mut bad = Vec::new();
        let pts = groups_added(ty, "changeover_weight_u");
        let r: Vec<T> = pts.iter().map(|g| T::from_f64(g.0[0])).collect();
        let rc: Vec<T> = pts.iter().map(|g| T::from_f64(g.0[1])).collect();
        let mut out = vec![Ok(T::ZERO); r.len()];
        changeover_weight_batch(&r, &rc, &mut out).unwrap();
        let mut outd = vec![Ok(T::ZERO); r.len()];
        changeover_weight_derivative_batch(&r, &rc, &mut outd).unwrap();
        for (i, g) in pts.iter().enumerate() {
            miss(
                &mut bad,
                "weight batch",
                out[i].unwrap().to_f64(),
                g.1[0].1,
                1.0,
                eps,
            );
            let want = changeover_weight(r[i], rc[i]).unwrap();
            if want.to_f64().to_bits() != out[i].unwrap().to_f64().to_bits() {
                bad.push(format!("batch differs from scalar at {i}"));
            }
            let d = changeover_weight_derivative(r[i], rc[i]).unwrap();
            if d.to_f64().to_bits() != outd[i].unwrap().to_f64().to_bits() {
                bad.push(format!("derivative batch differs from scalar at {i}"));
            }
        }
        let a = groups_added(ty, "pair_semi_major_axis_new");
        let mu: Vec<T> = a.iter().map(|g| T::from_f64(g.0[0])).collect();
        let dr: Vec<[T; 3]> = a.iter().map(|g| t3::<T>(&g.0[1..4])[0]).collect();
        let dv: Vec<[T; 3]> = a.iter().map(|g| t3::<T>(&g.0[4..7])[0]).collect();
        let mut oa = vec![Ok(T::ZERO); a.len()];
        pair_semi_major_axis_batch(&mu, &dr, &dv, &mut oa).unwrap();
        for (i, g) in a.iter().enumerate() {
            miss(
                &mut bad,
                "pair_semi_major_axis_batch",
                oa[i].unwrap().to_f64(),
                g.1[0].1,
                g.1[0].2,
                eps,
            );
        }
        done(&bad);
    }

    #[test]
    fn d2_22_d2_23_batch_fresh_points_both_types() {
        batch_points::<f64>();
        batch_points::<f32>();
    }

    fn batch_edges<T: Float>() {
        let one = [T::ONE];
        let mut out = vec![Ok(T::ZERO); 2];
        assert!(
            changeover_weight_batch(&one, &one, &mut out).is_err(),
            "short or long out"
        );
        assert!(changeover_weight_batch(&one, &[T::ONE, T::ONE], &mut out[..1]).is_err());
        assert!(changeover_weight_batch::<T>(&[], &[], &mut []).is_ok());
        let nan = T::from_f64(f64::NAN);
        let mut o = vec![Ok(T::ZERO); 3];
        changeover_weight_batch(
            &[T::ONE, T::ONE, nan],
            &[T::ZERO, T::from_f64(-1.0), T::ONE],
            &mut o,
        )
        .unwrap();
        assert!(o.iter().all(Result::is_err), "per-entry errors: {o:?}");
        // range ends: weight 0 at r <= r_crit / 10, 1 at r >= r_crit; derivative 0 outside
        let rc = T::from_f64(2.0);
        assert_eq!(
            changeover_weight(T::from_f64(0.2), rc).unwrap().to_f64(),
            0.0
        );
        assert_eq!(changeover_weight(rc, rc).unwrap().to_f64(), 1.0);
        assert_eq!(changeover_weight(T::MAX, rc).unwrap().to_f64(), 1.0);
        assert_eq!(changeover_weight_derivative(rc, rc).unwrap().to_f64(), 0.0);
        let mut oa = vec![Ok(T::ZERO); 1];
        pair_semi_major_axis_batch(&one, &[[T::ONE; 3]; 2], &[[T::ONE; 3]], &mut oa).unwrap_err();
    }

    #[test]
    fn d3_26_d3_27_batch_and_changeover_edges_both_types() {
        batch_edges::<f64>();
        batch_edges::<f32>();
    }

    fn uncertain_edges<T: Float>() {
        let nan = T::from_f64(f64::NAN);
        let (a, b) = ([T::ONE, T::from_f64(2.0)], [T::from_f64(0.1); 2]);
        for sd in [
            [nan, b[1]],
            [T::from_f64(-0.1), b[1]],
            [T::from_f64(f64::INFINITY), b[1]],
        ] {
            assert!(
                changeover_weight_propagate(a, sd, None).is_err(),
                "sd {sd:?}"
            );
        }
        let bad_corr = [[T::ONE, T::from_f64(1.5)], [T::from_f64(1.5), T::ONE]];
        assert!(
            changeover_weight_propagate(a, b, Some(&bad_corr)).is_err(),
            "|rho| > 1"
        );
        let asym = [[T::ONE, T::from_f64(0.5)], [T::from_f64(0.1), T::ONE]];
        assert!(
            changeover_weight_propagate(a, b, Some(&asym)).is_err(),
            "asymmetric"
        );
        let nancorr = [[T::ONE, nan], [nan, T::ONE]];
        assert!(
            changeover_weight_propagate(a, b, Some(&nancorr)).is_err(),
            "NaN rho"
        );
        // the std_dev scales with the input std_devs, and the value is exact
        let u1 = changeover_weight_u(meas::<T>(1.0, 0.1), meas::<T>(2.0, 0.1)).unwrap();
        let u2 = changeover_weight_u(meas::<T>(1.0, 0.2), meas::<T>(2.0, 0.2)).unwrap();
        let ratio = u2.std_dev.to_f64() / u1.std_dev.to_f64();
        assert!((ratio - 2.0).abs() <= 1e-3, "ratio {ratio}");
        assert_eq!(
            u1.value.to_f64(),
            changeover_weight(T::ONE, T::from_f64(2.0))
                .unwrap()
                .to_f64()
        );
        // Henon: invalid scales
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            for pos in 0..3 {
                let mut v = [1.0, 1.0, 1.0];
                v[pos] = bad;
                let r = henon_units_hm86(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]));
                assert!(invalid(&r.map(|_| ())), "henon {v:?}");
            }
        }
        let big = henon_units_hm86(T::MAX, T::MAX, T::from_f64(1e-30));
        assert!(big.is_err() || big.unwrap().time.to_f64().is_finite());
    }

    #[test]
    fn d3_28_d3_29_d3_30_uncertain_and_henon_edges_both_types() {
        uncertain_edges::<f64>();
        uncertain_edges::<f32>();
    }

    fn henon_round_trip<T: Float>() {
        let mut mu = vec![T::from_f64(3.0), T::from_f64(1.0), T::from_f64(0.5)];
        let mut pos = t3::<T>(&[1.0, 0.2, -0.3, -2.0, 0.5, 0.1, 0.7, 0.9, 1.4]);
        let mut vel = t3::<T>(&[0.1, 0.4, 0.0, -0.3, 0.2, 0.1, 0.0, -0.6, 0.2]);
        let (mu0, pos0, vel0) = (mu.clone(), pos.clone(), vel.clone());
        let units = to_henon_hm86(&mut mu, &mut pos, &mut vel).unwrap();
        let total: f64 = mu.iter().map(|m| m.to_f64()).sum();
        assert!(
            (total - 1.0).abs() <= 8.0 * eps_of::<T>(),
            "total mass {total}"
        );
        units.to_physical(&mut pos, &mut vel).unwrap();
        let scale = pos0
            .iter()
            .flatten()
            .fold(0.0_f64, |m, c| m.max(c.to_f64().abs()));
        // the Henon form is centred, so compare relative to body 0 (translation does not matter)
        for i in 1..3 {
            for k in 0..3 {
                let (a, b) = (
                    pos[i][k].to_f64() - pos[0][k].to_f64(),
                    pos0[i][k].to_f64() - pos0[0][k].to_f64(),
                );
                assert!(
                    (a - b).abs() <= 64.0 * eps_of::<T>() * scale,
                    "pos {i}{k}: {a} {b}"
                );
            }
        }
        let vs = vel0
            .iter()
            .flatten()
            .fold(0.0_f64, |m, c| m.max(c.to_f64().abs()));
        for i in 1..3 {
            for k in 0..3 {
                let (a, b) = (
                    vel[i][k].to_f64() - vel[0][k].to_f64(),
                    vel0[i][k].to_f64() - vel0[0][k].to_f64(),
                );
                assert!(
                    (a - b).abs() <= 64.0 * eps_of::<T>() * vs,
                    "vel {i}{k}: {a} {b}"
                );
            }
        }
        assert!(mu0.iter().all(|m| m.to_f64() > 0.0));
        // errors write nothing
        let mut p = t3::<T>(&[1.0, 2.0, 3.0]);
        let mut v = t3::<T>(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let before = p.clone();
        assert!(units.to_physical(&mut p, &mut v).is_err());
        assert_eq!(p, before);
        let (mut e1, mut e2, mut e3): (Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>) = (vec![], vec![], vec![]);
        assert!(
            to_henon_hm86(&mut e1, &mut e2, &mut e3).is_err(),
            "empty system"
        );
    }

    #[test]
    fn d2_27_d3_31_d4_26_henon_round_trip_and_errors_both_types() {
        henon_round_trip::<f64>();
        henon_round_trip::<f32>();
    }

    /// Recheck 4 of the closed findings F6, F7 and F8: two inputs of the same kind as the repair row.
    fn closed_findings<T: Float>() {
        let sound = |label: &str, r: String| {
            assert!(
                !(r.contains("inf") || r.contains("NaN")),
                "F6 {label}: Ok with {r}"
            );
        };
        let max = T::MAX;
        for (mu, pos) in [
            ([T::ONE, T::ONE], [[max, T::ZERO, T::ZERO], [T::ZERO; 3]]),
            (
                [max, max],
                [[T::ONE, T::ZERO, T::ZERO], [-T::ONE, T::ZERO, T::ZERO]],
            ),
        ] {
            let vel = [[max, T::ONE, T::ZERO]; 2];
            if let Ok(v) = moment_of_inertia(&mu, &pos) {
                sound("moment_of_inertia", format!("{v:?}"));
            }
            if let Ok(v) = center_of_mass(&mu, &pos, &vel) {
                sound("center_of_mass", format!("{v:?}"));
            }
            if let Ok(v) = angular_momentum(&mu, &pos, &vel) {
                sound("angular_momentum", format!("{v:?}"));
            }
        }
        for dt in [T::MAX, -T::MAX, T::from_f64(-0.25) * T::MAX] {
            for run in [
                ricemath_nbody::yoshida4::<T>,
                ricemath_nbody::leapfrog_kdk::<T>,
                yoshida6::<T>,
            ] {
                let mut p = [[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
                let mut v = [[T::ZERO; 3], [T::ZERO, T::ONE, T::ZERO]];
                let mut a = [[T::ZERO; 3]; 2];
                let r = run(&[T::ONE, T::ZERO], &mut p, &mut v, &mut a, T::ZERO, dt, 1);
                assert!(!invalid(&r), "F7 dt {:e}: {r:?}", dt.to_f64());
            }
        }
        let c = |d: [f64; 3], w: [f64; 3], rs: f64, lim: f64| {
            let (zero, f) = ([T::ZERO; 3], |x: [f64; 3]| x.map(T::from_f64));
            linear_collision_time(zero, zero, f(d), f(w), T::from_f64(rs), T::from_f64(lim))
                .unwrap()
        };
        // tangent contact at t = 2 and at t = 3 (the start distance is not exactly representable)
        assert_eq!(
            c([-2.0, 1.0, 0.0], [1.0, 0.0, 0.0], 1.0, 4.0).map(Float::to_f64),
            Some(2.0)
        );
        let t = c([-0.3, 0.7, 0.0], [0.1, 0.0, 0.0], 0.7, 6.0).map(Float::to_f64);
        assert!(
            t.is_some_and(|t| (t - 3.0).abs() < 1e-3),
            "F8 rounded tangent {t:?}"
        );
    }

    #[test]
    fn r4_closed_findings_hold_on_other_inputs_both_types() {
        closed_findings::<f64>();
        closed_findings::<f32>();
    }

    #[test]
    fn d3_32_batch_kernel_is_stable_text() {
        let a = ricemath_nbody::batch::batch_kernel();
        assert_ne!(a, "");
        assert_eq!(a, ricemath_nbody::batch::batch_kernel());
    }
}

/// Additional boundary probes for findings that the independent report left unmeasured.
mod open_findings {
    use super::*;
    use ricemath_nbody::encounter::{
        changeover_weight_derivative_propagate, changeover_weight_derivative_u,
        changeover_weight_propagate, changeover_weight_u,
    };
    use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
    use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
    use ricemath_nbody::uncertain::{Measured, Uncertain, UncertainError};

    fn field_limits<T: Float>() {
        let tiny = T::from_f64(if size_of::<T>() == 4 {
            f64::from(f32::from_bits(1))
        } else {
            f64::from_bits(1)
        });
        for mass in [T::ONE, tiny, T::MAX] {
            for n in [0, 1, 2] {
                let mu = vec![mass; n];
                let pos = vec![[T::ZERO; 3]; n];
                for soft in [T::ZERO, T::ONE] {
                    let mut tiled = vec![[T::ZERO; 3]; n];
                    let mut tree = tiled.clone();
                    let mut nodes = vec![TreeNode::EMPTY; 80];
                    let mut order = vec![0; n];
                    let a = accelerations_tiled_nhp07(&mu, &pos, soft, 4, &mut tiled);
                    let b = accelerations_tree_bh86(
                        &mu,
                        &pos,
                        soft,
                        T::HALF,
                        TreeWork {
                            nodes: &mut nodes,
                            order: &mut order,
                        },
                        &mut tree,
                    );
                    for (result, output) in [(a, tiled), (b, tree)] {
                        if n == 0 {
                            assert!(matches!(
                                result,
                                Err(Error::InvalidInput { name: "mu", .. })
                            ));
                        } else if n == 2 && soft.to_f64().to_bits() == 0.0_f64.to_bits() {
                            assert!(matches!(result, Err(Error::NoValue { .. })));
                        } else {
                            result.unwrap();
                            assert!(
                                output
                                    .iter()
                                    .flatten()
                                    .all(|x| x.to_f64().to_bits() == 0.0_f64.to_bits())
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn d3_23_d3_24_field_limits_both_types() {
        field_limits::<f32>();
        field_limits::<f64>();
    }

    fn finite_uncertainty<T: Float>(r: Result<Uncertain<T>, UncertainError>) {
        if let Ok(u) = r {
            assert!(u.value.is_finite());
            assert!(u.std_dev.is_finite());
        }
    }

    fn uncertainty_limits<T: Float>() {
        let tiny = T::from_f64(if size_of::<T>() == 4 {
            f64::from(f32::from_bits(1))
        } else {
            f64::from_bits(1)
        });
        for value in [tiny, T::MAX] {
            for sd in [T::ZERO, tiny, T::MAX] {
                for values in [[value, T::ONE], [T::ONE, value]] {
                    let a = Measured::new(values[0], sd).unwrap();
                    let b = Measured::new(values[1], sd).unwrap();
                    finite_uncertainty(changeover_weight_u(a, b));
                    finite_uncertainty(changeover_weight_derivative_u(a, b));
                    for p in [
                        changeover_weight_propagate(values, [sd; 2], None),
                        changeover_weight_derivative_propagate(values, [sd; 2], None),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        assert!(p.gradient.iter().all(|g| g.is_finite()));
                        finite_uncertainty(Ok(p.output));
                    }
                }
            }
        }
    }

    #[test]
    fn d3_27_d3_28_changeover_extremes_both_types() {
        uncertainty_limits::<f32>();
        uncertainty_limits::<f64>();
    }

    fn other_uncertainty_limits<T: Float>() {
        use ricemath_nbody::encounter::{mutual_hill_radius_propagate, mutual_hill_radius_u};
        use ricemath_nbody::timescales::{hill_radius_propagate, hill_radius_u};
        use ricemath_nbody::units::{henon_units_hm86_propagate, henon_units_hm86_u};
        let tiny = T::from_f64(if size_of::<T>() == 4 {
            f64::from(f32::from_bits(1))
        } else {
            f64::from_bits(1)
        });
        for sd in [T::ZERO, tiny, T::MAX] {
            for value in [tiny, T::MAX] {
                let m = |v| Measured::new(v, sd).unwrap();
                for i in 0..4 {
                    let mut v = [T::ONE, T::HALF, T::ONE, T::ONE];
                    v[i] = value;
                    finite_uncertainty(hill_radius_u(m(v[0]), m(v[1]), m(v[2]), m(v[3])));
                    if let Ok(p) = hill_radius_propagate(v, [sd; 4], None) {
                        assert!(p.gradient.iter().all(|g| g.is_finite()));
                        finite_uncertainty(Ok(p.output));
                    }
                }
                for i in 0..5 {
                    let mut v = [T::ONE; 5];
                    v[i] = value;
                    finite_uncertainty(mutual_hill_radius_u(
                        m(v[0]),
                        m(v[1]),
                        m(v[2]),
                        m(v[3]),
                        m(v[4]),
                    ));
                    if let Ok(p) = mutual_hill_radius_propagate(v, [sd; 5], None) {
                        assert!(p.gradient.iter().all(|g| g.is_finite()));
                        finite_uncertainty(Ok(p.output));
                    }
                }
            }
            for value in [
                T::ZERO,
                -T::ONE,
                T::from_f64(f64::NAN),
                T::from_f64(f64::INFINITY),
                tiny,
                T::MAX,
            ] {
                for i in 0..3 {
                    let mut v = [T::ONE; 3];
                    v[i] = value;
                    let m = |v| Measured::new(v, sd).unwrap();
                    for units in [
                        henon_units_hm86_u(m(v[0]), m(v[1]), m(v[2])),
                        henon_units_hm86_propagate(v, [sd; 3], None),
                    ] {
                        if value <= T::ZERO || !value.is_finite() {
                            assert!(matches!(
                                units,
                                Err(UncertainError::Plain(Error::InvalidInput { .. }))
                            ));
                        } else if let Ok(u) = units {
                            for field in [u.mass, u.length, u.time].into_iter().flatten() {
                                finite_uncertainty(Ok(field));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn d3_28_d3_30_hill_and_henon_uncertainty_extremes_both_types() {
        other_uncertainty_limits::<f32>();
        other_uncertainty_limits::<f64>();
    }

    fn batch_monotonicity<T: Float>() {
        use ricemath_nbody::batch::{changeover_weight_batch, changeover_weight_derivative_batch};
        let radii: Vec<T> = (0..=120_u16).map(|i| T::from(i) / T::from(100)).collect();
        let rc = vec![T::ONE; radii.len()];
        let mut weights = vec![Ok(T::ZERO); radii.len()];
        let mut derivs = weights.clone();
        changeover_weight_batch(&radii, &rc, &mut weights).unwrap();
        changeover_weight_derivative_batch(&radii, &rc, &mut derivs).unwrap();
        let values: Vec<f64> = weights.iter().map(|w| w.unwrap().to_f64()).collect();
        assert!(values.iter().all(|&w| (0.0..=1.0).contains(&w)));
        assert!(values.windows(2).all(|w| w[0] <= w[1]));
        // In the interior, h=0.01 gives O(h^2) truncation. Exclude the seams
        // where the relative error is ill-conditioned as the derivative vanishes.
        for i in 20..90 {
            let fd = (values[i + 1] - values[i - 1]) / 0.02;
            let d = derivs[i].unwrap().to_f64();
            assert!((d - fd).abs() <= 5e-3 * d.abs(), "{i}: {d} {fd}");
        }
    }

    #[test]
    fn d4_25_batch_monotonicity_and_derivative_both_types() {
        batch_monotonicity::<f32>();
        batch_monotonicity::<f64>();
    }
}

/// Additional split-map and unit-contract evidence for the retained F3 finding.
mod split_and_units {
    use super::*;
    use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
    use ricemath_nbody::units::{UnitSystem, henon_units_hm86, to_henon_hm86};

    fn hybrid_reference<T: Float>(ty: &str) {
        for line in include_str!("sverif/generated/hybrid_split.tsv")
            .lines()
            .filter(|l| l.starts_with(ty))
        {
            let c: Vec<_> = line.split('\t').collect();
            let dt = T::from_f64(c[1].parse().unwrap());
            let steps = c[2].parse().unwrap();
            let x: Vec<f64> = c[3]
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect();
            let want: Vec<f64> = c[4]
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect();
            let scale: f64 = c[5].parse().unwrap();
            let mu: Vec<T> = x[..3].iter().map(|&v| T::from_f64(v)).collect();
            let vectors = |a: usize| -> Vec<[T; 3]> {
                x[a..a + 9]
                    .chunks_exact(3)
                    .map(|v| [T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2])])
                    .collect()
            };
            for dll in [false, true] {
                let (mut p, mut v) = (vectors(3), vectors(12));
                let (mut q, mut w, mut close) = (p.clone(), v.clone(), vec![false; 3]);
                let work = HybridWork {
                    q: &mut q,
                    v: &mut w,
                    close: &mut close,
                };
                let rc = [T::from_f64(1.0 / 128.0); 3];
                if dll {
                    hybrid_dll98(
                        &mu,
                        &mut p,
                        &mut v,
                        &rc,
                        work,
                        dt,
                        steps,
                        Shells {
                            levels: 4,
                            substeps: 3,
                            ratio: T::HALF,
                        },
                    )
                } else {
                    hybrid_c99(&mu, &mut p, &mut v, &rc, work, dt, steps, 8)
                }
                .unwrap();
                // 256 eps permits roundoff accumulated by four split steps and their
                // Kepler solves; this bounds a map, not second-order trajectory error.
                for (got, expected) in flat_state(&p, &v).iter().zip(&want) {
                    assert!(
                        (got - expected).abs() <= 256.0 * T::EPSILON.to_f64() * scale,
                        "{ty} dll={dll} steps={steps}: {got} != {expected}"
                    );
                }
            }
        }
    }

    #[test]
    fn d1_20_d2_21_hybrid_independent_split_map_both_types() {
        hybrid_reference::<f32>("f32");
        hybrid_reference::<f64>("f64");
    }

    fn unit_contracts<T: Float>() {
        let t = T::from_f64;
        let (mut mu, mut p, mut v) = (
            [t(2.0), t(2.0)],
            [[t(-1.0), T::ZERO, T::ZERO], [T::ONE, T::ZERO, T::ZERO]],
            [[T::ZERO; 3]; 2],
        );
        let unit = to_henon_hm86(&mut mu, &mut p, &mut v).unwrap();
        let tol = 64.0 * T::EPSILON.to_f64();
        assert!((mu.iter().map(|x| x.to_f64()).sum::<f64>() - 1.0).abs() <= tol);
        assert!((energy(&mu, &p, &v, T::ZERO).unwrap().to_f64() + 0.25).abs() <= tol);
        // Here M=4, E=-2, hence the specified virial length M²/(4|E|)=2.
        assert!((unit.length.to_f64() - 2.0).abs() <= tol);
        // G = L³/(M T²) = 1 in the returned numerical units.
        let g = unit.length.to_f64().powi(3) / (unit.mass.to_f64() * unit.time.to_f64().powi(2));
        assert!((g - 1.0).abs() <= tol);
        let physical = henon_units_hm86(t(4.0), t(2.0), t(2.0)).unwrap();
        assert!((physical.time.to_f64() - 1.0).abs() <= tol);
        for inverse in [false, true] {
            let u = UnitSystem {
                length: if inverse { T::HALF } else { t(2.0) },
                mass: T::ONE,
                time: T::ONE,
            };
            let (mut p, mut v) = ([[T::MAX, T::ONE, T::ZERO]], [[T::ONE; 3]]);
            let before = (p, v);
            let result = if inverse {
                u.from_physical(&mut p, &mut v)
            } else {
                u.to_physical(&mut p, &mut v)
            };
            assert!(matches!(result, Err(Error::NoValue { .. })));
            assert_eq!((p, v), before);
        }
        for invalid in [T::ZERO, t(-1.0), t(f64::NAN), t(f64::INFINITY)] {
            let (mut mu, mut p, mut v) =
                ([invalid; 2], [[t(-1.0); 3], [T::ONE; 3]], [[T::ZERO; 3]; 2]);
            let before = (p, v);
            assert!(to_henon_hm86(&mut mu, &mut p, &mut v).is_err());
            assert_eq!((p, v), before);
        }
    }

    #[test]
    fn d3_31_d4_26_henon_normalization_and_atomic_overflow_both_types() {
        unit_contracts::<f32>();
        unit_contracts::<f64>();
    }
}
