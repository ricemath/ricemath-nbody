//! Regression tests for empty overlap ranges and stable C status names.

use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_nbody_capi as capi;

fn dirty_detail() -> capi::RmNbodyErrorDetail {
    capi::RmNbodyErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 1,
        found: 1,
        index: 1,
        expected_value: 1.0,
        found_value: 1.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn text(chars: &[c_char]) -> Vec<u8> {
    chars.iter().map(|c| c.to_ne_bytes()[0]).collect()
}

fn check_detail(detail: &capi::RmNbodyErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    for (actual, expected) in [(text(&detail.field), field), (text(&detail.reason), reason)] {
        assert_eq!(actual.get(..expected.len()), Some(expected.as_bytes()));
        assert!(actual.iter().skip(expected.len()).all(|byte| *byte == 0));
    }
}

macro_rules! stage_boundaries {
    ($name:ident, $float:ty, $export:ident, $core:ident, $field:literal) => {
        #[test]
        fn $name() {
            // Given an empty input strictly inside the mutable range, when a stage
            // runs, then it succeeds and matches the core stage's unchanged bits.
            let initial: [[$float; 3]; 2] = [[1.0, -2.0, 3.0], [4.0, 5.0, -6.0]];
            for offset in [0, 1, 2] {
                let mut actual = initial;
                let mut expected = initial;
                ricemath_nbody::stages::$core(&mut expected, &[], 0.5);
                let changed = actual.as_mut_ptr();
                let empty = changed.wrapping_add(offset).cast_const();
                let mut detail = dirty_detail();
                // SAFETY: changed covers two vectors; empty is aligned and valid
                // for zero vectors, even inside that range; detail is separate.
                let code = unsafe { capi::$export(changed, 2, empty, 0, 0.5, &raw mut detail) };
                assert_eq!(code, 0);
                check_detail(&detail, 0, "", "");
                assert_eq!(
                    actual.map(|v| v.map(<$float>::to_bits)),
                    expected.map(|v| v.map(<$float>::to_bits))
                );
            }

            // Given a nonempty overlapping input, when the same export runs,
            // then it rejects the input before changing any output bits.
            let mut actual = initial;
            let changed = actual.as_mut_ptr();
            let overlap = changed.wrapping_add(1).cast_const();
            let mut detail = dirty_detail();
            // SAFETY: both ranges are valid; the export rejects their overlap
            // before making slices; detail has separate writable storage.
            let code = unsafe { capi::$export(changed, 2, overlap, 1, 0.5, &raw mut detail) };
            assert_eq!(code, 769);
            assert_eq!(capi::rm_nbody_error_kind(code), 1);
            check_detail(
                &detail,
                code,
                $field,
                "the array overlaps another array argument",
            );
            assert_eq!(
                actual.map(|v| v.map(<$float>::to_bits)),
                initial.map(|v| v.map(<$float>::to_bits))
            );

            // Given adjacent nonempty ranges, when a stage runs, then it
            // succeeds with exactly the core result.
            let mut actual = initial;
            let [mut expected, input] = initial;
            ricemath_nbody::stages::$core(
                core::slice::from_mut(&mut expected),
                core::slice::from_ref(&input),
                0.5,
            );
            let changed = actual.as_mut_ptr();
            let adjacent = changed.wrapping_add(1).cast_const();
            // SAFETY: each range covers one vector and the ranges are disjoint;
            // the optional detail pointer is null.
            let code = unsafe { capi::$export(changed, 1, adjacent, 1, 0.5, null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                actual.map(|v| v.map(<$float>::to_bits)),
                [expected, input].map(|v| v.map(<$float>::to_bits))
            );
        }
    };
}

stage_boundaries!(kick_empty_f64, f64, rm_nbody_kick, kick, "acc");
stage_boundaries!(kick_empty_f32, f32, rm_nbody_kick_f32, kick, "acc");
stage_boundaries!(drift_empty_f64, f64, rm_nbody_drift, drift, "vel");
stage_boundaries!(drift_empty_f32, f32, rm_nbody_drift_f32, drift, "vel");

#[test]
fn every_kind_has_its_exact_exported_name() {
    // Given every defined kind and an unknown kind, when plain and packed codes
    // reach the exported helpers, then their low byte and exact names agree.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for prefix in [0, 1792, -256] {
            let code = prefix + kind;
            assert_eq!(capi::rm_nbody_error_kind(code), kind);
            // SAFETY: the export returns a static terminated string for every code.
            let actual = unsafe { CStr::from_ptr(capi::rm_nbody_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}
