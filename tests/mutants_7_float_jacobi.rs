//! Boundary tests next to the mutants listed in `docs/mutants/7-float-jacobi.md`.
//! Reference values are exact: powers of two and IEEE 754 bit patterns.

use ricemath_nbody::jacobi::kepler_drift;
use ricemath_nbody::timescales::min_crossing_time;
use ricemath_nbody::{Error, Float};

#[test]
fn f64_to_f32_special_values_keep_exact_bits() {
    // Quiet NaN with the sign set: sign and quiet bit stay.
    let q = f64::from_bits(0xfff8_0000_0000_0000);
    assert_eq!(<f32 as Float>::from_f64(q).to_bits(), 0xffc0_0000);
    // Signaling NaN becomes quiet; the high payload bits stay.
    let s = f64::from_bits(0x7ff0_0000_2000_0000);
    assert_eq!(<f32 as Float>::from_f64(s).to_bits(), 0x7fc0_0001);
    // Infinities.
    assert_eq!(
        <f32 as Float>::from_f64(f64::NEG_INFINITY).to_bits(),
        0xff80_0000
    );
    // Smallest normal f32 (2^-126) and its neighbours.
    let min_normal = f64::from_bits(0x3810_0000_0000_0000);
    assert_eq!(<f32 as Float>::from_f64(min_normal).to_bits(), 0x0080_0000);
    assert_eq!(<f32 as Float>::from_f64(-min_normal).to_bits(), 0x8080_0000);
    let below = f64::from_bits(0x380f_ffff_ffff_ffff);
    assert_eq!(<f32 as Float>::from_f64(below).to_bits(), 0x0080_0000);
    // Largest f32 and the overflow carry to infinity.
    assert_eq!(
        <f32 as Float>::from_f64(f64::from(f32::MAX)).to_bits(),
        0x7f7f_ffff
    );
    let carry = f64::from_bits(0x47ef_ffff_f000_0000);
    assert_eq!(<f32 as Float>::from_f64(carry).to_bits(), 0x7f80_0000);
}

#[test]
fn kepler_drift_zero_step_and_invalid_inputs() {
    let p = [1.0_f64, 0.0, 0.0];
    let v = [0.0_f64, 1.0, 0.0];
    assert_eq!(kepler_drift(1.0, p, v, 0.0).unwrap(), [p, v]);
    assert!(matches!(
        kepler_drift(1.0, p, v, f64::INFINITY),
        Err(Error::InvalidInput { .. }) | Err(Error::NoValue { .. })
    ));
    // A step of a full circular period of mu = 1, r = 1 returns to the start.
    let r = kepler_drift(1.0, p, v, 2.0 * core::f64::consts::PI).unwrap();
    for k in 0..3 {
        assert!((r[0][k] - p[k]).abs() < 1e-12 && (r[1][k] - v[k]).abs() < 1e-12);
    }
}

#[test]
fn min_crossing_time_pair_of_two_bodies() {
    // Separation 3, relative speed 2: the crossing time is exactly 1.5.
    let pos = [[0.0_f64; 3], [3.0, 0.0, 0.0]];
    let vel = [[0.0_f64; 3], [2.0, 0.0, 0.0]];
    assert_eq!(min_crossing_time(&pos, &vel).unwrap(), 1.5);
    // Equal velocities: no pair has positive relative speed.
    let same = [[1.0_f64, 0.0, 0.0]; 2];
    assert!(matches!(
        min_crossing_time(&pos, &same),
        Err(Error::NoValue { .. })
    ));
}
