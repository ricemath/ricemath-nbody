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
        assert!((x-y-e).abs() < 64.0*f64::EPSILON);
    }
    for ((x, y), e) in v[1].into_iter().zip(v[0]).zip(expected[1]) {
        assert!((x-y-e).abs() < 64.0*f64::EPSILON);
    }
}
