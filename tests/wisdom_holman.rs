//! Given/When/Then properties and generated Wisdom-Holman reference replay.
use ricemath_nbody::jacobi::{kepler_drift, wisdom_holman};

/// Given two bodies, when one step runs, then the relative orbit matches Kepler drift.
#[test]
fn two_body_kepler_equivalence() {
    let mu = [1.0_f64, 0.001];
    let mut p = [[0.0; 3], [1.0, 0.0, 0.0]];
    let mut v = [[0.1, -0.2, 0.03], [0.1, 0.9, 0.03]];
    let expected = kepler_drift(1.001, p[1], [0.0, 1.1, 0.0], 0.1).unwrap();
    let (mut a, mut jp, mut jv) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, 0.1, 1).unwrap();
    for ((x, y), e) in p[1].into_iter().zip(p[0]).zip(expected[0]) {
        assert!((x - y - e).abs() < 64.0 * f64::EPSILON);
    }
    for ((x, y), e) in v[1].into_iter().zip(v[0]).zip(expected[1]) {
        assert!((x - y - e).abs() < 64.0 * f64::EPSILON);
    }
}

/// Given f32 states, when a Kepler step and its reverse run, then both bounds hold.
#[test]
fn f32_kepler_and_reversal() {
    let mu = [1.0_f32, 0.001];
    let initial_p = [[0.1, -0.2, 0.03], [1.1, 0.1, -0.07]];
    let initial_v = [[0.02, 0.01, -0.03], [-0.08, 1.11, 0.07]];
    let (mut p, mut v) = (initial_p, initial_v);
    let relative_p = core::array::from_fn(|i| p[1][i] - p[0][i]);
    let relative_v = core::array::from_fn(|i| v[1][i] - v[0][i]);
    let expected = kepler_drift(mu[0] + mu[1], relative_p, relative_v, 0.1).unwrap();
    let (mut a, mut jp, mut jv) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, 0.1, 1).unwrap();
    for ((x, y), e) in p[1].into_iter().zip(p[0]).zip(expected[0]) {
        assert!((x - y - e).abs() < 64.0 * f32::EPSILON * 1.2);
    }
    for ((x, y), e) in v[1].into_iter().zip(v[0]).zip(expected[1]) {
        assert!((x - y - e).abs() < 64.0 * f32::EPSILON * 1.2);
    }
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, -0.1, 1).unwrap();
    for (x, y) in p
        .into_iter()
        .chain(v)
        .flatten()
        .zip(initial_p.into_iter().chain(initial_v).flatten())
    {
        assert!((x - y).abs() < 1000.0 * f32::EPSILON * 1.2);
    }
}

/// Given zero work or an invalid scratch length, when called, then state bits stay intact.
#[test]
fn zero_steps_and_validation_preserve_state() {
    let mu = [1.0_f64, 0.001];
    let initial_p = [[-0.0, 0.0, 0.0], [1.0, -0.0, 0.0]];
    let initial_v = [[-0.0; 3], [0.0, 1.0, -0.0]];
    for (dt, steps) in [(0.1, 0), (0.0, 10), (-0.0, 1)] {
        let (mut p, mut v) = (initial_p, initial_v);
        let (mut a, mut jp, mut jv) = ([[f64::NAN; 3]; 2], [[f64::NAN; 3]; 2], [[f64::NAN; 3]; 2]);
        wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, steps).unwrap();
        assert_eq!(
            p.map(|r| r.map(f64::to_bits)),
            initial_p.map(|r| r.map(f64::to_bits))
        );
        assert_eq!(
            v.map(|r| r.map(f64::to_bits)),
            initial_v.map(|r| r.map(f64::to_bits))
        );
    }
    let (mut p, mut v) = (initial_p, initial_v);
    let (mut a, mut jp, mut jv) = ([[2.0; 3]; 2], [[3.0; 3]; 1], [[4.0; 3]; 2]);
    assert!(matches!(
        wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, 0.1, 1),
        Err(Error::InvalidInput { name: "jpos", .. })
    ));
    assert_eq!(
        a.map(|r| r.map(f64::to_bits)),
        [[2.0_f64; 3]; 2].map(|r| r.map(f64::to_bits))
    );
    assert_eq!(
        p.map(|r| r.map(f64::to_bits)),
        initial_p.map(|r| r.map(f64::to_bits))
    );
    assert_eq!(
        v.map(|r| r.map(f64::to_bits)),
        initial_v.map(|r| r.map(f64::to_bits))
    );
}

use ricemath_nbody::{Error, Float, energy, leapfrog_kdk};

fn numbers<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .map(|x| T::from_f64(x.parse().unwrap()))
        .collect()
}

fn vectors<T: Float>(text: &str) -> Vec<[T; 3]> {
    numbers::<T>(text)
        .chunks_exact(3)
        .map(|s| [s[0], s[1], s[2]])
        .collect()
}

