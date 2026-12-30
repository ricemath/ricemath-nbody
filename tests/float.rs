//! Regression checks for narrowing conversions and their lint baseline.

use ricemath_nbody::Float;

#[test]
fn float_conversion_needs_no_lint_exception() {
    // Given the conversion module, when inspected, then its lint exception is gone.
    let source = include_str!("../src/float.rs");
    assert!(!source.contains("clippy::cast_possible_truncation"));
    // The baseline is joined from tools/lint/baseline.d/; a fresh clone has not joined it.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success());
    let baseline = String::from_utf8(shown.stdout).unwrap();
    assert!(
        !baseline
            .lines()
            .any(|line| line.starts_with("src/float.rs "))
    );
}

#[test]
fn narrowing_rounds_boundaries_to_nearest_even() {
    // Given adjacent f32 values, when narrowing their midpoint and neighbors, then ties are even.
    let patterns = (0_u32..255).flat_map(|exponent| {
        [0, 1, 2, 0x003f_ffff, 0x0040_0000, 0x007f_fffd, 0x007f_fffe]
            .map(|fraction| (exponent << 23) | fraction)
    });
    for bits in patterns.chain([0x007f_ffff, 0x3f7f_ffff]) {
        let lower = f32::from_bits(bits);
        let upper = f32::from_bits(bits + 1);
        let midpoint = f64::midpoint(f64::from(lower), f64::from(upper));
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

#[test]
fn narrowing_matches_independent_decimal_rounding() {
    // Given sampled f64 bit patterns, when narrowed, then exact decimal parsing agrees bit for bit.
    let mut bits = 1_u64;
    for _ in 0..4096 {
        bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let value = f64::from_bits(bits);
        if value.is_finite() {
            // 1074 decimal places suffice to represent every finite binary64 exactly.
            let expected: f32 = format!("{value:.1074}").parse().unwrap();
            assert_eq!(
                <f32 as Float>::from_f64(value).to_bits(),
                expected.to_bits(),
                "input {bits:016x}"
            );
        }
    }
}
