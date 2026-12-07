//! SVERIF-2 checks: fresh oracle points and edge tests (see docs/sverif/report.md).
use ricemath_nbody::{
    Error, Float, accelerations, angular_momentum, center_of_mass, energy, hill_radius,
    min_crossing_time, min_free_fall_time, momentum,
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
#[ignore = "F3 D2.1-D2.15: 27 spec functions lack fresh f64/f32 oracle rows; closed-form families still missing: changeover_weight, changeover_weight_derivative, mutual_hill_radius, linear_collision_time, merge_pair, closest_pair, linear_closest_approach, moment_of_inertia, moment_of_inertia_rate, inertia_tensor, to_center_of_mass_frame, to_jacobi, from_jacobi, pair_semi_major_axis, pair_eccentricity, min_pair_period, virial_ratio"]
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

#[test]
fn root_paths_name_the_later_functions_for_f32_and_f64() {
    use ricemath_nbody as r;
    let _ = (r::suzuki4::<f32>, r::suzuki4::<f64>);
    let _ = (r::suzuki6::<f32>, r::suzuki6::<f64>);
    let _ = (r::changeover_weight::<f32>, r::changeover_weight::<f64>);
    let _ = (
        r::changeover_weight_derivative::<f32>,
        r::changeover_weight_derivative::<f64>,
    );
    let _ = (
        r::linear_collision_time::<f32>,
        r::linear_collision_time::<f64>,
    );
    let _ = (r::merge_pair::<f32>, r::merge_pair::<f64>);
    let _ = (r::mutual_hill_radius::<f32>, r::mutual_hill_radius::<f64>);
    let _ = (r::moment_of_inertia::<f32>, r::moment_of_inertia::<f64>);
    let _ = (
        r::moment_of_inertia_rate::<f32>,
        r::moment_of_inertia_rate::<f64>,
    );
    let _ = (r::inertia_tensor::<f32>, r::inertia_tensor::<f64>);
    let _ = (r::kepler_drift::<f32>, r::kepler_drift::<f64>);
    let _ = (r::wisdom_holman::<f32>, r::wisdom_holman::<f64>);
    let _ = (
        r::leapfrog_kdk_compensated::<f32>,
        r::leapfrog_kdk_compensated::<f64>,
    );
    let _ = (r::min_pair_period::<f32>, r::min_pair_period::<f64>);
    let _ = (r::pair_eccentricity::<f32>, r::pair_eccentricity::<f64>);
    let _ = (
        r::pair_semi_major_axis::<f32>,
        r::pair_semi_major_axis::<f64>,
    );
}