fn error_case<T: Float>(case: &str) -> Error {
    let mut mu = vec![T::ONE, T::from_f64(0.001)];
    let mut p = vec![[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
    let mut v = vec![[T::ZERO; 3], [T::ZERO, T::ONE, T::ZERO]];
    let (mut a, mut jp, mut jv) = (p.clone(), p.clone(), p.clone());
    let mut dt = T::from_f64(0.01);
    match case {
        "empty" => mu.clear(),
        "negative_mu" => mu[1] = -T::ONE,
        "nan_mu" => mu[1] = T::from_f64(f64::NAN),
        "central_zero" => mu[0] = T::ZERO,
        "short_pos" => {
            p.pop();
        }
        "nan_pos" => p[0][0] = T::from_f64(f64::NAN),
        "short_vel" => {
            v.pop();
        }
        "nan_vel" => v[0][0] = T::from_f64(f64::NAN),
        "short_acc" => {
            a.pop();
        }
        "nan_dt" => dt = T::from_f64(f64::NAN),
        "short_jpos" => {
            jp.pop();
        }
        "short_jvel" => {
            jv.pop();
        }
        "collision" => p[1] = p[0],
        "inner_zero" => {
            mu.push(T::ZERO);
            p.push([T::ONE / T::TWO, T::ZERO, T::ZERO]);
            v.push([T::ZERO; 3]);
            mu[1] = T::ONE;
            a.push([T::ZERO; 3]);
            jp.push([T::ZERO; 3]);
            jv.push([T::ZERO; 3]);
        }
        "overflow" => {
            mu[0] = T::from_f64(if T::EPSILON.to_f64() < 1e-10 {
                1e308
            } else {
                3e38
            });
            mu[1] = mu[0];
        }
        _ => panic!("unknown case {case}"),
    }
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, 1).unwrap_err()
}

fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row[0], "wisdom_holman");
        let row = &row[1..];
        if row[6] != "-" {
            let actual = match error_case::<T>(row[0]) {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::NoValue { .. } => "NoValue".to_owned(),
                other => other.to_string(),
            };
            assert_eq!(actual, row[6], "{}", row[0]);
            counts.1 += 1;
            continue;
        }
        let mu = numbers::<T>(row[1]);
        let (mut p, mut v) = (vectors::<T>(row[2]), vectors::<T>(row[3]));
        let (mut a, mut jp, mut jv) = (p.clone(), p.clone(), p.clone());
        wisdom_holman(
            &mu,
            &mut p,
            &mut v,
            &mut a,
            &mut jp,
            &mut jv,
            T::from_f64(row[4].parse().unwrap()),
            row[5].parse().unwrap(),
        )
        .unwrap();
        let bound =
            row[8].parse::<f64>().unwrap() * row[9].parse::<f64>().unwrap() * T::EPSILON.to_f64();
        let actual: Vec<_> = p
            .into_iter()
            .zip(v)
            .flat_map(|(p, v)| p.into_iter().chain(v))
            .collect();
        let o = numbers::<f64>(row[7]);
        let x = numbers::<f64>(row[10]);
        assert_eq!(actual.len(), o.len());
        for ((y, o), x) in actual.into_iter().zip(o).zip(x) {
            assert!(
                (y.to_f64() - o).abs() <= bound,
                "{}: {} vs {o}; bound {bound}",
                row[0],
                y.to_f64()
            );
            assert!((y.to_f64() - x).abs() <= 0.05 * row[8].parse::<f64>().unwrap() + bound);
        }
        counts.0 += 1;
    }
    assert_eq!(counts, (20, 15));
}

/// Given generated rows, when the map runs, then all O bounds, X checks and errors hold.
#[test]
fn generated_f64_and_f32_rows() {
    replay::<f64>(include_str!("data/wisdom_holman.tsv"));
    replay::<f32>(include_str!("data/wisdom_holman_f32.tsv"));
}

fn giants() -> ([f64; 3], [[f64; 3]; 3], [[f64; 3]; 3]) {
    (
        [1.0, 0.001, 0.0003],
        [[0.0; 3], [1.0, 0.0, 0.0], [1.84, 0.0, 0.0]],
        [
            [0.0; 3],
            [0.0, 1.001_f64.sqrt(), 0.0],
            [0.0, (1.0003_f64 / 1.84).sqrt(), 0.0],
        ],
    )
}

/// Given three bodies, when 1000 steps run, then energy error beats leapfrog and stays below 1e-6.
#[test]
fn energy_error_and_time_reversal() {
    let (mu, initial_p, initial_v) = giants();
    let (mut p, mut v) = (initial_p, initial_v);
    let (mut a, mut jp, mut jv) = ([[0.0; 3]; 3], [[0.0; 3]; 3], [[0.0; 3]; 3]);
    let dt = 2.0 * core::f64::consts::PI / 100.0;
    let e0 = energy(&mu, &p, &v, 0.0).unwrap();
    let mut max_error = 0.0_f64;
    for _ in 0..1000 {
        wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, 1).unwrap();
        max_error = max_error.max((energy(&mu, &p, &v, 0.0).unwrap() - e0).abs());
    }
    let (mut lp, mut lv) = (initial_p, initial_v);
    let mut lf_error = 0.0_f64;
    for _ in 0..1000 {
        leapfrog_kdk(&mu, &mut lp, &mut lv, &mut a, 0.0, dt, 1).unwrap();
        lf_error = lf_error.max((energy(&mu, &lp, &lv, 0.0).unwrap() - e0).abs());
    }
    assert!(
        max_error < 1e-6 && max_error < lf_error,
        "{max_error} vs {lf_error}"
    );
    let (mut p, mut v) = (initial_p, initial_v);
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, 10).unwrap();
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, -dt, 10).unwrap();
    for (x, y) in p
        .into_iter()
        .chain(v)
        .flatten()
        .zip(initial_p.into_iter().chain(initial_v).flatten())
    {
        assert!((x - y).abs() < 1e3 * f64::EPSILON * 1.84);
    }
}
