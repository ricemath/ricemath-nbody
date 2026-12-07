//! Boundary tests at the mutant sites of `src/float.rs`, `src/jacobi.rs` and `src/timescales.rs`.
//!
//! The eight mutants that the earlier tests did not catch are equivalent mutants
//! (`docs/mutants/4-float-jacobi.md` gives the reason for each). These tests pin the observable
//! behavior at each site: if a later code change makes a mutant observable, a test here fails.
//! Every expected value comes from exact binary arithmetic (powers of two and IEEE 754 bit
//! layouts), not from a fixture.

use ricemath_nbody::{Error, Float, kepler_drift, min_crossing_time};

fn to_f32_bits(v: f64) -> u32 {
    f32::from_f64(v).to_bits()
}

// The power of two 2^e as an f64, built from its bits (normal range only).
fn pow2(e: i32) -> f64 {
    let biased = u64::try_from(e + 1023).expect("exponent in the normal range");
    f64::from_bits(biased << 52)
}

#[test]
fn nan_and_infinity_conversion_keep_the_exponent_and_payload_bits() {
    // Site `0x7f80_0000 | payload`: the payload never reaches bit 23, so `|` and `^` agree.
    assert_eq!(to_f32_bits(f64::INFINITY), 0x7f80_0000);
    assert_eq!(to_f32_bits(f64::NEG_INFINITY), 0xff80_0000);
    // The quiet f64 NaN has only fraction bit 51 set; it maps to fraction bit 22.
    assert_eq!(
        to_f32_bits(f64::from_bits(0x7ff8_0000_0000_0000)),
        0x7fc0_0000
    );
    // A signaling NaN with the top payload bits set is quieted and keeps those bits.
    assert_eq!(
        to_f32_bits(f64::from_bits(0x7ff7_ffff_e000_0000)),
        0x7fff_ffff
    );
    assert_eq!(
        to_f32_bits(f64::from_bits(0xfff0_0000_2000_0000)),
        0xffc0_0001
    );
}

#[test]
fn hidden_bit_and_sign_are_set_without_overlap() {
    // Site `fraction | (1 << 52)`: the f64 fraction field has no bit 52.
    assert_eq!(to_f32_bits(1.0), 0x3f80_0000);
    assert_eq!(to_f32_bits(1.0 + pow2(-23)), 0x3f80_0001);
    assert_eq!(to_f32_bits(2.0 - pow2(-23)), 0x3fff_ffff);
    // Site `sign | magnitude`: the magnitude never reaches bit 31.
    assert_eq!(to_f32_bits(-0.0), 0x8000_0000);
    assert_eq!(to_f32_bits(-1.5), 0xbfc0_0000);
    assert_eq!(to_f32_bits(-f64::MAX), 0xff80_0000);
    // The largest finite f32 magnitude with a negative sign.
    let max_f32 = pow2(127) * (2.0 - pow2(-23));
    assert_eq!(to_f32_bits(-max_f32), 0xff7f_ffff);
}

#[test]
fn subnormal_and_normal_paths_agree_at_the_least_normal_exponent() {
    // Site `exponent < 897`: f64 biased exponent 897 is 2^-126, the least normal f32.
    assert_eq!(to_f32_bits(pow2(-126)), 0x0080_0000);
    assert_eq!(to_f32_bits(pow2(-126) * (1.0 + pow2(-23))), 0x0080_0001);
    assert_eq!(to_f32_bits(-pow2(-126) * (2.0 - pow2(-23))), 0x80ff_ffff);
    // Just below 2^-126 (exponent 896): the subnormal path, with a carry into the normal range.
    assert_eq!(to_f32_bits(pow2(-126) * (1.0 - pow2(-53))), 0x0080_0000);
    assert_eq!(to_f32_bits(pow2(-127) * (2.0 - pow2(-22))), 0x007f_ffff);
    // 2^-149 is the least f32 subnormal; 2^-150 is a tie that rounds to the even result 0.
    assert_eq!(to_f32_bits(pow2(-149)), 0x0000_0001);
    assert_eq!(to_f32_bits(pow2(-150)), 0x0000_0000);
    assert_eq!(to_f32_bits(pow2(-150) * (1.0 + pow2(-52))), 0x0000_0001);
    assert_eq!(to_f32_bits(pow2(-151)), 0x0000_0000);
}

#[test]
fn kepler_drift_circular_orbit_quarter_and_tiny_steps() {
    // A circular orbit with gm = 1 and radius 1 has angular rate 1: after dt the position is
    // (cos dt, sin dt, 0). Small steps take the Stumpff series path, large steps the trigonometric path.
    for dt in [1.0e-3_f64, 0.25, 0.5, 1.0, -1.0, 2.0] {
        let [pos, vel] = kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], dt).unwrap();
        assert!((pos[0] - dt.cos()).abs() < 1e-13, "dt {dt}");
        assert!((pos[1] - dt.sin()).abs() < 1e-13, "dt {dt}");
        assert!((vel[0] + dt.sin()).abs() < 1e-13, "dt {dt}");
        assert!((vel[1] - dt.cos()).abs() < 1e-13, "dt {dt}");
        assert_eq!(pos[2].to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn kepler_drift_out_of_range_reports_no_value() {
    // A fast hyperbolic orbit over a very long step: the state overflows the type.
    let result = kepler_drift(1.0_f64, [1.0, 0.0, 0.0], [0.0, 1.0e3, 0.0], 1.0e300);
    assert!(matches!(result, Err(Error::NoValue { .. })), "{result:?}");
    let result = kepler_drift(1.0_f32, [1.0, 0.0, 0.0], [0.0, 1.0e3, 0.0], 1.0e30);
    assert!(matches!(result, Err(Error::NoValue { .. })), "{result:?}");
}

#[test]
fn min_crossing_time_ignores_pairs_with_equal_velocities() {
    // Site `skip(i + 1)`: a pair with equal velocities (and a body with itself) has zero
    // relative speed and is skipped. Body 2 moves at speed 1 at distance 5 from body 0
    // and at distance 4 from body 1.
    let pos = [[0.0_f64, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 4.0, 0.0]];
    let vel = [[2.0_f64, -1.0, 0.5], [2.0, -1.0, 0.5], [3.0, -1.0, 0.5]];
    assert_eq!(
        min_crossing_time(&pos, &vel).unwrap().to_bits(),
        4.0_f64.to_bits()
    );
    let one = [[1.0_f64, 2.0, 3.0]];
    assert!(matches!(
        min_crossing_time(&one, &[[5.0, 5.0, 5.0]]),
        Err(Error::NoValue { .. })
    ));
}
