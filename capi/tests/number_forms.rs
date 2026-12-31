//! C number forms: catalog coverage and exact integer rejection.
use ricemath_nbody_capi::{RmRatio, rm_nbody_hill_radius_i64, rm_nbody_hill_radius_ratio};

#[test]
fn rounded_forms_refuse_integer_precision_loss_and_zero_denominator() {
    let mut out = 7.0_f64;
    // SAFETY: out points to one writable double; detail may be null.
    let code = unsafe {
        rm_nbody_hill_radius_i64(
            9_007_199_254_740_993,
            0,
            3,
            1_000,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
    for a in [
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio { num: 2, den: 0 },
    ] {
        // SAFETY: out points to one writable double; detail may be null.
        let code = unsafe {
            rm_nbody_hill_radius_ratio(
                a,
                RmRatio { num: 0, den: 1 },
                RmRatio { num: 3, den: 1 },
                RmRatio { num: 1_000, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_ne!(code, 0);
    }
    assert_eq!(out.to_bits(), 7.0_f64.to_bits());
}

#[test]
fn every_catalog_form_has_a_c_call_or_a_documented_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn single_precision_reports_values_outside_its_range() {
    use ricemath_nbody_capi::{rm_nbody_hill_radius, rm_nbody_hill_radius_f32};
    let mut wide = 0.0_f64;
    let mut single = 7.0_f32;
    // SAFETY: wide and single are aligned writable outputs; details may be null.
    let code = unsafe {
        rm_nbody_hill_radius(
            f64::from(f32::MAX),
            0.0,
            24.0,
            1.0,
            &raw mut wide,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert!(wide > f64::from(f32::MAX));
    // SAFETY: single is one aligned writable float; detail may be null.
    let code = unsafe {
        rm_nbody_hill_radius_f32(
            f32::MAX,
            0.0,
            24.0,
            1.0,
            &raw mut single,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
    assert_eq!(single.to_bits(), 7.0_f32.to_bits());
}

#[test]
fn signed_and_reduced_ratios_agree_with_plain_results() {
    use ricemath_nbody_capi::{rm_nbody_changeover_weight, rm_nbody_changeover_weight_ratio};
    for (num, den, value) in [
        (-1, -2, 0.5_f64),
        (9_007_199_254_740_993, 3, 3_002_399_751_580_331.0),
        (i64::MIN, -1, f64::from_bits((1023 + 63) << 52)),
        (0, i64::MIN, 0.0),
    ] {
        let (mut actual, mut expected) = (0.0_f64, 0.0_f64);
        // SAFETY: the scalar output is writable and detail may be null.
        let code = unsafe {
            rm_nbody_changeover_weight_ratio(
                RmRatio { num, den },
                RmRatio { num: 1, den: 1 },
                &raw mut actual,
                core::ptr::null_mut(),
            )
        };
        // SAFETY: the scalar output is writable and detail may be null.
        let plain = unsafe {
            rm_nbody_changeover_weight(value, 1.0, &raw mut expected, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        assert_eq!(plain, 0);
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

#[test]
fn vector_forms_check_null_and_overlap_before_reading_inputs() {
    use ricemath_nbody_capi::{
        RM_NBODY_INVALID_INPUT, RM_NBODY_NULL_POINTER, rm_nbody_error_kind, rm_nbody_scale_ratio,
    };
    let values = [RmRatio { num: 1, den: 1 }; 3];
    let mut out = [7.0_f64; 3];
    // SAFETY: null is rejected before dereference; the output has three writable doubles.
    let code = unsafe {
        rm_nbody_scale_ratio(
            RmRatio { num: 2, den: 1 },
            core::ptr::null(),
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_nbody_error_kind(code), RM_NBODY_NULL_POINTER);
    assert_eq!(out.map(f64::to_bits), [7.0_f64.to_bits(); 3]);
    let mut values = values;
    let input = &raw const values;
    let overlapping = values.as_mut_ptr().cast::<f64>();
    // SAFETY: valid storage is deliberately overlapped; the wrapper rejects it before access.
    let code = unsafe {
        rm_nbody_scale_ratio(
            RmRatio { num: 2, den: 1 },
            input,
            overlapping,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_nbody_error_kind(code), RM_NBODY_INVALID_INPUT);
    assert!(values.iter().all(|x| x.num == 1 && x.den == 1));
}
