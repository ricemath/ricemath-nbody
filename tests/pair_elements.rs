//! Pair element oracle replay and independent properties.
use ricemath_nbody::jacobi::kepler_drift;
use ricemath_nbody::timescales::{min_pair_period, pair_eccentricity, pair_semi_major_axis};
use ricemath_nbody::vector::scale;
use ricemath_nbody::{Error, Float};

fn vectors<T: Float>(s: &str) -> Vec<[T; 3]> {
    s.split(';')
        .map(|v| {
            v.split(',')
                .map(|x| T::from_f64(x.parse().unwrap()))
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect()
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    let mut errors = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 10);
        let mu: Vec<T> = row[2]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let p = vectors(row[3]);
        let v = vectors(row[4]);
        let (i, got) = match row[0] {
            "pair_semi_major_axis" => (0, pair_semi_major_axis(mu[0], p[0], v[0])),
            "pair_eccentricity" => (1, pair_eccentricity(mu[0], p[0], v[0])),
            "min_pair_period" => (2, min_pair_period(&mu, &p, &v)),
            other => panic!("unknown function {other}"),
        };
        counts[i] += 1;
        if row[5] == "-" {
            let y = got.unwrap().to_f64();
            let o: f64 = row[6].parse().unwrap();
            let s: f64 = row[7].parse().unwrap();
            let k: f64 = row[8].parse().unwrap();
            let x: f64 = row[9].parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * s;
            assert!(
                (y - o).abs() <= bound,
                "{} {}: {y} vs {o}, bound {bound}",
                row[0],
                row[1]
            );
            assert!((y - x).abs() <= bound + 0.05 * s);
        } else {
            let error = match got.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::NoValue { .. } => "NoValue".to_owned(),
                other => other.to_string(),
            };
            assert_eq!(error, row[5], "{} {}", row[0], row[1]);
            errors += 1;
        }
    }
    assert!(counts.into_iter().all(|n| n >= 10));
    assert!(errors >= 10);
}

/// Given generated rows, when evaluated in both types, then O bounds, X and errors hold.
#[test]
fn generated_rows() {
    replay::<f64>(include_str!("data/pair_elements.tsv"));
    replay::<f32>(include_str!("data/pair_elements_f32.tsv"));
}

fn properties<T: Float>() {
    let r = [T::ONE, T::ZERO, T::ZERO];
    let tol = T::from(256) * T::EPSILON;
    for speed in [1.0, 1.2, 1.4, 1.7] {
        let v = [T::ZERO, T::from_f64(speed), T::ZERO];
        let a = pair_semi_major_axis(T::ONE, r, v).unwrap();
        let e = pair_eccentricity(T::ONE, r, v).unwrap();
        if speed.to_bits() == 1.0_f64.to_bits() {
            assert!((a - T::ONE).abs() <= tol);
            assert!(e <= tol);
        }
        for dt in [-0.1, 0.1] {
            let [q, w] = kepler_drift(T::ONE, r, v, T::from_f64(dt)).unwrap();
            assert!((pair_semi_major_axis(T::ONE, q, w).unwrap() - a).abs() <= tol * a.abs());
            assert!((pair_eccentricity(T::ONE, q, w).unwrap() - e).abs() <= tol);
        }
        let q = scale(T::from(4), r);
        let w = scale(T::HALF, v);
        assert!(
            (pair_semi_major_axis(T::ONE, q, w).unwrap() - T::from(4) * a).abs() <= tol * a.abs()
        );
        assert!((pair_eccentricity(T::ONE, q, w).unwrap() - e).abs() <= tol);
        if a > T::ZERO {
            let p = min_pair_period(&[T::ONE, T::ZERO], &[[T::ZERO; 3], r], &[[T::ZERO; 3], v])
                .unwrap();
            let big = min_pair_period(&[T::ONE, T::ZERO], &[[T::ZERO; 3], q], &[[T::ZERO; 3], w])
                .unwrap();
            assert!((big - T::from(8) * p).abs() <= tol * p);
        }
    }
}

/// Given orbital states, when drifted or scaled, then Kepler invariants and scaling hold.
#[test]
fn drift_and_scaling() {
    properties::<f64>();
    properties::<f32>();
}

