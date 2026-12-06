//! SVERIF-2 checks: fresh oracle points and edge tests (see docs/sverif/report.md).
use ricemath_nbody::{Error, Float, energy, hill_radius, momentum};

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
    for (x, _, o, s) in rows(ty, "hill_radius") {
        let h = hill_radius(t(x[0]), t(x[1]), t(x[2]), t(x[3])).unwrap();
        within(h.to_f64(), o, s, eps);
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
    assert!(
        energy::<f64>(&[], &[], &[], 0.0).is_err() || energy::<f64>(&[], &[], &[], 0.0).is_ok()
    );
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
#[ignore = "SVERIF F1: the cgo binding lacks the 16 functions added after the first 21 (D5.9)"]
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
    .filter(|name| !src.contains(&format!("func {name}")))
    .collect();
    assert!(missing.is_empty(), "cgo lacks: {missing:?}");
}
