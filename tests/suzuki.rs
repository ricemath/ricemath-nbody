//! Suzuki compositions: generated O/X replay and independent properties.

use ricemath_nbody::composition::{suzuki4, suzuki6};
use ricemath_nbody::{Error, Float};

type Step<T = f64> =
    fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

#[test]
fn weights_sum_to_one() -> Result<(), Error> {
    free_drift::<f32>()?;
    free_drift::<f64>()
}

fn free_drift<T: Float>() -> Result<(), Error> {
    for step in [suzuki4::<T>, suzuki6::<T>] {
        let (mut p, mut v, mut a) = ([[T::ZERO; 3]], [[T::ONE; 3]], [[T::ZERO; 3]]);
        step(&[T::ONE], &mut p, &mut v, &mut a, T::ZERO, T::ONE, 1)?;
        for x in p.iter().flatten() {
            assert!((*x - T::ONE).abs() <= T::from(4) * T::EPSILON);
        }
    }
    Ok(())
}

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}

fn system<T: Float>(data: &str, name: &str) -> (Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>) {
    let source = data
        .lines()
        .find(|s| s.starts_with(&format!("# system\t{name}\t")))
        .unwrap();
    let values = source.split('\t').nth(2).unwrap();
    let b: Vec<T> = if values.is_empty() {
        Vec::new()
    } else {
        values.split(',').map(number).collect()
    };
    let (mut mu, mut p, mut v) = (Vec::new(), Vec::new(), Vec::new());
    for body in b.chunks_exact(7) {
        mu.push(body[0]);
        p.push([body[1], body[2], body[3]]);
        v.push([body[4], body[5], body[6]]);
    }
    (mu, p, v)
}

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    let mut previous = String::new();
    let mut output = Vec::new();
    let mut result = Ok(());
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        let key = format!("{}:{}", f[0], f[1]);
        if key != previous {
            let (mu, mut p, mut v) = system::<T>(data, f[3]);
            let mut a = vec![[T::NAN; 3]; mu.len()];
            for (name, array) in [("pos", &mut p), ("vel", &mut v), ("acc", &mut a)] {
                if f[1] == format!("short_{name}") {
                    array.pop();
                }
            }
            let step: Step<T> = match f[0] {
                "suzuki4" => suzuki4,
                "suzuki6" => suzuki6,
                _ => panic!("unknown function"),
            };
            let args: Vec<_> = f[2].split(',').collect();
            result = step(
                &mu,
                &mut p,
                &mut v,
                &mut a,
                number(args[0]),
                number(args[1]),
                args[2].parse().unwrap(),
            );
            output = p
                .iter()
                .zip(&v)
                .flat_map(|(p, v)| p.iter().chain(v))
                .copied()
                .collect();
            previous = key;
        }
        counts[0] += 1;
        if f[5] != "-" {
            counts[1] += 1;
            match &result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[5], "NoValue"),
                other => panic!("{} expected {}, got {other:?}", f[1], f[5]),
            }
            continue;
        }
        assert!(result.is_ok(), "{}: {result:?}", f[1]);
        let y = output[f[4].parse::<usize>().unwrap()].to_f64();
        let o: f64 = f[6].parse().unwrap();
        let scale: f64 = f[7].parse().unwrap();
        let k: f64 = f[8].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{} {} index {}: {y} vs {o}, bound {bound}",
            f[0],
            f[1],
            f[4]
        );
        if f[9] != "-" {
            let x: f64 = f[9].parse().unwrap();
            assert!((o - x).abs() <= 0.05 * scale + 1e-300);
            assert!((y - x).abs() <= bound + (o - x).abs());
            counts[2] += 1;
        }
    }
    assert!(
        counts[0] > 1000 && counts[1] == 24 && counts[2] > 500,
        "{counts:?}"
    );
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/suzuki.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/suzuki_f32.tsv"));
}

fn energy_error(step: Step, dt: f64, steps: u32) -> f64 {
    let mu = [0.6, 0.4];
    let mut p = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]];
    let mut v = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]];
    let initial = ricemath_nbody::gravity::energy(&mu, &p, &v, 0.0).unwrap();
    step(&mu, &mut p, &mut v, &mut [[0.0; 3]; 2], 0.0, dt, steps).unwrap();
    (ricemath_nbody::gravity::energy(&mu, &p, &v, 0.0).unwrap() - initial).abs()
}

#[test]
fn energy_error_order() {
    let cases: [(Step, f64); 2] = [(suzuki4, 16.0), (suzuki6, 64.0)];
    for (step, expected) in cases {
        let ratio = energy_error(step, 0.2, 5) / energy_error(step, 0.1, 10);
        assert!(
            ratio >= expected / 2.0 && ratio <= expected * 2.0,
            "ratio {ratio}"
        );
    }
}

#[test]
fn time_reversal() -> Result<(), Error> {
    for step in [suzuki4::<f64>, suzuki6::<f64>] {
        let initial_p = [[0.0; 3], [1.0, 0.0, 0.0]];
        let initial_v = [[0.0; 3], [0.0, 0.8, 0.1]];
        let (mut p, mut v, mut a) = (initial_p, initial_v, [[0.0; 3]; 2]);
        step(&[1.0, 0.001], &mut p, &mut v, &mut a, 0.0, 0.05, 20)?;
        step(&[1.0, 0.001], &mut p, &mut v, &mut a, 0.0, -0.05, 20)?;
        for (y, o) in p
            .iter()
            .chain(&v)
            .flatten()
            .zip(initial_p.iter().chain(&initial_v).flatten())
        {
            assert!((y - o).abs() < 1e-12);
        }
    }
    Ok(())
}

#[test]
fn validation_and_zero_steps_preserve_state() -> Result<(), Error> {
    for step in [suzuki4::<f64>, suzuki6::<f64>] {
        let (mut p, mut v, mut a) = ([[0.25; 3]], [[-0.5; 3]], [[7.0; 3]]);
        for (dt, steps) in [(0.0, 10), (0.1, 0)] {
            step(&[1.0], &mut p, &mut v, &mut a, 0.0, dt, steps)?;
            for (array, expected) in [(&p, 0.25_f64), (&v, -0.5), (&a, 7.0)] {
                assert!(
                    array
                        .iter()
                        .flatten()
                        .all(|x| x.to_bits() == expected.to_bits())
                );
            }
        }
        for (soft, dt, name) in [(-1.0, f64::NAN, "softening"), (0.0, f64::NAN, "dt")] {
            assert!(matches!(step(&[1.0], &mut p, &mut v, &mut a, soft, dt, 0),
                Err(Error::InvalidInput { name: got, .. }) if got == name));
            assert_eq!(p[0][0].to_bits(), 0.25_f64.to_bits());
        }
        // A zero step checks inputs but skips even a coincident force evaluation.
        step(
            &[1.0, 1.0],
            &mut [[0.0; 3]; 2],
            &mut [[0.0; 3]; 2],
            &mut [[f64::NAN; 3]; 2],
            0.0,
            0.0,
            1,
        )?;
    }
    Ok(())
}