/// Given multiple bound pairs, when searched, then the shortest period wins regardless of body order.
#[test]
fn multiple_pairs_and_validation() {
    let mu = [1.0_f64, 0.0, 0.0];
    let p = [[0.0; 3], [4.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let v = [[0.0; 3], [0.0, 0.5, 0.0], [0.0, 1.0, 0.0]];
    let period = min_pair_period(&mu, &p, &v).unwrap();
    assert!((period - core::f64::consts::TAU).abs() <= 4.0 * f64::EPSILON);
    for order in [[2, 0, 1], [1, 2, 0]] {
        assert_eq!(
            period.to_bits(),
            min_pair_period(
                &order.map(|i| mu[i]),
                &order.map(|i| p[i]),
                &order.map(|i| v[i])
            )
            .unwrap()
            .to_bits()
        );
    }
    assert!(matches!(
        min_pair_period::<f64>(&[], &[], &[]),
        Err(Error::InvalidInput { name: "mu", .. })
    ));
    assert!(matches!(
        min_pair_period(&mu, &p[..2], &v),
        Err(Error::InvalidInput { name: "pos", .. })
    ));
    assert!(matches!(
        min_pair_period(&mu, &p, &v[..2]),
        Err(Error::InvalidInput { name: "vel", .. })
    ));
    for f in [pair_semi_major_axis::<f64>, pair_eccentricity::<f64>] {
        assert!(matches!(
            f(0.0, [0.0; 3], [f64::NAN; 3]),
            Err(Error::InvalidInput {
                name: "mu_pair",
                ..
            })
        ));
        assert!(matches!(
            f(1.0, [0.0; 3], [f64::NAN; 3]),
            Err(Error::InvalidInput { name: "dr", .. })
        ));
        assert!(matches!(
            f(1.0, [1e-200, 0.0, 0.0], [0.0; 3]),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            f(1.0, [1e200, 0.0, 0.0], [1e200; 3]),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Given degenerate or extreme systems, when evaluated, then invalid inputs and absent values remain distinct.
#[test]
fn degenerate_systems() {
    edge_cases::<f64>();
    edge_cases::<f32>();
    input_errors::<f64>();
    input_errors::<f32>();
}

fn edge_cases<T: Float>() {
    let zero = [T::ZERO; 3];
    let r = [T::ONE, T::ZERO, T::ZERO];
    let v = [T::ZERO, T::ONE, T::ZERO];
    for mu in [[T::ZERO; 2], [T::ONE, T::ZERO]] {
        assert!(matches!(
            min_pair_period(&mu, &[zero; 2], &[zero; 2]),
            Err(Error::NoValue { .. })
        ));
    }
    // A positive-mass radial pair at rest is bound even though its eccentricity is one.
    let radial = min_pair_period(&[T::ONE, T::ZERO], &[zero, r], &[zero; 2]).unwrap();
    assert!(radial > T::ZERO);
    assert!((pair_eccentricity(T::ONE, r, zero).unwrap() - T::ONE).abs() <= T::EPSILON);
    // A zero-mass coincident pair is skipped while either test particle orbits the primary.
    let period =
        min_pair_period(&[T::ONE, T::ZERO, T::ZERO], &[zero, r, r], &[zero, v, v]).unwrap();
    assert!((period - T::TAU).abs() <= T::from(4) * T::EPSILON);
    assert!(matches!(
        min_pair_period(&[T::MAX; 2], &[zero, r], &[zero, v]),
        Err(Error::NoValue { .. })
    ));
    let huge = [T::MAX, T::ZERO, T::ZERO];
    assert!(matches!(
        min_pair_period(&[T::ONE, T::ZERO], &[zero, huge], &[zero, v]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        min_pair_period(&[T::ONE, T::ZERO], &[zero, r], &[zero, huge]),
        Err(Error::NoValue { .. })
    ));
}

fn input_errors<T: Float>() {
    let r = [T::ONE, T::ZERO, T::ZERO];
    let v = [T::ZERO, T::ONE, T::ZERO];
    for f in [pair_semi_major_axis::<T>, pair_eccentricity::<T>] {
        for mass in [-T::ONE, T::NAN, T::MAX + T::MAX] {
            assert!(matches!(
                f(mass, r, v),
                Err(Error::InvalidInput {
                    name: "mu_pair",
                    ..
                })
            ));
        }
        assert!(matches!(
            f(T::ONE, r, [T::NAN; 3]),
            Err(Error::InvalidInput { name: "dv", .. })
        ));
        assert!(matches!(
            f(T::ONE, [T::NAN; 3], [T::NAN; 3]),
            Err(Error::InvalidInput { name: "dr", .. })
        ));
    }
}
