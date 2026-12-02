//! Replay and property tests for hybrid changeover functions.
use ricemath_nbody::encounter::{
    changeover_weight, changeover_weight_derivative, mutual_hill_radius,
};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>(data: &str, expected: (usize, usize)) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 8);
        let args: Vec<T> = row[2]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let actual = match row[0] {
            "changeover_weight" => changeover_weight(args[0], args[1]),
            "changeover_weight_derivative" => changeover_weight_derivative(args[0], args[1]),
            "mutual_hill_radius" => mutual_hill_radius(args[0], args[1], args[2], args[3], args[4]),
            _ => panic!("unknown function {}", row[0]),
        };
        if row[3] != "-" {
            let error = match actual.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::NoValue { .. } => "NoValue".to_owned(),
                other => other.to_string(),
            };
            assert_eq!(row[3], error, "{}", row[1]);
            counts.1 += 1;
        } else {
            let y = actual.unwrap().to_f64();
            let oracle: f64 = row[4].parse().unwrap();
            let scale: f64 = row[5].parse().unwrap();
            let k: f64 = row[6].parse().unwrap();
            assert!(
                (y - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
                "{}: {y} vs {oracle}; bound {}",
                row[1],
                k * T::EPSILON.to_f64() * scale
            );
            counts.0 += 1;
        }
    }
    assert_eq!(counts, expected);
}

#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/changeover.tsv"), (156, 98));
    replay::<f32>(include_str!("data/changeover_f32.tsv"), (156, 98));
}

fn properties<T: Float>() {
    let eps = T::EPSILON;
    for i in 0..=10 {
        let y = T::from(i) / T::from(10);
        let r = T::from_f64(0.1) + T::from_f64(0.9) * y;
        let k = changeover_weight(r, T::ONE).unwrap();
        assert!(k >= T::ZERO && k <= T::ONE);
        if i > 0 {
            let prev = changeover_weight(
                T::from_f64(0.1) + T::from_f64(0.9) * T::from(i - 1) / T::from(10),
                T::ONE,
            )
            .unwrap();
            assert!(k >= prev);
        }
        let complement =
            changeover_weight(T::from_f64(0.1) + T::from_f64(0.9) * (T::ONE - y), T::ONE).unwrap();
        assert!((k + complement - T::ONE).abs() <= T::from(8) * eps);
    }
    assert_eq!(
        changeover_weight(T::from_f64(0.1), T::ONE)
            .unwrap()
            .to_f64()
            .to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        changeover_weight(T::ONE, T::ONE)
            .unwrap()
            .to_f64()
            .to_bits(),
        1.0_f64.to_bits()
    );
    if T::MANTISSA_DIGITS > 24 {
        for y in [0.15_f64, 0.23, 0.37, 0.5, 0.62, 0.77, 0.84, 0.91, 0.97] {
            let x = T::from_f64(y);
            let h = T::from_f64(1e-4);
            let fd = (changeover_weight(x + h, T::ONE).unwrap()
                - changeover_weight(x - h, T::ONE).unwrap())
                / (T::TWO * h);
            let d = changeover_weight_derivative(x, T::ONE).unwrap();
            assert!((d - fd).abs() <= T::from_f64(1e-6) * d.abs().max(T::ONE));
        }
    }
    let a = mutual_hill_radius(T::from(4), T::from(4), T::from(2), T::ZERO, T::from(3)).unwrap();
    let b = (T::from(2) / T::from(9)).cbrt() * T::from(4);
    assert!((a - b).abs() <= T::from(4) * eps * b.abs());
}

#[test]
fn monotonic_symmetric_derivative_and_hill_properties() {
    properties::<f64>();
    properties::<f32>();
}
