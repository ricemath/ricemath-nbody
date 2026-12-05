//! Regression checks for narrowing conversions and their lint baseline.

use ricemath_nbody::Float;

#[test]
fn float_conversion_needs_no_lint_exception() {
    // Given the conversion module, when inspected, then its lint exception is gone.
    let source = include_str!("../src/float.rs");
    assert!(!source.contains("clippy::cast_possible_truncation"));
    let baseline = include_str!("../tools/lint/baseline.txt");
    assert!(
        !baseline
            .lines()
            .any(|line| line.starts_with("src/float.rs "))
    );
}

#[test]
fn narrowing_rounds_boundaries_to_nearest_even() {
    // Given adjacent f32 values, when narrowing their midpoint and neighbors, then ties are even.
    for bits in [
        0_u32,
        1,
        2,
        0x007f_fffe,
        0x007f_ffff,
        0x0080_0000,
        0x3f7f_ffff,
        0x3f80_0000,
        0x3f80_0001,
        0x7f7f_fffe,
    ] {
        let lower = f32::from_bits(bits);
        let upper = f32::from_bits(bits + 1);
        let midpoint = (f64::from(lower) + f64::from(upper)) * 0.5;
        for (value, expected) in [
            (f64::from_bits(midpoint.to_bits() - 1), bits),
            (midpoint, bits + (bits & 1)),
            (f64::from_bits(midpoint.to_bits() + 1), bits + 1),
        ] {
            assert_eq!(<f32 as Float>::from_f64(value).to_bits(), expected);
            assert_eq!(
                <f32 as Float>::from_f64(-value).to_bits(),
                expected | 0x8000_0000
            );
        }
    }
}

#[test]
fn narrowing_handles_extremes_and_special_values() {
    // Given extreme and special inputs, when narrowed, then sign, overflow and NaN are retained.
    for (input, expected) in [
        (0.0, 0_u32),
        (-0.0, 0x8000_0000),
        (f64::MIN_POSITIVE, 0),
        (f64::MAX, 0x7f80_0000),
        (f64::INFINITY, 0x7f80_0000),
        (f64::NEG_INFINITY, 0xff80_0000),
    ] {
        assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
    }
    for bits in [
        0x7ff0_0000_0000_0001,
        0x7ff8_0000_0000_0000,
        0xffff_ffff_ffff_ffff,
    ] {
        assert!(<f32 as Float>::from_f64(f64::from_bits(bits)).is_nan());
    }
    let overflow_midpoint = f64::from(f32::MAX) + 2.0_f64.powi(103);
    assert_eq!(
        <f32 as Float>::from_f64(overflow_midpoint).to_bits(),
        f32::INFINITY.to_bits()
    );
    assert_eq!(
        <f32 as Float>::from_f64(f64::from_bits(overflow_midpoint.to_bits() - 1)).to_bits(),
        f32::MAX.to_bits()
    );
}
