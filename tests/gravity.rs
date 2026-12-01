//! Tests of the field of the system (seed): the replay of every fixture row with the routes O
//! and X, and properties of the functions (route P).

mod common;

use common::Case;
use ricemath_nbody::gravity::{accelerations, energy};
use ricemath_nbody::{Error, Float};

/// One `accelerations` case: `args` = `softening`; result: the accelerations, body by body.
fn acc_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let mut acc = c.work();
    accelerations(&c.mu(), &c.pos(), c.arg(0), &mut acc)?;
    Ok(acc.concat())
}

/// One `energy` case: `args` = `softening`.
fn energy_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![energy(&c.mu(), &c.pos(), &c.vel(), c.arg(0))?])
}

#[test]
fn replay_f64_and_f32() {
    for (a, e) in [
        (
            common::replay::<f64, _>("accelerations", acc_case).unwrap(),
            common::replay::<f64, _>("energy", energy_case).unwrap(),
        ),
        (
            common::replay::<f32, _>("accelerations", acc_case).unwrap(),
            common::replay::<f32, _>("energy", energy_case).unwrap(),
        ),
    ] {
        assert_eq!((a.rows, a.error_rows), (99, 9));
        assert_eq!((e.rows, e.error_rows), (22, 10));
        assert!(a.x_rows > 0 && e.x_rows > 0);
    }
}

const MU: [f64; 3] = [3.0, 4.0, 5.0];
const POS: [[f64; 3]; 3] = [[1.0, 3.0, 0.5], [-2.0, -1.0, 0.0], [1.0, -1.0, -0.25]];

/// Route P: Newton's third law, `sum mu_i a_i = 0` within the rounding of the sum.
#[test]
fn third_law() {
    let mut acc = [[0.0; 3]; 3];
    accelerations(&MU, &POS, 0.0, &mut acc).unwrap();
    for c in 0..3 {
        let s: f64 = MU.iter().zip(&acc).map(|(m, a)| m * a[c]).sum();
        let size: f64 = MU.iter().zip(&acc).map(|(m, a)| (m * a[c]).abs()).sum();
        assert!(s.abs() <= 8.0 * f64::EPSILON * size, "{c}: {s}");
    }
}

/// Route P: a move of all bodies by a power of two keeps the differences exact, so the
/// accelerations keep their bits; four times each `mu` gives four times each acceleration.
#[test]
fn translation_and_mass_scaling() {
    let mut a = [[0.0; 3]; 3];
    accelerations(&MU, &POS, 0.1, &mut a).unwrap();
    let moved = POS.map(|p| p.map(|x| x + 64.0));
    let mut b = [[0.0; 3]; 3];
    accelerations(&MU, &moved, 0.1, &mut b).unwrap();
    assert_eq!(
        a.concat().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        b.concat().iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
    let mut c = [[0.0; 3]; 3];
    accelerations(&MU.map(|m| 4.0 * m), &POS, 0.1, &mut c).unwrap();
    for (x, y) in a.concat().iter().zip(c.concat()) {
        assert_eq!((4.0 * x).to_bits(), y.to_bits());
    }
}

/// Route P: softening lowers the acceleration of a close pair; the energy of a circular
/// two-body orbit is `-mu1 mu2 / (2 r)`; f32 agrees with f64.
#[test]
fn softening_circular_energy_and_f32() {
    let mu = [1.0_f64, 1.0];
    let pos = [[0.0, 0.0, 0.0], [1e-3, 0.0, 0.0]];
    let (mut hard, mut soft) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
    accelerations(&mu, &pos, 0.0, &mut hard).unwrap();
    accelerations(&mu, &pos, 1e-2, &mut soft).unwrap();
    assert!(soft[0][0] > 0.0 && soft[0][0] < 0.01 * hard[0][0]);
    // Relative orbit of radius 2 with mu = 1 + 1: relative speed 1, each body 1/2.
    let pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]];
    let e = energy(&mu, &pos, &vel, 0.0).unwrap();
    assert!((e + 0.25).abs() <= 4.0 * f64::EPSILON);
    let mut a32 = [[0.0_f32; 3]; 3];
    let pos32 = POS.map(|p| p.map(<f32 as Float>::from_f64));
    accelerations(&MU.map(<f32 as Float>::from_f64), &pos32, 0.0, &mut a32).unwrap();
    let mut a64 = [[0.0; 3]; 3];
    accelerations(&MU, &POS, 0.0, &mut a64).unwrap();
    for (x, y) in a32.concat().iter().zip(a64.concat()) {
        assert!(
            (f64::from(*x) - y).abs() <= 64.0 * f64::from(f32::EPSILON) * 5.0,
            "{x} {y}"
        );
    }
}
