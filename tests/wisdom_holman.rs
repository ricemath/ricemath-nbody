//! Given/When/Then properties and generated Wisdom-Holman reference replay.
use ricemath_nbody::jacobi::{kepler_drift, wisdom_holman};

use ricemath_nbody::{Error, Float, energy, leapfrog_kdk};

fn kepler_and_reversal<T: Float>() {
    let mu = [T::ONE, T::from_f64(0.001)];
    let initial_p = [[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
    let initial_v = [[T::ZERO; 3], [T::ZERO, T::from_f64(1.1), T::ZERO]];
    let (mut p, mut v) = (initial_p, initial_v);
    let dt = T::from_f64(0.1);
    let expected = kepler_drift(mu[0] + mu[1], p[1], v[1], dt).unwrap();
    let (mut a, mut jp, mut jv) = (p, p, p);
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, 1).unwrap();
    for ((x, y), e) in p[1]
        .into_iter()
        .chain(v[1])
        .zip(p[0].into_iter().chain(v[0]))
        .zip(expected.into_iter().flatten())
    {
        assert!((x - y - e).abs().to_f64() < 64.0 * T::EPSILON.to_f64() * 1.1);
    }
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, -dt, 1).unwrap();
    for (x, y) in p
        .into_iter()
        .chain(v)
        .flatten()
        .zip(initial_p.into_iter().chain(initial_v).flatten())
    {
        assert!((x - y).abs().to_f64() < 1000.0 * T::EPSILON.to_f64() * 1.1);
    }
}

/// Given either precision, when a two-body step runs, then Kepler equivalence and reversal hold.
#[test]
fn two_body_kepler_and_reversal() {
    kepler_and_reversal::<f64>();
    kepler_and_reversal::<f32>();
}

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
        "short_pos" => p.truncate(1),
        "nan_pos" => p[0][0] = T::from_f64(f64::NAN),
        "short_vel" => v.truncate(1),
        "nan_vel" => v[0][0] = T::from_f64(f64::NAN),
        "short_acc" => a.truncate(1),
        "nan_dt" => dt = T::from_f64(f64::NAN),
        "short_jpos" => jp.truncate(1),
        "short_jvel" => jv.truncate(1),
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
        let dt = T::from_f64(row[4].parse().unwrap());
        let steps = row[5].parse().unwrap();
        wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, steps).unwrap();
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
