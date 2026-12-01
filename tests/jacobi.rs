//! Replay tests (routes O and X) and Jacobi coordinate properties (route P).

mod common;

use ricemath_nbody::jacobi::{from_jacobi, to_jacobi};
use ricemath_nbody::{Error, Float};

fn forward_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let (mut p, mut v) = (c.work(), vec![[T::ZERO; 3]; c.mu::<T>().len()]);
    to_jacobi(&c.mu(), &c.pos(), &c.vel(), &mut p, &mut v)?;
    Ok(common::flat(&p, &v))
}

fn inverse_case<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let (mut p, mut v) = (c.work(), vec![[T::ZERO; 3]; c.mu::<T>().len()]);
    from_jacobi(&c.mu(), &c.pos(), &c.vel(), &mut p, &mut v)?;
    Ok(common::flat(&p, &v))
}

#[test]
fn replay_f64_and_f32() {
    for r in [
        common::replay::<f64, _>("to_jacobi", forward_case).unwrap(),
        common::replay::<f32, _>("to_jacobi", forward_case).unwrap(),
        common::replay::<f64, _>("from_jacobi", inverse_case).unwrap(),
        common::replay::<f32, _>("from_jacobi", inverse_case).unwrap(),
    ] {
        assert_eq!((r.rows, r.error_rows), (122, 8));
        assert!(r.x_rows > 0);
    }
}

const MU: [f64; 4] = [1.0, 0.1, 0.01, 1e-4];
const POS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.1, 0.0],
    [-3.0, 0.5, 0.2],
    [0.0, 7.0, -1.0],
];
const VEL: [[f64; 3]; 4] = [
    [0.2, -0.1, 0.3],
    [-1.0, 2.0, 0.1],
    [0.5, -0.4, 1.2],
    [-0.2, 0.7, -0.6],
];

fn assert_close(actual: &[[f64; 3]], expected: &[[f64; 3]]) {
    let scale = expected
        .iter()
        .flatten()
        .fold(0.0_f64, |a, b| a.max(b.abs()));
    for (a, b) in actual.iter().flatten().zip(expected.iter().flatten()) {
        assert!((a - b).abs() <= 1e-13 * scale, "{a} {b}");
    }
}

/// Given a hierarchical system, the two maps recover positions and velocities.
#[test]
fn round_trip() {
    let (mut p, mut v) = ([[0.0; 3]; 4], [[0.0; 3]; 4]);
    to_jacobi(&MU, &POS, &VEL, &mut p, &mut v).unwrap();
    let (mut r, mut w) = ([[0.0; 3]; 4], [[0.0; 3]; 4]);
    from_jacobi(&MU, &p, &v, &mut r, &mut w).unwrap();
    assert_close(&r, &POS);
    assert_close(&w, &VEL);
}

/// Coordinate zero is the mass-weighted center for both positions and velocities.
#[test]
fn center_of_mass() {
    let (mut p, mut v) = ([[0.0; 3]; 4], [[0.0; 3]; 4]);
    to_jacobi(&MU, &POS, &VEL, &mut p, &mut v).unwrap();
    let mass: f64 = MU.iter().sum();
    for (input, output) in [(&POS, p[0]), (&VEL, v[0])] {
        for c in 0..3 {
            let center: f64 = MU.iter().zip(input).map(|(m, x)| m * x[c]).sum::<f64>() / mass;
            assert!((output[c] - center).abs() <= 1e-13 * center.abs());
        }
    }
}

/// For two bodies, coordinate one is exactly the relative vector in both maps.
#[test]
fn two_body_difference_bits() {
    let mu = [2.0_f64, 0.5];
    let pos = [[1.0_f64, -2.0, 0.5], [3.0, 0.25, -4.0]];
    let vel = [[-1.0_f64, 0.5, 2.0], [0.25, -3.0, 4.0]];
    let (mut p, mut v) = ([[0.0_f64; 3]; 2], [[0.0_f64; 3]; 2]);
    to_jacobi(&mu, &pos, &vel, &mut p, &mut v).unwrap();
    for (input, output) in [(&pos, p[1]), (&vel, v[1])] {
        for c in 0..3 {
            assert_eq!(output[c].to_bits(), (input[1][c] - input[0][c]).to_bits());
        }
    }
}

