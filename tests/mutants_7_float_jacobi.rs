//! Boundary checks for the f64 to f32 narrowing and the pair loop of `min_crossing_time`.
//!
//! Expected bits follow from the binary32 layout: the smallest normal is 2^-126 (`0x0080_0000`),
//! and 2^128 is above the largest finite value.

use ricemath_nbody::{Float, min_crossing_time};

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

#[test]
fn narrowing_at_the_normal_subnormal_boundary() {
    // Given powers of two around 2^-126, when narrowed, then the bits follow the binary32 layout.
    assert_eq!(narrow(2.0_f64.powi(-126)), 0x0080_0000);
    assert_eq!(narrow(2.0_f64.powi(-127)), 0x0040_0000);
    assert_eq!(narrow(-(2.0_f64.powi(-126))), 0x8080_0000);
    assert_eq!(narrow(2.0_f64.powi(-149)), 0x0000_0001);
}

#[test]
fn narrowing_signs_and_overflow() {
    // Given signed values and values beyond the f32 range, when narrowed, then sign and infinity are kept.
    assert_eq!(narrow(1.0), 0x3f80_0000);
    assert_eq!(narrow(-1.0), 0xbf80_0000);
    assert_eq!(narrow(2.0_f64.powi(128)), 0x7f80_0000);
    assert_eq!(narrow(-(2.0_f64.powi(128))), 0xff80_0000);
    assert_eq!(narrow(f64::INFINITY), 0x7f80_0000);
}

#[test]
fn crossing_time_takes_the_smallest_pair() {
    // Given three bodies where one pair has zero relative speed, when the crossing time is
    // computed, then it is the smallest time over pairs with positive relative speed.
    let pos = [[0.0, 0.0, 0.0], [3.0, 4.0, 0.0], [0.0, 0.0, 12.0]];
    let vel = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
    assert_eq!(min_crossing_time(&pos, &vel).unwrap(), 5.0);
    // The pair (1, 2) alone: separation 13, relative speed 1.
    assert_eq!(min_crossing_time(&pos[1..], &vel[1..]).unwrap(), 13.0);
}
