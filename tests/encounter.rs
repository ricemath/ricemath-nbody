//! Replay checks (routes O and X) and close-encounter properties (route P).

mod common;

use ricemath_nbody::encounter::{closest_pair, linear_closest_approach};
use ricemath_nbody::{Error, Float};

fn to_t<T: Float>(index: usize) -> T {
    T::from(u16::try_from(index).unwrap())
}

fn pair_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let (i, j, d) = closest_pair(&c.pos())?;
    Ok(vec![to_t(i), to_t(j), d])
}

fn linear_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    Ok(linear_closest_approach(c.vec3(0), c.vec3(3), c.vec3(6), c.vec3(9), c.arg(12))?.to_vec())
}

/// Given the fixtures, when replayed in each type, then every O, X and error row passes.
#[test]
fn replay_closest_pair() {
    for r in [
        common::replay::<f64, _>("closest_pair", pair_case).unwrap(),
        common::replay::<f32, _>("closest_pair", pair_case).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (24, 3));
        assert!(r.x_rows > 0);
    }
}

#[test]
fn replay_linear_closest_approach() {
    for r in [
        common::replay::<f64, _>("linear_closest_approach", linear_case).unwrap(),
        common::replay::<f32, _>("linear_closest_approach", linear_case).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (24, 6));
        assert!(r.x_rows > 0);
    }
}

fn linear_properties<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let (r1, v1, r2, v2, dt) = (c.vec3(0), c.vec3(3), c.vec3(6), c.vec3(9), c.arg(12));
    let result: [T; 2] = linear_closest_approach(r1, v1, r2, v2, dt)?;
    let swapped = linear_closest_approach(r2, v2, r1, v1, dt)?;
    let eps = T::EPSILON.to_f64();
    for (a, b) in result.into_iter().zip(swapped) {
        let (a, b) = (a.to_f64(), b.to_f64());
        assert!((a - b).abs() <= 4.0 * eps * a.abs().max(b.abs()));
    }
    let [t, d] = result;
    assert!(t >= T::ZERO && t <= dt);
    let start: f64 = r2
        .iter()
        .zip(r1)
        .map(|(a, b)| (a.to_f64() - b.to_f64()).powi(2))
        .sum();
    let end: f64 = r2
        .iter()
        .zip(v2)
        .zip(r1.iter().zip(v1))
        .map(|((a, v), (b, w))| {
            (a.to_f64() + dt.to_f64() * v.to_f64() - b.to_f64() - dt.to_f64() * w.to_f64()).powi(2)
        })
        .sum();
    assert!(d.to_f64() <= start.sqrt() * (1.0 + 4.0 * eps));
    assert!(d.to_f64() <= end.sqrt() * (1.0 + 4.0 * eps));
    Ok(result.to_vec())
}

/// Given fixture paths, when bodies swap, then the answer agrees and bounds both endpoints.
#[test]
fn fixture_path_properties() {
    for r in [
        common::replay::<f64, _>("linear_closest_approach", linear_properties).unwrap(),
        common::replay::<f32, _>("linear_closest_approach", linear_properties).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (24, 6));
    }
}

/// Given translated paths, when checked, then the closest time and distance are unchanged.
#[test]
fn translation() {
    let (r1, v1, r2, v2) = (
        [0.25_f64, -0.5, 1.0],
        [0.5, 0.25, -1.0],
        [3.0, 2.0, -1.0],
        [-1.0, -0.5, 0.25],
    );
    let original = linear_closest_approach(r1, v1, r2, v2, 4.0).unwrap();
    let shifted = linear_closest_approach(
        [r1[0] + 1024.0, r1[1], r1[2]],
        v1,
        [r2[0] + 1024.0, r2[1], r2[2]],
        v2,
        4.0,
    )
    .unwrap();
    for (a, b) in original.into_iter().zip(shifted) {
        assert!((a - b).abs() <= 1e-12);
    }
    let positions = [r1, r2, [1.0, 2.0, 3.0]];
    let moved = positions.map(|[x, y, z]| [x + 1024.0, y, z]);
    let (i, j, d) = closest_pair(&positions).unwrap();
    let (a, b, e) = closest_pair(&moved).unwrap();
    assert_eq!((i, j), (a, b));
    assert!((d - e).abs() <= 1e-12);
}

/// Given a near miss, when the minimum lies inside the step, then its small distance survives.
#[test]
fn near_miss() {
    let [t, d] = linear_closest_approach(
        [0.0_f64; 3],
        [0.0; 3],
        [1.0, 1e-8, 0.0],
        [-1.0, 0.0, 0.0],
        2.0,
    )
    .unwrap();
    assert_eq!(t.to_bits(), 1.0_f64.to_bits());
    assert!((d - 1e-8).abs() <= 1e-15 * 1e-8);
}

/// Given multiple pairs, when distances tie, then the first pair in pair order wins.
#[test]
fn closest_pair_and_ties() {
    for (positions, expected) in [
        (
            [
                [0.0_f64; 3],
                [3.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [5.0, 0.0, 0.0],
            ],
            (0, 2),
        ),
        (
            [[0.0; 3], [2.0, 0.0, 0.0], [1.0, 0.0, 0.0], [3.0, 0.0, 0.0]],
            (0, 2),
        ),
    ] {
        let (i, j, d) = closest_pair(&positions).unwrap();
        assert_eq!((i, j), expected);
        assert_eq!(d.to_bits(), 1.0_f64.to_bits());
    }
    let (i, j, d) = closest_pair(&[[0.0_f32; 3]; 3]).unwrap();
    assert_eq!((i, j), (0, 1));
    assert_eq!(d.to_bits(), 0.0_f32.to_bits());
}
