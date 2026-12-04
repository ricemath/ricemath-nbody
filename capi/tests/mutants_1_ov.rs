//! Given the overlap check and the version string of the C library, when a caller probes
//! their boundaries, then the results match the core crate and the exact C codes.
use ricemath_nbody_capi::{rm_nbody_kick, rm_nbody_version};

/// Overlap code: invalid input (1) at argument position 2, so 1 + 256 * 3.
const OVERLAP: i32 = 769;

/// Calls `rm_nbody_kick` on two ranges of one buffer; returns the code and the detail code.
fn kick(buf: &mut [[f64; 3]; 8], vel: (usize, usize), acc: (usize, usize)) -> (i32, i32) {
    let base = buf.as_mut_ptr();
    // SAFETY: the zeroed detail is a plain C struct; all-zero bytes are valid for it.
    let mut detail: ricemath_nbody_capi::RmNbodyErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: the offset lies inside `buf`.
    let vel_ptr = unsafe { base.add(vel.0) };
    // SAFETY: the offset lies inside `buf`.
    let acc_ptr = unsafe { base.add(acc.0).cast_const() };
    // SAFETY: both ranges lie inside `buf`; the C call reads or writes only `len` values.
    let code = unsafe { rm_nbody_kick(vel_ptr, vel.1, acc_ptr, acc.1, 0.0, &raw mut detail) };
    assert_eq!(code, detail.code);
    (code, detail.code)
}

#[test]
fn ranges_that_share_a_value_are_rejected() {
    let mut buf = [[1.0_f64; 3]; 8];
    assert_eq!(kick(&mut buf, (0, 3), (2, 3)).0, OVERLAP);
    assert_eq!(kick(&mut buf, (2, 3), (0, 3)).0, OVERLAP);
    assert_eq!(kick(&mut buf, (0, 3), (0, 3)).0, OVERLAP);
}

#[test]
fn vel_range_ending_where_acc_begins_is_accepted() {
    // The end of `vel` equals the start of `acc`: no shared value.
    let mut buf = [[1.0_f64; 3]; 8];
    assert_eq!(kick(&mut buf, (0, 3), (3, 3)).0, 0);
}

#[test]
fn acc_range_ending_where_vel_begins_is_accepted() {
    // The end of `acc` equals the start of `vel`: no shared value.
    let mut buf = [[1.0_f64; 3]; 8];
    assert_eq!(kick(&mut buf, (3, 3), (0, 3)).0, 0);
}

#[test]
fn empty_vel_range_inside_acc_is_not_an_overlap() {
    // An empty range shares nothing, so the code is never the overlap code.
    let mut buf = [[1.0_f64; 3]; 8];
    assert_ne!(kick(&mut buf, (2, 0), (0, 6)).0, OVERLAP);
}

#[test]
fn version_is_the_core_version_with_a_final_nul() {
    let core = ricemath_nbody::VERSION;
    let p = rm_nbody_version();
    // SAFETY: the pointer is a static nul-terminated string of `core.len() + 1` bytes.
    let bytes = unsafe { core::slice::from_raw_parts(p.cast::<u8>(), core.len() + 1) };
    assert_eq!(&bytes[..core.len()], core.as_bytes());
    assert_eq!(bytes[core.len()], 0);
}
