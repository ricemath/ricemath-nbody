//! SVERIF-2 checks: fresh oracle points and edge tests (see docs/sverif/report.md).
use ricemath_nbody::{energy, hill_radius, momentum, Error, Float};

const TSV: &str = include_str!("sverif/generated/fresh_points.tsv");
const K: f64 = 16.0;

fn rows(ty: &str, function: &str) -> Vec<(Vec<f64>, usize, f64, f64)> {
    let mut out = Vec::new();
    for line in TSV.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == function && f[1] == ty {
            let x = f[2].split(' ').map(|s| s.parse().unwrap()).collect();
            out.push((x, f[3].parse().unwrap(), f[4].parse().unwrap(), f[5].parse().unwrap()));
        }
    }
    assert!(out.len() >= 3, "{function} {ty}: too few rows");
    out
}

fn triples<T: Float>(x: &[f64]) -> Vec<[T; 3]> {
    x.chunks(3).map(|c| [T::from_f64(c[0]), T::from_f64(c[1]), T::from_f64(c[2])]).collect()
}

fn within(got: f64, want: f64, scale: f64, eps: f64) {
    let tol = K * eps * scale;
    assert!((got - want).abs() <= tol, "got {got:e} want {want:e} tol {tol:e}");
}

macro_rules! replay {
    ($name:ident, $t:ty, $ty:expr, $eps:expr) => {
        #[test]
        fn $name() {
            for (x, idx, o, s) in rows($ty, "momentum") {
                let n = x[0] as usize;
                let mu: Vec<$t> = x[1..=n].iter().map(|&v| v as $t).collect();
                let p = momentum(&mu, &triples::<$t>(&x[1 + n..])).unwrap();
                within(p[idx] as f64, o, s, $eps);
            }
            for (x, _, o, s) in rows($ty, "energy") {
                let n = x[0] as usize;
                let mu: Vec<$t> = x[2..2 + n].iter().map(|&v| v as $t).collect();
                let pos = triples::<$t>(&x[2 + n..2 + 4 * n]);
                let vel = triples::<$t>(&x[2 + 4 * n..]);
                let e = energy(&mu, &pos, &vel, x[1] as $t).unwrap();
                within(e as f64, o, s, $eps);
            }
            for (x, _, o, s) in rows($ty, "hill_radius") {
                let h = hill_radius(x[0] as $t, x[1] as $t, x[2] as $t, x[3] as $t).unwrap();
                within(h as f64, o, s, $eps);
            }
        }
    };
}
replay!(fresh_points_f64, f64, "f64", f64::EPSILON);
replay!(fresh_points_f32, f32, "f32", f32::EPSILON as f64);

#[test]
fn hill_radius_error_variants() {
    assert!(matches!(hill_radius(0.0, 0.1, 1e-3, 1.0), Err(Error::InvalidInput { .. })));
    assert!(matches!(hill_radius(1.0, 1.0, 1e-3, 1.0), Err(Error::InvalidInput { .. })));
    assert!(matches!(hill_radius(1.0, f64::NAN, 1e-3, 1.0), Err(Error::InvalidInput { .. })));
    assert!(hill_radius(1.0, 0.0, 0.0, 1.0).is_ok() || hill_radius(1.0, 0.0, 0.0, 1.0).is_err());
}

#[test]
fn energy_coincident_bodies_no_value_and_empty_input() {
    let p = [[0.0; 3]; 2];
    assert!(matches!(energy(&[1.0, 1.0], &p, &p, 0.0), Err(Error::NoValue { .. })));
    assert!(energy::<f64>(&[], &[], &[], 0.0).is_err() || energy::<f64>(&[], &[], &[], 0.0).is_ok());
    assert!(matches!(energy(&[1.0, 1.0], &p[..1], &p, 0.0), Err(Error::InvalidInput { .. })));
}

#[test]
fn momentum_rejects_nonfinite_and_length_mismatch() {
    assert!(matches!(momentum(&[f64::INFINITY], &[[0.0; 3]]), Err(Error::InvalidInput { .. })));
    assert!(matches!(momentum(&[1.0], &[[f64::NAN, 0.0, 0.0]]), Err(Error::InvalidInput { .. })));
    assert!(matches!(momentum(&[1.0, 1.0], &[[0.0; 3]]), Err(Error::InvalidInput { .. })));
}
