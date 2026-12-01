//! Generated Kepler replay and independent conservation properties.

use ricemath_nbody::jacobi::kepler_drift;

#[test]
fn zero_step_preserves_input_bits() {
    let p = [1.0_f64, -0.0, 0.0];
    let v = [0.0_f64, 1.0, -0.0];
    let [q, w] = kepler_drift(1.0, p, v, 0.0).unwrap();
    assert_eq!(q.map(f64::to_bits), p.map(f64::to_bits));
    assert_eq!(w.map(f64::to_bits), v.map(f64::to_bits));
    let p = [1.0_f32, -0.0, 0.0];
    let v = [0.0_f32, 1.0, -0.0];
    let [q, w] = kepler_drift(1.0, p, v, -0.0).unwrap();
    assert_eq!(q.map(f32::to_bits), p.map(f32::to_bits));
    assert_eq!(w.map(f32::to_bits), v.map(f32::to_bits));
}

use ricemath_nbody::vector::{cross, dot, norm};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>(data: &str, expected: (usize, usize, usize)) {
    let mut counts = (0, 0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 10);
        assert_eq!(row[0], "kepler_drift");
        let a: Vec<T> = row[2]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let actual = kepler_drift(a[0], [a[1], a[2], a[3]], [a[4], a[5], a[6]], a[7]);
        if row[5] != "-" {
            let error = match actual.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::NoValue { .. } => "NoValue".to_owned(),
                other => other.to_string(),
            };
            assert_eq!(row[5], error, "{}", row[1]);
            counts.1 += 1;
            continue;
        }
        let state = actual.unwrap();
        let index: usize = row[4].parse().unwrap();
        let y = state.into_iter().flatten().nth(index).unwrap().to_f64();
        let oracle: f64 = row[6].parse().unwrap();
        let scale: f64 = row[7].parse().unwrap();
        let k: f64 = row[8].parse().unwrap();
        assert!(
            (y - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
            "{} index {index}: {y} vs {oracle}, bound {}",
            row[1],
            k * T::EPSILON.to_f64() * scale
        );
        if row[9] != "-" {
            let x: f64 = row[9].parse().unwrap();
            assert!((y - x).abs() <= (0.05 + k * T::EPSILON.to_f64()) * scale);
            counts.2 += 1;
        }
        counts.0 += 1;
    }
    assert_eq!(counts, expected);
}

/// Given generated cases, when drift runs, then O bounds, X checks and error names hold.
#[test]
fn generated_f64_and_f32_rows() {
    replay::<f64>(include_str!("data/kepler_drift.tsv"), (228, 13, 228));
    replay::<f32>(include_str!("data/kepler_drift_f32.tsv"), (234, 12, 234));
}

fn properties<T: Float>() {
    for eccentricity in [0.0, 0.5, 0.9, 0.999, 1.0, 1.5, 5.0] {
        let pos = [T::ONE, T::ZERO, T::ZERO];
        let vel = [T::ZERO, T::from_f64(1.0 + eccentricity).sqrt(), T::ZERO];
        for time in [0.001, -0.001, 0.1, -0.1] {
            let dt = T::from_f64(time);
            let [q, w] = kepler_drift(T::ONE, pos, vel, dt).unwrap();
            let tolerance = T::from(64) * T::EPSILON;
            let energy = dot(vel, vel) * T::HALF - T::ONE / norm(pos);
            let next_energy = dot(w, w) * T::HALF - T::ONE / norm(q);
            assert!((energy - next_energy).abs() <= tolerance);
            for (a, b) in cross(pos, vel).into_iter().zip(cross(q, w)) {
                assert!((a - b).abs() <= tolerance * T::from(4));
            }
            let [back_p, back_v] = kepler_drift(T::ONE, q, w, -dt).unwrap();
            for (a, b) in [pos, vel]
                .into_iter()
                .flatten()
                .zip([back_p, back_v].into_iter().flatten())
            {
                assert!((a - b).abs() <= tolerance * T::from(4));
            }
            // Unit initial radius and transverse velocity expose f, g, fd and gd.
            let [f, gy, _] = q;
            let [fd, gdy, _] = w;
            let [_, speed, _] = vel;
            let determinant = f * (gdy / speed) - fd * (gy / speed);
            assert!((determinant - T::ONE).abs() <= tolerance);
        }
    }
}

/// Given both types and all conics, when drifting, then invariants and reversal hold.
#[test]
fn conserved_quantities_reversal_and_determinant() {
    properties::<f64>();
    properties::<f32>();
}

/// Given existing systems, when a signed drift is reversed, then all coordinates return.
#[test]
fn existing_systems_and_radial_motion() {
    for name in ["kepler", "binary", "planets", "chain5"] {
        let line = include_str!("fixtures/systems.tsv")
            .lines()
            .find(|s| s.split('\t').next() == Some(name))
            .unwrap();
        let bodies: Vec<f64> = line
            .split('\t')
            .nth(2)
            .unwrap()
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect();
        let gm = bodies[0] + bodies[7];
        let p = core::array::from_fn(|i| bodies[8 + i] - bodies[1 + i]);
        let v = core::array::from_fn(|i| bodies[11 + i] - bodies[4 + i]);
        let [q, w] = kepler_drift(gm, p, v, 0.01).unwrap();
        let back = kepler_drift(gm, q, w, -0.01).unwrap();
        for (a, b) in [p, v].into_iter().flatten().zip(back.into_iter().flatten()) {
            assert!((a - b).abs() <= 1e-13);
        }
    }
    let p = [1.0_f64, 0.0, 0.0];
    for v in [[0.2, 0.3, -0.1], [-0.2, 0.0, 0.0], [0.0; 3]] {
        let [q, w] = kepler_drift(2.0, p, v, 0.1).unwrap();
        let back = kepler_drift(2.0, q, w, -0.1).unwrap();
        for (a, b) in [p, v].into_iter().flatten().zip(back.into_iter().flatten()) {
            assert!((a - b).abs() <= 1e-13);
        }
    }
}

/// Given invalid inputs even at zero time, when called, then argument order is respected.
#[test]
fn validation_order_and_extreme_zero_step() {
    let bad = [f64::NAN; 3];
    for (gm, p, v, dt, expected) in [
        (0.0, bad, bad, f64::NAN, "gm"),
        (1.0, bad, bad, f64::NAN, "pos"),
        (1.0, [0.0; 3], bad, f64::NAN, "pos"),
        (1.0, [1.0; 3], bad, f64::NAN, "vel"),
        (1.0, [1.0; 3], [0.0; 3], f64::NAN, "dt"),
    ] {
        assert!(matches!(kepler_drift(gm, p, v, dt),
            Err(Error::InvalidInput { name, .. }) if name == expected));
    }
    for value in [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
        let p = [value, -0.0, 0.0];
        let result = kepler_drift(1.0, p, [0.0; 3], -0.0).unwrap();
        assert_eq!(result[0].map(f64::to_bits), p.map(f64::to_bits));
        assert!(matches!(
            kepler_drift(1.0, p, [0.0; 3], 1.0),
            Err(Error::NoValue { .. })
        ));
    }
}
