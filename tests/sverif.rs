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
#[ignore = "F3 D2.1-D2.15: 27 spec functions lack fresh f64/f32 oracle rows"]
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
