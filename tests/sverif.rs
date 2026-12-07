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
    replay_frames::<T>(ty, eps);
    replay_encounters::<T>(ty, eps);
    replay_pairs::<T>(ty, eps);
    replay_inertia::<T>(ty, eps);
}

type State<T> = (usize, Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>);

/// Splits `n, mu (n), pos (3 n), vel (3 n)`.
fn state<T: Float>(x: &[f64]) -> State<T> {
    let n: usize = format!("{}", x[0]).parse().unwrap();
    let mu = x[1..=n].iter().map(|&v| T::from_f64(v)).collect();
    let pos = triples::<T>(&x[1 + n..=4 * n]);
    let vel = triples::<T>(&x[1 + 4 * n..]);
    (n, mu, pos, vel)
}

fn pick<T: Float>(n: usize, idx: usize, pos: &[[T; 3]], vel: &[[T; 3]]) -> f64 {
    let (arr, k) = if idx < 3 * n {
        (pos, idx)
    } else {
        (vel, idx - 3 * n)
    };
    arr[k / 3][k % 3].to_f64()
}

fn vec3<T: Float>(x: &[f64]) -> [T; 3] {
    [T::from_f64(x[0]), T::from_f64(x[1]), T::from_f64(x[2])]
}

fn replay_frames<T: Float>(ty: &str, eps: f64) {
    for (x, idx, o, s) in rows(ty, "to_center_of_mass_frame") {
        let (n, mu, mut pos, mut vel) = state::<T>(&x);
        to_center_of_mass_frame(&mu, &mut pos, &mut vel).unwrap();
        within(pick(n, idx, &pos, &vel), o, s, eps);
    }
    for (x, idx, o, s) in rows(ty, "to_jacobi") {
        let (n, mu, pos, vel) = state::<T>(&x);
        let (mut jp, mut jv) = (vec![[T::ZERO; 3]; n], vec![[T::ZERO; 3]; n]);
        to_jacobi(&mu, &pos, &vel, &mut jp, &mut jv).unwrap();
        within(pick(n, idx, &jp, &jv), o, s, eps);
    }
    for (x, idx, o, s) in rows(ty, "from_jacobi") {
        let (n, mu, pos, vel) = state::<T>(&x);
        let (mut bp, mut bv) = (vec![[T::ZERO; 3]; n], vec![[T::ZERO; 3]; n]);
        from_jacobi(&mu, &pos, &vel, &mut bp, &mut bv).unwrap();
        within(pick(n, idx, &bp, &bv), o, s, eps);
    }
}

