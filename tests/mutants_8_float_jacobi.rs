//! Boundary tests next to the mutants listed in `docs/mutants/8-float-jacobi.md`.
//! Reference values are exact: powers of two and IEEE 754 bit patterns.

use ricemath_nbody::jacobi::kepler_drift;
use ricemath_nbody::timescales::min_crossing_time;
use ricemath_nbody::{Error, Float};

fn to32(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn f64_to_f32_boundaries_keep_exact_bits() {
    // Quiet NaN payload bit stays set; a signaling NaN gets the quiet bit.
    assert_eq!(to32(0x7ff8_0000_0000_0000), 0x7fc0_0000);
    assert_eq!(to32(0xfff0_0000_0000_0001), 0xffc0_0000);
    // 2^-126 is exactly the smallest normal f32; 2^-127 is subnormal.
    assert_eq!(to32(0x3810_0000_0000_0000), 0x0080_0000);
    assert_eq!(to32(0x380f_ffff_ffff_ffff), 0x0080_0000);
    assert_eq!(to32(0x380_0000_0000_0000 + 0x3000_0000_0000_0000), 0x0040_0000);
    // Smallest f32 subnormal 2^-149 and half of it (ties to even gives zero).
    assert_eq!(to32(0x36a0_0000_0000_0000), 1);
    assert_eq!(to32(0x3690_0000_0000_0000), 0);
    // Negative values keep the sign bit.
    assert_eq!(to32(0xbff0_0000_0000_0000), 0xbf80_0000);
}

#[test]
fn kepler_drift_edges() {
    let p = [1.0_f64, 0.0, 0.0];
    let v = [0.0_f64, 1.0, 0.0];
    // Hyperbolic and elliptic branches both give finite states.
    assert!(kepler_drift(1.0, p, [0.0, 2.0, 0.0], 0.5).is_ok());
    assert!(kepler_drift(1.0, p, v, 0.5).is_ok());
    // Overflowing input reports an error, not a nonfinite state.
    assert!(matches!(
        kepler_drift(1.0, [f64::MAX, 0.0, 0.0], [0.0, f64::MAX, 0.0], 1.0),
        Err(Error::NoValue { .. } | Error::InvalidInput { .. })
    ));
}

#[test]
fn min_crossing_time_three_bodies_and_identical_pair() {
    // Pairs (0,1): 4/2 = 2; (0,2): 3/1 = 3; (1,2): relative speed 1, distance 1: 1.
    let pos = [[0.0_f64; 3], [4.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
    let vel = [[0.0_f64; 3], [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    assert_eq!(min_crossing_time(&pos, &vel).unwrap(), 1.0);
    let one = [[1.0_f64, 2.0, 3.0]];
    assert!(matches!(min_crossing_time(&one, &one), Err(Error::NoValue { .. })));
}
