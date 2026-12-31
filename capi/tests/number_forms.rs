//! C number forms: catalog coverage and exact integer rejection.
use ricemath_nbody_capi::{RmRatio, rm_nbody_hill_radius_i64, rm_nbody_hill_radius_ratio};

#[test]
fn rounded_forms_refuse_integer_precision_loss_and_zero_denominator() {
    let mut out = 7.0_f64;
    // SAFETY: out points to one writable double; detail may be null.
    unsafe {
        assert_ne!(
            rm_nbody_hill_radius_i64(
                9_007_199_254_740_993,
                0,
                3,
                1_000,
                &raw mut out,
                core::ptr::null_mut()
            ),
            0
        );
        assert_ne!(
            rm_nbody_hill_radius_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1
                },
                RmRatio { num: 0, den: 1 },
                RmRatio { num: 3, den: 1 },
                RmRatio { num: 1_000, den: 1 },
                &raw mut out,
                core::ptr::null_mut()
            ),
            0
        );
        assert_ne!(
            rm_nbody_hill_radius_ratio(
                RmRatio { num: 2, den: 0 },
                RmRatio { num: 0, den: 1 },
                RmRatio { num: 3, den: 1 },
                RmRatio { num: 1_000, den: 1 },
                &raw mut out,
                core::ptr::null_mut()
            ),
            0
        );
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
