//! C number forms: catalog coverage and exact integer rejection.
use ricemath_nbody_capi::{RmRatio, rm_nbody_hill_radius_i64, rm_nbody_hill_radius_ratio};

#[test]
fn rounded_forms_refuse_integer_precision_loss_and_zero_denominator() {
    let mut out = 7.0_f64;
    // SAFETY: out points to one writable double; detail may be null.
    unsafe {
        assert_ne!(rm_nbody_hill_radius_i64(9_007_199_254_740_993, 0, 3, 1_000, &raw mut out, core::ptr::null_mut()), 0);
        assert_ne!(rm_nbody_hill_radius_ratio(RmRatio { num: 9_007_199_254_740_993, den: 1 }, RmRatio { num: 0, den: 1 }, RmRatio { num: 3, den: 1 }, RmRatio { num: 1_000, den: 1 }, &raw mut out, core::ptr::null_mut()), 0);
        assert_ne!(rm_nbody_hill_radius_ratio(RmRatio { num: 2, den: 0 }, RmRatio { num: 0, den: 1 }, RmRatio { num: 3, den: 1 }, RmRatio { num: 1_000, den: 1 }, &raw mut out, core::ptr::null_mut()), 0);
    }
    assert_eq!(out.to_bits(), 7.0_f64.to_bits());
}
