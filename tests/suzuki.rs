//! Suzuki compositions: generated O/X replay and independent properties.
use ricemath_nbody::composition::{suzuki4, suzuki6};
use ricemath_nbody::{Error, Float};

type Step<T = f64> =
    fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}

fn system<T: Float>(data: &str, name: &str) -> (Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>) {
    let prefix = format!("# system\t{name}\t");
    let values = data.lines().find_map(|s| s.strip_prefix(&prefix)).unwrap();
    let (mut mu, mut p, mut v) = (Vec::new(), Vec::new(), Vec::new());
    let b: Vec<T> = values
        .split(',')
        .filter(|s| !s.is_empty())
        .map(number)
        .collect();
    for body in b.chunks_exact(7) {
        mu.push(body[0]);
        p.push([body[1], body[2], body[3]]);
        v.push([body[4], body[5], body[6]]);
    }
    (mu, p, v)
}

fn replay<T: Float>(data: &str) {
    let (mut counts, mut previous, mut output, mut result) =
        ([0; 3], String::new(), Vec::new(), Ok(()));
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, args, sys, index, error, o, scale, k, x]: [&str; 10] =
            fields.try_into().unwrap();
        let key = format!("{function}:{case}");
        if key != previous {
            let (mu, mut p, mut v) = system::<T>(data, sys);
            let mut a = vec![[T::NAN; 3]; mu.len()];
            for (name, array) in [("pos", &mut p), ("vel", &mut v), ("acc", &mut a)] {
                if case == format!("short_{name}") {
                    array.pop();
                }
            }
            let step: Step<T> = match function {
                "suzuki4" => suzuki4,
                "suzuki6" => suzuki6,
                _ => panic!("unknown function"),
            };
            let args: Vec<_> = args.split(',').collect();
            let (soft, dt, steps) = (number(args[0]), number(args[1]), args[2].parse().unwrap());
            result = step(&mu, &mut p, &mut v, &mut a, soft, dt, steps);
            output = p
                .iter()
                .zip(&v)
                .flat_map(|(p, v)| p.iter().chain(v))
                .copied()
                .collect();
            previous = key;
        }
        counts[0] += 1;
        if error != "-" {
            counts[1] += 1;
            match &result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"))
                }
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                other => panic!("{case} expected {error}, got {other:?}"),
            }
            continue;
        }
        assert!(result.is_ok(), "{case}: {result:?}");
        let y = output[index.parse::<usize>().unwrap()].to_f64();
        let (o, scale, k) = (number::<f64>(o), number::<f64>(scale), number::<f64>(k));
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{function} {case} {index}: {y} vs {o}, bound {bound}"
        );
        if x != "-" {
            let x = number::<f64>(x);
            assert!((o - x).abs() <= 0.05 * scale + 1e-300);
            assert!((y - x).abs() <= bound + (o - x).abs());
            counts[2] += 1;
        }
    }
    assert!(
        counts[0] > 1000 && counts[1] == 24 && counts[2] > 500,
        "{counts:?}"
    );
    // Free drift integrates the weight sum, including the merged end drifts.
    for step in [suzuki4::<T>, suzuki6::<T>] {
        let (mut p, mut v, mut a) = ([[T::ZERO; 3]], [[T::ONE; 3]], [[T::ZERO; 3]]);
        step(&[T::ONE], &mut p, &mut v, &mut a, T::ZERO, T::ONE, 1).unwrap();
        assert!(
            p.iter()
                .flatten()
                .all(|x| (*x - T::ONE).abs() <= T::from(4) * T::EPSILON)
        );
    }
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
            (expected / 2.0..=expected * 2.0).contains(&ratio),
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
        let initial = initial_p.iter().chain(&initial_v).flatten();
        assert!(
            p.iter()
                .chain(&v)
                .flatten()
                .zip(initial)
                .all(|(y, o)| (y - o).abs() < 1e-12)
        );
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
        // A zero step validates inputs but skips even a coincident force evaluation.
        let mut zero = [[0.0; 3]; 2];
        step(
            &[1.0, 1.0],
            &mut zero,
            &mut [[0.0; 3]; 2],
            &mut [[f64::NAN; 3]; 2],
            0.0,
            0.0,
            1,
        )?;
    }
    Ok(())
}