fn squared(v: [f64; 3]) -> f64 {
    v.iter().map(|x| x * x).sum()
}

/// Reduced masses preserve kinetic energy under the velocity transform.
#[test]
fn reduced_mass_kinetic_energy() {
    let (mut p, mut v) = ([[0.0; 3]; 4], [[0.0; 3]; 4]);
    to_jacobi(&MU, &POS, &VEL, &mut p, &mut v).unwrap();
    let body: f64 = MU.iter().zip(VEL).map(|(m, w)| m * squared(w) / 2.0).sum();
    let mut jacobi = MU.iter().sum::<f64>() * squared(v[0]) / 2.0;
    let mut mass = MU[0];
    for (&m, &w) in MU.iter().zip(&v).skip(1) {
        jacobi += (m * mass / (mass + m)) * squared(w) / 2.0;
        mass += m;
    }
    assert!((body - jacobi).abs() <= 1e-13 * body.abs());
}

/// A massless first body is rejected by both transforms before other inputs.
#[test]
fn zero_first_mass() {
    let (mut p, mut v) = ([[0.0_f64; 3]; 2], [[0.0_f64; 3]; 2]);
    for result in [
        to_jacobi(&[0.0_f64, 1.0], &[], &[], &mut p, &mut v),
        from_jacobi(&[0.0_f64, 1.0], &[], &[], &mut p, &mut v),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "mu", .. })
        ));
    }
}

/// One body is unchanged; a later massless body has a valid relative coordinate.
#[test]
fn single_body_and_test_particle() {
    for mu in [[2.0_f64].as_slice(), [2.0, 0.0].as_slice()] {
        let n = mu.len();
        let pos = &POS[..n];
        let vel = &VEL[..n];
        let (mut p, mut v) = (vec![[0.0_f64; 3]; n], vec![[0.0_f64; 3]; n]);
        to_jacobi(mu, pos, vel, &mut p, &mut v).unwrap();
        let (mut r, mut w) = (vec![[0.0_f64; 3]; n], vec![[0.0_f64; 3]; n]);
        from_jacobi(mu, &p, &v, &mut r, &mut w).unwrap();
        for (a, b) in common::flat(&r, &w).iter().zip(common::flat(pos, vel)) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }
}

/// Invalid inputs take precedence over output lengths and leave both outputs unchanged.
#[test]
fn validation_order_and_output_lengths() {
    for transform in [to_jacobi::<f64>, from_jacobi::<f64>] {
        let (mut p, mut v) = ([[9.0; 3]; 2], [[8.0; 3]; 2]);
        let mu = [1.0, 0.0];
        let valid = [[0.0; 3]; 2];
        let bad = [[f64::NAN; 3]; 2];
        for (result, expected) in [
            (transform(&[], &bad, &bad, &mut p, &mut v), "mu"),
            (transform(&mu, &bad, &bad, &mut p, &mut v), "pos"),
            (transform(&mu, &valid, &bad, &mut p, &mut v), "vel"),
            (transform(&mu, &valid, &valid, &mut [], &mut []), "out_pos"),
            (transform(&mu, &valid, &valid, &mut p, &mut []), "out_vel"),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
        assert_eq!(p, [[9.0; 3]; 2]);
        assert_eq!(v, [[8.0; 3]; 2]);
    }
}

/// Valid finite inputs that overflow a coordinate or total mass have no finite value.
#[test]
fn arithmetic_overflow() {
    for transform in [to_jacobi::<f64>, from_jacobi::<f64>] {
        let (mut p, mut v) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
        for result in [
            transform(
                &[f64::MAX; 2],
                &[[0.0; 3]; 2],
                &[[0.0; 3]; 2],
                &mut p,
                &mut v,
            ),
            transform(
                &[1.0; 2],
                &[[f64::MAX, 0.0, 0.0], [-f64::MAX, 0.0, 0.0]],
                &[[0.0; 3]; 2],
                &mut p,
                &mut v,
            ),
        ] {
            assert!(matches!(result, Err(Error::NoValue { .. })));
        }
    }
}