fn replay_encounters<T: Float>(ty: &str, eps: f64) {
    let t = T::from_f64;
    for (x, idx, o, s) in rows(ty, "closest_pair") {
        let n: usize = format!("{}", x[0]).parse().unwrap();
        let (i, j, d) = closest_pair(&triples::<T>(&x[1..=3 * n])).unwrap();
        match idx {
            0 => assert_eq!(i.to_string(), format!("{o}")),
            1 => assert_eq!(j.to_string(), format!("{o}")),
            _ => within(d.to_f64(), o, s, eps),
        }
    }
    for (x, idx, o, s) in rows(ty, "linear_closest_approach") {
        let got = linear_closest_approach(
            vec3::<T>(&x[0..3]),
            vec3::<T>(&x[3..6]),
            vec3::<T>(&x[6..9]),
            vec3::<T>(&x[9..12]),
            t(x[12]),
        )
        .unwrap();
        within(got[idx].to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "linear_collision_time") {
        let got = linear_collision_time(
            vec3::<T>(&x[0..3]),
            vec3::<T>(&x[3..6]),
            vec3::<T>(&x[6..9]),
            vec3::<T>(&x[9..12]),
            t(x[12]),
            t(x[13]),
        )
        .unwrap();
        if o.is_nan() {
            assert!(got.is_none(), "expected no contact, got {got:?}");
        } else {
            within(got.expect("contact expected").to_f64(), o, s, eps);
        }
    }
    for (x, _, o, s) in rows(ty, "virial_ratio") {
        let n: usize = format!("{}", x[0]).parse().unwrap();
        let mu: Vec<T> = x[2..2 + n].iter().map(|&v| t(v)).collect();
        let v = virial_ratio(
            &mu,
            &triples::<T>(&x[2 + n..2 + 4 * n]),
            &triples::<T>(&x[2 + 4 * n..]),
            t(x[1]),
        )
        .unwrap();
        within(v.to_f64(), o, s, eps);
    }
}

fn replay_pairs<T: Float>(ty: &str, eps: f64) {
    let t = T::from_f64;
    for (x, _, o, s) in rows(ty, "changeover_weight") {
        within(
            changeover_weight(t(x[0]), t(x[1])).unwrap().to_f64(),
            o,
            s,
            eps,
        );
    }
    for (x, _, o, s) in rows(ty, "changeover_weight_derivative") {
        let d = changeover_weight_derivative(t(x[0]), t(x[1])).unwrap();
        within(d.to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "mutual_hill_radius") {
        let h = mutual_hill_radius(t(x[0]), t(x[1]), t(x[2]), t(x[3]), t(x[4])).unwrap();
        within(h.to_f64(), o, s, eps);
    }
    for (x, idx, o, s) in rows(ty, "merge_pair") {
        let (mu, p, v) = merge_pair(
            t(x[0]),
            vec3::<T>(&x[1..4]),
            vec3::<T>(&x[4..7]),
            t(x[7]),
            vec3::<T>(&x[8..11]),
            vec3::<T>(&x[11..14]),
        )
        .unwrap();
        let got = match idx {
            0 => mu.to_f64(),
            1..=3 => p[idx - 1].to_f64(),
            _ => v[idx - 4].to_f64(),
        };
        within(got, o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "pair_semi_major_axis") {
        let a = pair_semi_major_axis(t(x[0]), vec3::<T>(&x[1..4]), vec3::<T>(&x[4..7])).unwrap();
        within(a.to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "pair_eccentricity") {
        let e = pair_eccentricity(t(x[0]), vec3::<T>(&x[1..4]), vec3::<T>(&x[4..7])).unwrap();
        within(e.to_f64(), o, s, eps);
    }
}

fn replay_inertia<T: Float>(ty: &str, eps: f64) {
    for (x, _, o, s) in rows(ty, "moment_of_inertia") {
        let (_, mu, pos, _) = state::<T>(&x);
        within(moment_of_inertia(&mu, &pos).unwrap().to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "moment_of_inertia_rate") {
        let (_, mu, pos, vel) = state::<T>(&x);
        within(
            moment_of_inertia_rate(&mu, &pos, &vel).unwrap().to_f64(),
            o,
            s,
            eps,
        );
    }
    for (x, idx, o, s) in rows(ty, "inertia_tensor") {
        let (_, mu, pos, _) = state::<T>(&x);
        let m = inertia_tensor(&mu, &pos).unwrap();
        within(m[idx / 3][idx % 3].to_f64(), o, s, eps);
    }
    for (x, _, o, s) in rows(ty, "min_pair_period") {
        let (_, mu, pos, vel) = state::<T>(&x);
        within(
            min_pair_period(&mu, &pos, &vel).unwrap().to_f64(),
            o,
            s,
            eps,
        );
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
#[ignore = "F3 D2: integrator families (leapfrog, composition, suzuki, kepler_drift, wisdom_holman) still lack fresh f64/f32 oracle rows"]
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

fn invalid<V: core::fmt::Debug>(r: &Result<V, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

fn no_value<V: core::fmt::Debug>(r: &Result<V, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

#[test]
fn closed_form_domain_edges() {
    let o = [0.0_f64; 3];
    let x = [1.0_f64, 0.0, 0.0];
    // collision: invalid radius sum and interval, equal velocities, overlap at the start
    assert!(invalid(&linear_collision_time(o, o, x, o, -1.0, 1.0)));
    assert!(invalid(&linear_collision_time(o, o, x, o, 1.0, -1.0)));
    assert_eq!(linear_collision_time(o, o, x, o, 0.5, 9.0).unwrap(), None);
    assert_eq!(
        linear_collision_time(o, o, x, o, 2.0, 9.0).unwrap(),
        Some(0.0)
    );
    // closest approach: negative interval is invalid, one body has no pair
    assert!(invalid(&linear_closest_approach(o, o, x, o, -1.0)));
    assert!(invalid(&closest_pair(&[o])));
    // changeover: radius and critical radius domains
    assert!(invalid(&changeover_weight(-1.0_f64, 1.0)));
    assert!(invalid(&changeover_weight(1.0_f64, 0.0)));
    assert!(invalid(&changeover_weight_derivative(1.0_f64, -1.0)));
    // mutual Hill radius: central mass must be positive; two test particles give zero
    assert!(invalid(&mutual_hill_radius(1.0_f64, 2.0, 0.0, 0.0, 0.0)));
    assert_eq!(
        mutual_hill_radius(1.0_f64, 2.0, 0.0, 0.0, 1.0).unwrap(),
        0.0
    );
    // merge: two test particles have no combined mass
    assert!(no_value(&merge_pair(0.0_f64, o, o, 0.0, x, o)));
}

#[test]
fn closed_form_domain_edges_pairs_and_frames() {
    let o = [0.0_f64; 3];
    let x = [1.0_f64, 0.0, 0.0];
    // pair elements: a zero separation is invalid
    assert!(invalid(&pair_semi_major_axis(1.0_f64, o, x)));
    assert!(invalid(&pair_eccentricity(1.0_f64, o, x)));
    // an unbound pair has no period, and test particles alone have no potential
    assert!(no_value(&min_pair_period(
        &[1.0_f64, 1.0],
        &[o, x],
        &[o, [0.0, 9.0, 0.0]]
    )));
    assert!(no_value(&virial_ratio(
        &[0.0_f64, 0.0],
        &[o, x],
        &[o, x],
        0.0
    )));
    // Jacobi coordinates need a first body with positive mu
    let mut a = [o; 2];
    let mut b = [o; 2];
    assert!(invalid(&to_jacobi(
        &[0.0_f64, 1.0],
        &[o, x],
        &[o, x],
        &mut a,
        &mut b
    )));
    assert!(invalid(&from_jacobi(
        &[0.0_f64, 1.0],
        &[o, x],
        &[o, x],
        &mut a,
        &mut b
    )));
    // an empty-mass frame has no centre of mass
    let (mut p, mut v) = ([o, x], [o, x]);
    assert!(no_value(&to_center_of_mass_frame(
        &[0.0_f64, 0.0],
        &mut p,
        &mut v
    )));
    assert!(invalid(&moment_of_inertia(&[1.0_f64], &[o, x])));
    assert!(no_value(&moment_of_inertia_rate(
        &[0.0_f64, 0.0],
        &[o, x],
        &[o, x]
    )));
    assert!(no_value(&inertia_tensor(&[0.0_f64, 0.0], &[o, x])));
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
