//! Mutation checks for the f64 to f32 narrowing of `Float::from_f64`.
//!
//! IEEE 754 narrowing of a NaN keeps the sign and the 23 high bits of the 52-bit
//! payload, and sets the quiet bit (f32 bit 22). The expected bit patterns below
//! follow from that rule and from the binary64 and binary32 layouts.

use ricemath_nbody::Float;

fn narrow(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn quiet_nan_stays_a_quiet_nan() {
    // Given the default quiet NaN, when narrowed, then the result is the default f32 quiet NaN.
    assert_eq!(f64::NAN.to_bits(), 0x7ff8_0000_0000_0000);
    assert_eq!(narrow(0x7ff8_0000_0000_0000), 0x7fc0_0000);
    assert_eq!(narrow(0xfff8_0000_0000_0000), 0xffc0_0000);
    assert!(<f32 as Float>::from_f64(f64::NAN).is_nan());
}

#[test]
fn nan_payload_high_bits_are_kept() {
    // Given NaNs with known payload bits, when narrowed, then the 23 high payload bits move to f32.
    for (input, expected) in [
        // Signaling NaN with payload bit 50: payload bit 21 of f32, plus the quiet bit.
        (0x7ff4_0000_0000_0000_u64, 0x7fe0_0000_u32),
        (0xfff4_0000_0000_0000, 0xffe0_0000),
        // Lowest kept payload bit (bit 29 of the f64 fraction) becomes f32 bit 0.
        (0x7ff0_0000_2000_0000, 0x7fc0_0001),
        // Payload only below bit 29: all dropped, the result is still a quiet NaN.
        (0x7ff0_0000_0000_0001, 0x7fc0_0000),
        (0x7ff0_0000_0000_0004, 0x7fc0_0000),
        (0x7ff0_0000_1fff_ffff, 0x7fc0_0000),
        // All payload bits set.
        (0x7fff_ffff_ffff_ffff, 0x7fff_ffff),
        (0xffff_ffff_ffff_ffff, 0xffff_ffff),
    ] {
        assert_eq!(narrow(input), expected, "input {input:016x}");
    }
}

#[test]
fn signed_infinities_and_zeros_keep_their_sign() {
    // Given signed infinities and zeros, when narrowed, then only the sign bit differs.
    assert_eq!(narrow(0x7ff0_0000_0000_0000), 0x7f80_0000);
    assert_eq!(narrow(0xfff0_0000_0000_0000), 0xff80_0000);
    assert_eq!(narrow(0x8000_0000_0000_0000), 0x8000_0000);
    // f32::MIN_POSITIVE (2^-126, f64 biased exponent 897) is exact in both formats.
    assert_eq!(narrow(0x3810_0000_0000_0000), f32::MIN_POSITIVE.to_bits());
    assert_eq!(
        narrow(0xb810_0000_0000_0000),
        (-f32::MIN_POSITIVE).to_bits()
    );
}
