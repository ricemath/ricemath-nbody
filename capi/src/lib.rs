//! C library of `ricemath-nbody`: forces, invariants, integrators, coordinates and encounters.
//!
//! This is a thin layer. It has no formula of its own: each function makes Rust slices of the
//! caller arrays and calls the core function, so each result has the bits of the Rust result.
//!
//! Array rule: a body list is a pointer and a length. `mu` has one value per body; `pos`, `vel`
//! and `acc` have 3 values per body, and their length counts bodies. A vector result is a pointer
//! to 3 values. A null array pointer gives the null code, even when its length is 0. A mutable
//! array that overlaps another array of the same call gives `RM_NBODY_INVALID_INPUT`.
//!
//! Code rule: a function returns 0, or `kind + 256 * (k + 1)` with `k` the 0-based position of
//! the named input in the argument list (each length counts), or `kind` alone.
//!
//! Output rule: an output is written only when the code is 0. An array changed in place holds
//! what the core left in it.
//!
//! The library is stateless: no error record, no thread-local. In the default Rust build (feature
//! `std`) each integrator copies the state once for each call; all other functions allocate nothing.
#![cfg_attr(not(feature = "std"), no_std)]

// Hosted static/shared libraries need the platform panic runtime even when core calls use
// no_std. Freestanding targets keep the handler below and never link std.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;

mod number_forms;
pub use number_forms::*;

mod hybrid;
pub use hybrid::*;
mod x13;
pub use x13::*;
mod uncertain;
pub use uncertain::*;

use core::ffi::c_char;
use ricemath_nbody::composition::{suzuki4, suzuki6};
use ricemath_nbody::{
    Error, Float, leapfrog_dkd, leapfrog_kdk, triple_jump6, triple_jump8, yoshida4, yoshida6,
};

// The core functions return errors and do not panic, and a static library is the last Rust
// artifact of a firmware image, so it holds the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// No error.
pub const RM_NBODY_OK: i32 = 0;
/// An input is not valid (`Error::InvalidInput`), or a mutable array overlaps another.
pub const RM_NBODY_INVALID_INPUT: i32 = 1;
/// The inputs are valid but there is no value (`Error::NoValue`).
pub const RM_NBODY_NO_VALUE: i32 = 2;
/// A pointer argument is null.
pub const RM_NBODY_NULL_POINTER: i32 = 3;
/// The core function panicked.
pub const RM_NBODY_PANIC: i32 = 4;
/// An error variant that this version does not know.
pub const RM_NBODY_UNKNOWN_ERROR: i32 = 5;

/// The code of `kind` at argument position `k`.
fn at(kind: i32, k: i32) -> i32 {
    kind + 256 * (k + 1)
}

/// The C code of the core error `e`; `inputs` are the argument names of the C function in order.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|n| n == name)
            .and_then(|p| i32::try_from(p).ok())
            .map_or(RM_NBODY_INVALID_INPUT, |p| at(RM_NBODY_INVALID_INPUT, p)),
        Error::NoValue { .. } => RM_NBODY_NO_VALUE,
        _ => RM_NBODY_UNKNOWN_ERROR,
    }
}

/// Validity bit for the expected count.
pub const RM_NBODY_DETAIL_EXPECTED: u32 = 1;
/// Validity bit for the found count.
pub const RM_NBODY_DETAIL_FOUND: u32 = 2;
/// Validity bit for the index.
pub const RM_NBODY_DETAIL_INDEX: u32 = 4;
/// Validity bit for the expected value.
pub const RM_NBODY_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Validity bit for the found value.
pub const RM_NBODY_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details, shared by the f64 and f32 APIs.
/// Numeric fields are zero unless their corresponding bit in `set` is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmNbodyErrorDetail {
    /// The returned C status code.
    pub code: i32,
    /// Bits indicating which numeric fields are valid.
    pub set: u32,
    /// Expected count, when present.
    pub expected: u64,
    /// Found count, when present.
    pub found: u64,
    /// Index, when present.
    pub index: u64,
    /// Expected numeric value, when present.
    pub expected_value: f64,
    /// Found numeric value, when present.
    pub found_value: f64,
    /// Core field name, as terminated UTF-8.
    pub field: [c_char; 32],
    /// Error reason, as terminated UTF-8.
    pub reason: [c_char; 128],
}

const ZERO_DETAIL: RmNbodyErrorDetail = RmNbodyErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// Small error carried from validation and core calls to the C boundary.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Converts a core error, preserving its field and reason and the C argument code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

impl Fault {
    /// Builds zero-filled, terminated UTF-8 details without allocation.
    #[must_use]
    pub fn detail(&self) -> RmNbodyErrorDetail {
        let mut detail = ZERO_DETAIL;
        detail.code = self.code;
        copy_text(self.field, &mut detail.field);
        copy_text(self.reason, &mut detail.reason);
        detail
    }
}

fn copy_text(text: &str, dst: &mut [c_char]) {
    let mut len = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (slot, byte) in dst.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

fn finish(result: Result<(), Fault>, detail: *mut RmNbodyErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| ZERO_DETAIL);
    if !detail.is_null() {
        // SAFETY: the C caller provides a separate aligned writable struct or null.
        unsafe { detail.write(value) };
    }
    value.code
}

type R = Result<(), Fault>;

/// Null check of the pointer at position `k`.
fn nn<T>(p: *const T, k: i32, field: &'static str) -> R {
    if p.is_null() {
        Err(Fault {
            code: at(RM_NBODY_NULL_POINTER, k),
            field,
            reason: "the pointer is null",
        })
    } else {
        Ok(())
    }
}

/// Overlap check of two address ranges; `k` is the position of the later argument.
fn ov<A, B>(a: *const A, an: usize, b: *const B, bn: usize, k: i32, field: &'static str) -> R {
    let (a0, b0) = (a.addr(), b.addr());
    let a1 = a0.saturating_add(an.saturating_mul(size_of::<A>()));
    let b1 = b0.saturating_add(bn.saturating_mul(size_of::<B>()));
    if an > 0 && bn > 0 && a0 < b1 && b0 < a1 {
        Err(Fault {
            code: at(RM_NBODY_INVALID_INPUT, k),
            field,
            reason: "the array overlaps another array argument",
        })
    } else {
        Ok(())
    }
}

unsafe fn sl<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the caller of the C function passes `n` valid values at the non-null `p`.
    unsafe { core::slice::from_raw_parts(p, n) }
}

unsafe fn slm<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: the caller passes `n` valid values at the non-null `p`; overlap was checked.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}

unsafe fn put<T>(p: *mut T, v: T) {
    // SAFETY: the caller passes a valid non-null pointer to one `T`.
    unsafe { p.write(v) }
}

/// Runs the core call; a panic gives the panic code (with feature `std`).
fn run<X>(f: impl FnOnce() -> Result<X, Error>, inputs: &[&str]) -> Result<X, Fault> {
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: RM_NBODY_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let r = f();
    r.map_err(|e| fault_of(&e, inputs))
}

type V<T> = *const [T; 3];
type W<T> = *mut [T; 3];

unsafe fn accelerations_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    softening: T,
    acc: W<T>,
    acc_len: usize,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(acc, 5, "acc")?;
    ov(acc, acc_len, mu, mu_len, 5, "acc")?;
    ov(acc, acc_len, pos, pos_len, 5, "acc")?;
    // SAFETY: see `sl`.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: see `sl`.
    let pos = unsafe { sl(pos, pos_len) };
    // SAFETY: see `slm`.
    let acc = unsafe { slm(acc, acc_len) };
    let n = [
        "mu",
        "mu_len",
        "pos",
        "pos_len",
        "softening",
        "acc",
        "acc_len",
    ];
    run(
        || ricemath_nbody::accelerations(mu, pos, softening, acc),
        &n,
    )
}

/// Shared shape of `energy` and `virial_ratio`: `(mu, pos, vel, softening) -> T`.
macro_rules! scalar4_impl {
    ($name:ident, $core:path) => {
        unsafe fn $name<T: Float>(
            mu: *const T,
            mu_len: usize,
            pos: V<T>,
            pos_len: usize,
            vel: V<T>,
            vel_len: usize,
            softening: T,
            out: *mut T,
        ) -> R {
            nn(mu, 0, "mu")?;
            nn(pos, 2, "pos")?;
            nn(vel, 4, "vel")?;
            nn(out, 7, "out")?;
            // SAFETY: see `sl`.
            let mu = unsafe { sl(mu, mu_len) };
            // SAFETY: see `sl`.
            let pos = unsafe { sl(pos, pos_len) };
            // SAFETY: see `sl`.
            let vel = unsafe { sl(vel, vel_len) };
            let n = [
                "mu",
                "mu_len",
                "pos",
                "pos_len",
                "vel",
                "vel_len",
                "softening",
                "out",
            ];
            let v = run(|| $core(mu, pos, vel, softening), &n)?;
            // SAFETY: `out` is valid and non-null.
            unsafe { put(out, v) };
            Ok(())
        }
    };
}

scalar4_impl!(energy_impl, ricemath_nbody::energy);
scalar4_impl!(virial_ratio_impl, ricemath_nbody::virial_ratio);

unsafe fn momentum_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    vel: V<T>,
    vel_len: usize,
    out: W<T>,
) -> R {
    nn(mu, 0, "mu")?;
    nn(vel, 2, "vel")?;
    nn(out, 4, "out")?;
    // SAFETY: see `sl`.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: see `sl`.
    let vel = unsafe { sl(vel, vel_len) };
    let v = run(
        || ricemath_nbody::momentum(mu, vel),
        &["mu", "mu_len", "vel", "vel_len", "out"],
    )?;
    // SAFETY: `out` is valid and non-null.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn angular_momentum_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    vel: V<T>,
    vel_len: usize,
    out: W<T>,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(vel, 4, "vel")?;
    nn(out, 6, "out")?;
    // SAFETY: see `sl`.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: see `sl`.
    let pos = unsafe { sl(pos, pos_len) };
    // SAFETY: see `sl`.
    let vel = unsafe { sl(vel, vel_len) };
    let n = ["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"];
    let v = run(|| ricemath_nbody::angular_momentum(mu, pos, vel), &n)?;
    // SAFETY: `out` is valid and non-null.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn center_of_mass_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    vel: V<T>,
    vel_len: usize,
    out_pos: W<T>,
    out_vel: W<T>,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(vel, 4, "vel")?;
    nn(out_pos, 6, "out_pos")?;
    nn(out_vel, 7, "out_vel")?;
    // SAFETY: see `sl`.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: see `sl`.
    let pos = unsafe { sl(pos, pos_len) };
    // SAFETY: see `sl`.
    let vel = unsafe { sl(vel, vel_len) };
    let n = [
        "mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out_pos", "out_vel",
    ];
    let [r, v] = run(|| ricemath_nbody::center_of_mass(mu, pos, vel), &n)?;
    // SAFETY: `out_pos` is valid and non-null.
    unsafe { put(out_pos, r) };
    // SAFETY: `out_vel` is valid and non-null.
    unsafe { put(out_vel, v) };
    Ok(())
}

unsafe fn to_center_of_mass_frame_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: W<T>,
    pos_len: usize,
    vel: W<T>,
    vel_len: usize,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(vel, 4, "vel")?;
    ov(pos, pos_len, mu, mu_len, 2, "pos")?;
    ov(vel, vel_len, mu, mu_len, 4, "vel")?;
    ov(vel, vel_len, pos, pos_len, 4, "vel")?;
    // SAFETY: see `sl`.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: see `slm`.
    let pos = unsafe { slm(pos, pos_len) };
    // SAFETY: see `slm`.
    let vel = unsafe { slm(vel, vel_len) };
    let n = ["mu", "mu_len", "pos", "pos_len", "vel", "vel_len"];
    run(|| ricemath_nbody::to_center_of_mass_frame(mu, pos, vel), &n)
}

unsafe fn min_free_fall_time_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    out: *mut T,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(out, 4, "out")?;
    // SAFETY: see `sl`.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: see `sl`.
    let pos = unsafe { sl(pos, pos_len) };
    let v = run(
        || ricemath_nbody::min_free_fall_time(mu, pos),
        &["mu", "mu_len", "pos", "pos_len", "out"],
    )?;
    // SAFETY: `out` is valid and non-null.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn min_crossing_time_impl<T: Float>(
    pos: V<T>,
    pos_len: usize,
    vel: V<T>,
    vel_len: usize,
    out: *mut T,
) -> R {
    nn(pos, 0, "pos")?;
    nn(vel, 2, "vel")?;
    nn(out, 4, "out")?;
    // SAFETY: see `sl`.
    let pos = unsafe { sl(pos, pos_len) };
    // SAFETY: see `sl`.
    let vel = unsafe { sl(vel, vel_len) };
    let v = run(
        || ricemath_nbody::min_crossing_time(pos, vel),
        &["pos", "pos_len", "vel", "vel_len", "out"],
    )?;
    // SAFETY: `out` is valid and non-null.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn hill_radius_impl<T: Float>(a: T, e: T, mu_body: T, mu_central: T, out: *mut T) -> R {
    nn(out, 4, "out")?;
    let v = run(
        || ricemath_nbody::hill_radius(a, e, mu_body, mu_central),
        &["a", "e", "mu_body", "mu_central", "out"],
    )?;
    // SAFETY: `out` is valid and non-null.
    unsafe { put(out, v) };
    Ok(())
}

/// One integration export; validation precedes all mutable slice creation.
macro_rules! integrator {
    ($name:ident, $t:ty, $core:ident) => {
        #[doc = concat!("Advances the system with `", stringify!($core), "`; array lengths count bodies.")]
        /// Arrays retain the state left by the core, including on error: input errors leave
        /// them unchanged; a force error during integration retains the state where it stopped.
        ///
        /// # Safety
        /// Each array pointer is null or aligned and valid for its body count (three values
        /// per body except `mu`). Mutable arrays must be writable. `detail` is null or a
        /// separate aligned writable struct. Overlapping mutable arrays are rejected.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(mu: *const $t, mu_len: usize, pos: W<$t>, pos_len: usize,
            vel: W<$t>, vel_len: usize, acc: W<$t>, acc_len: usize, softening: $t,
            dt: $t, steps: u32, detail: *mut RmNbodyErrorDetail) -> i32 {
            let result = (|| {
                nn(mu, 0, "mu")?;
                nn(pos, 2, "pos")?;
                nn(vel, 4, "vel")?;
                nn(acc, 6, "acc")?;
                ov(pos, pos_len, mu, mu_len, 2, "pos")?;
                ov(vel, vel_len, mu, mu_len, 4, "vel")?;
                ov(vel, vel_len, pos, pos_len, 4, "vel")?;
                ov(acc, acc_len, mu, mu_len, 6, "acc")?;
                ov(acc, acc_len, pos, pos_len, 6, "acc")?;
                ov(acc, acc_len, vel, vel_len, 6, "acc")?;
                // SAFETY: non-null valid input array, with no mutable overlap.
                let mu = unsafe { sl(mu, mu_len) };
                // SAFETY: non-null writable array, with all overlaps checked.
                let pos = unsafe { slm(pos, pos_len) };
                // SAFETY: non-null writable array, with all overlaps checked.
                let vel = unsafe { slm(vel, vel_len) };
                // SAFETY: non-null writable array, with all overlaps checked.
                let acc = unsafe { slm(acc, acc_len) };
                run(|| $core(mu, pos, vel, acc, softening, dt, steps),
                    &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "acc", "acc_len", "softening", "dt", "steps"])
            })();
            finish(result, detail)
        }
    };
}

/// Coordinate exports share the same input and output array shape.
macro_rules! jacobi {
    ($name:ident, $t:ty, $core:ident) => {
        #[doc = concat!("Converts coordinates with `", stringify!($core), "`; array lengths count bodies.")]
        /// Output arrays are written by the core; after an arithmetic error their values
        /// are unspecified. Input errors leave them unchanged.
        ///
        /// # Safety
        /// Each array pointer is null or aligned and valid for its body count (three values
        /// per body except `mu`). Outputs must be writable; their overlaps are rejected.
        /// `detail` is null or a separate aligned writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(mu: *const $t, mu_len: usize, pos: V<$t>, pos_len: usize,
            vel: V<$t>, vel_len: usize, out_pos: W<$t>, out_pos_len: usize,
            out_vel: W<$t>, out_vel_len: usize, detail: *mut RmNbodyErrorDetail) -> i32 {
            let result = (|| {
                nn(mu, 0, "mu")?;
                nn(pos, 2, "pos")?;
                nn(vel, 4, "vel")?;
                nn(out_pos, 6, "out_pos")?;
                nn(out_vel, 8, "out_vel")?;
                ov(out_pos, out_pos_len, mu, mu_len, 6, "out_pos")?;
                ov(out_pos, out_pos_len, pos, pos_len, 6, "out_pos")?;
                ov(out_pos, out_pos_len, vel, vel_len, 6, "out_pos")?;
                ov(out_vel, out_vel_len, mu, mu_len, 8, "out_vel")?;
                ov(out_vel, out_vel_len, pos, pos_len, 8, "out_vel")?;
                ov(out_vel, out_vel_len, vel, vel_len, 8, "out_vel")?;
                ov(out_vel, out_vel_len, out_pos, out_pos_len, 8, "out_vel")?;
                // SAFETY: non-null valid input array, with no mutable overlap.
                let mu = unsafe { sl(mu, mu_len) };
                // SAFETY: non-null valid input array, with no mutable overlap.
                let pos = unsafe { sl(pos, pos_len) };
                // SAFETY: non-null valid input array, with no mutable overlap.
                let vel = unsafe { sl(vel, vel_len) };
                // SAFETY: non-null writable array, with all overlaps checked.
                let out_pos = unsafe { slm(out_pos, out_pos_len) };
                // SAFETY: non-null writable array, with all overlaps checked.
                let out_vel = unsafe { slm(out_vel, out_vel_len) };
                run(|| ricemath_nbody::$core(mu, pos, vel, out_pos, out_vel),
                    &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out_pos", "out_pos_len", "out_vel", "out_vel_len"])
            })();
            finish(result, detail)
        }
    };
}

unsafe fn closest_pair_impl<T: Float>(
    pos: V<T>,
    pos_len: usize,
    out_i: *mut usize,
    out_j: *mut usize,
    out_distance: *mut T,
) -> R {
    nn(pos, 0, "pos")?;
    nn(out_i, 2, "out_i")?;
    nn(out_j, 3, "out_j")?;
    nn(out_distance, 4, "out_distance")?;
    // SAFETY: non-null valid input array.
    let pos = unsafe { sl(pos, pos_len) };
    let (i, j, distance) = run(
        || ricemath_nbody::closest_pair(pos),
        &["pos", "pos_len", "out_i", "out_j", "out_distance"],
    )?;
    // SAFETY: valid non-null output, core input borrows have ended.
    unsafe { put(out_i, i) };
    // SAFETY: valid non-null output, core input borrows have ended.
    unsafe { put(out_j, j) };
    // SAFETY: valid non-null output, core input borrows have ended.
    unsafe { put(out_distance, distance) };
    Ok(())
}

unsafe fn linear_closest_approach_impl<T: Float>(
    r1: V<T>,
    v1: V<T>,
    r2: V<T>,
    v2: V<T>,
    dt: T,
    out: *mut [T; 2],
) -> R {
    nn(r1, 0, "r1")?;
    nn(v1, 1, "v1")?;
    nn(r2, 2, "r2")?;
    nn(v2, 3, "v2")?;
    nn(out, 5, "out")?;
    // SAFETY: each pointer is non-null and valid for one vector; copies may overlap.
    let r1 = unsafe { r1.read() };
    // SAFETY: non-null pointer valid for one vector, read by value.
    let v1 = unsafe { v1.read() };
    // SAFETY: non-null pointer valid for one vector, read by value.
    let r2 = unsafe { r2.read() };
    // SAFETY: non-null pointer valid for one vector, read by value.
    let v2 = unsafe { v2.read() };
    let value = run(
        || ricemath_nbody::linear_closest_approach(r1, v1, r2, v2, dt),
        &["r1", "v1", "r2", "v2", "dt", "out"],
    )?;
    // SAFETY: valid non-null output of two values; all inputs have been copied.
    unsafe { put(out, value) };
    Ok(())
}

/// The C type of an argument kind for the float type `$t`.
macro_rules! cty {
    ($t:ty, p) => { *const $t };
    ($t:ty, v) => { *const [$t; 3] };
    ($t:ty, w) => { *mut [$t; 3] };
    ($t:ty, o) => { *mut $t };
    ($t:ty, s) => { $t };
    ($t:ty, l) => { usize };
    ($t:ty, c) => { u32 };
    ($t:ty, u) => { *mut usize };
    ($t:ty, q) => { *mut [$t; 2] };
}

unsafe fn add_impl<T: Float>(a: V<T>, b: V<T>, out: W<T>) -> R {
    nn(a, 0, "a")?;
    nn(b, 1, "b")?;
    nn(out, 2, "out")?;
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let a = unsafe { a.read() };
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let b = unsafe { b.read() };
    // SAFETY: non-null output is valid for one result.
    unsafe { put(out, ricemath_nbody::vector::add(a, b)) };
    Ok(())
}

unsafe fn sub_impl<T: Float>(a: V<T>, b: V<T>, out: W<T>) -> R {
    nn(a, 0, "a")?;
    nn(b, 1, "b")?;
    nn(out, 2, "out")?;
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let a = unsafe { a.read() };
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let b = unsafe { b.read() };
    // SAFETY: non-null output is valid for one result.
    unsafe { put(out, ricemath_nbody::vector::sub(a, b)) };
    Ok(())
}

unsafe fn scale_impl<T: Float>(s: T, a: V<T>, out: W<T>) -> R {
    nn(a, 1, "a")?;
    nn(out, 2, "out")?;
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let a = unsafe { a.read() };
    // SAFETY: non-null output is valid for one result.
    unsafe { put(out, ricemath_nbody::vector::scale(s, a)) };
    Ok(())
}

unsafe fn dot_impl<T: Float>(a: V<T>, b: V<T>, out: *mut T) -> R {
    nn(a, 0, "a")?;
    nn(b, 1, "b")?;
    nn(out, 2, "out")?;
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let a = unsafe { a.read() };
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let b = unsafe { b.read() };
    // SAFETY: non-null output is valid for one result.
    unsafe { put(out, ricemath_nbody::vector::dot(a, b)) };
    Ok(())
}

unsafe fn cross_impl<T: Float>(a: V<T>, b: V<T>, out: W<T>) -> R {
    nn(a, 0, "a")?;
    nn(b, 1, "b")?;
    nn(out, 2, "out")?;
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let a = unsafe { a.read() };
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let b = unsafe { b.read() };
    // SAFETY: non-null output is valid for one result.
    unsafe { put(out, ricemath_nbody::vector::cross(a, b)) };
    Ok(())
}

unsafe fn norm_impl<T: Float>(a: V<T>, out: *mut T) -> R {
    nn(a, 0, "a")?;
    nn(out, 1, "out")?;
    // SAFETY: non-null input is valid for one vector, copied before output writes.
    let a = unsafe { a.read() };
    // SAFETY: non-null output is valid for one result.
    unsafe { put(out, ricemath_nbody::vector::norm(a)) };
    Ok(())
}

unsafe fn kick_impl<T: Float>(vel: W<T>, vel_len: usize, acc: V<T>, acc_len: usize, h: T) -> R {
    nn(vel, 0, "vel")?;
    nn(acc, 2, "acc")?;
    ov(vel, vel_len, acc, acc_len, 2, "acc")?;
    // SAFETY: valid non-null arrays, with mutable overlap rejected.
    let vel = unsafe { slm(vel, vel_len) };
    // SAFETY: valid non-null input, with mutable overlap rejected.
    let acc = unsafe { sl(acc, acc_len) };
    ricemath_nbody::stages::kick(vel, acc, h);
    Ok(())
}

unsafe fn drift_impl<T: Float>(pos: W<T>, pos_len: usize, vel: V<T>, vel_len: usize, h: T) -> R {
    nn(pos, 0, "pos")?;
    nn(vel, 2, "vel")?;
    ov(pos, pos_len, vel, vel_len, 2, "vel")?;
    // SAFETY: valid non-null arrays, with mutable overlap rejected.
    let pos = unsafe { slm(pos, pos_len) };
    // SAFETY: valid non-null input, with mutable overlap rejected.
    let vel = unsafe { sl(vel, vel_len) };
    ricemath_nbody::stages::drift(pos, vel, h);
    Ok(())
}

unsafe fn changeover_weight_impl<T: Float>(r: T, r_crit: T, out: *mut T) -> R {
    nn(out, 2, "out")?;
    let value = run(
        || ricemath_nbody::encounter::changeover_weight(r, r_crit),
        &["r", "r_crit"],
    )?;
    // SAFETY: non-null output is valid for one scalar.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn changeover_weight_derivative_impl<T: Float>(r: T, r_crit: T, out: *mut T) -> R {
    nn(out, 2, "out")?;
    let value = run(
        || ricemath_nbody::encounter::changeover_weight_derivative(r, r_crit),
        &["r", "r_crit"],
    )?;
    // SAFETY: non-null output is valid for one scalar.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn mutual_hill_radius_impl<T: Float>(
    a1: T,
    a2: T,
    mu1: T,
    mu2: T,
    mu_central: T,
    out: *mut T,
) -> R {
    nn(out, 5, "out")?;
    let value = run(
        || ricemath_nbody::encounter::mutual_hill_radius(a1, a2, mu1, mu2, mu_central),
        &["a1", "a2", "mu1", "mu2", "mu_central"],
    )?;
    // SAFETY: non-null output is valid for one scalar.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn linear_collision_time_impl<T: Float>(
    r1: V<T>,
    v1: V<T>,
    r2: V<T>,
    v2: V<T>,
    radius_sum: T,
    dt: T,
    out_present: *mut usize,
    out: *mut T,
) -> R {
    nn(r1, 0, "r1")?;
    nn(v1, 1, "v1")?;
    nn(r2, 2, "r2")?;
    nn(v2, 3, "v2")?;
    nn(out_present, 6, "out_present")?;
    nn(out, 7, "out")?;
    // SAFETY: valid non-null input vector, read by value.
    let r1 = unsafe { r1.read() };
    // SAFETY: valid non-null input vector, read by value.
    let v1 = unsafe { v1.read() };
    // SAFETY: valid non-null input vector, read by value.
    let r2 = unsafe { r2.read() };
    // SAFETY: valid non-null input vector, read by value.
    let v2 = unsafe { v2.read() };
    let value = run(
        || ricemath_nbody::encounter::linear_collision_time(r1, v1, r2, v2, radius_sum, dt),
        &["r1", "v1", "r2", "v2", "radius_sum", "dt"],
    )?;
    // SAFETY: valid non-null scalar outputs; input copies have ended their borrows.
    unsafe { put(out_present, usize::from(value.is_some())) };
    // SAFETY: valid non-null scalar output.
    unsafe { put(out, value.unwrap_or(T::ZERO)) };
    Ok(())
}

unsafe fn merge_pair_impl<T: Float>(
    mu1: T,
    r1: V<T>,
    v1: V<T>,
    mu2: T,
    r2: V<T>,
    v2: V<T>,
    out: *mut T,
) -> R {
    nn(r1, 1, "r1")?;
    nn(v1, 2, "v1")?;
    nn(r2, 4, "r2")?;
    nn(v2, 5, "v2")?;
    nn(out, 6, "out")?;
    // SAFETY: valid non-null input vector, read by value.
    let r1 = unsafe { r1.read() };
    // SAFETY: valid non-null input vector, read by value.
    let v1 = unsafe { v1.read() };
    // SAFETY: valid non-null input vector, read by value.
    let r2 = unsafe { r2.read() };
    // SAFETY: valid non-null input vector, read by value.
    let v2 = unsafe { v2.read() };
    let (mu, pos, vel) = run(
        || ricemath_nbody::encounter::merge_pair(mu1, r1, v1, mu2, r2, v2),
        &["mu1", "r1", "v1", "mu2", "r2", "v2"],
    )?;
    let [px, py, pz] = pos;
    let [vx, vy, vz] = vel;
    // SAFETY: non-null output is aligned and valid for seven contiguous values.
    unsafe { put(out.cast::<[T; 7]>(), [mu, px, py, pz, vx, vy, vz]) };
    Ok(())
}

/// One export: the C name, the float type, the implementation and the typed arguments.
macro_rules! export {
    ($name:ident, $t:ty, wisdom_holman_impl, $($args:tt)*) => {
        wisdom_holman_export!($name, $t);
    };
    ($name:ident, $t:ty, leapfrog_kdk_compensated_impl, $($args:tt)*) => {
        leapfrog_kdk_compensated_export!($name, $t);
    };
    ($name:ident, $t:ty, $imp:ident, $($arg:ident: $k:tt),* $(; $doc:literal)?) => {
        $(#[doc = $doc])?
        /// C function of the core function of the same name; see the crate documentation.
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid for its length (`3 * len` values for a vector array,
        /// the number of values stated above for outputs), and each mutable array is valid
        /// for writes. Outputs otherwise have one scalar or one three-value vector.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: cty!($t, $k)),*, detail: *mut RmNbodyErrorDetail) -> i32 {
            // SAFETY: the C caller keeps the contract of this function.
            let result = unsafe { $imp::<$t>($($arg),*) };
            finish(result, detail)
        }
    };
}

export!(rm_nbody_accelerations, f64, accelerations_impl, mu: p, mu_len: l, pos: v, pos_len: l, softening: s, acc: w, acc_len: l);
export!(rm_nbody_accelerations_f32, f32, accelerations_impl, mu: p, mu_len: l, pos: v, pos_len: l, softening: s, acc: w, acc_len: l);
export!(rm_nbody_energy, f64, energy_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, softening: s, out: o);
export!(rm_nbody_energy_f32, f32, energy_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, softening: s, out: o);
export!(rm_nbody_momentum, f64, momentum_impl, mu: p, mu_len: l, vel: v, vel_len: l, out: w);
export!(rm_nbody_momentum_f32, f32, momentum_impl, mu: p, mu_len: l, vel: v, vel_len: l, out: w);
export!(rm_nbody_angular_momentum, f64, angular_momentum_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out: w);
export!(rm_nbody_angular_momentum_f32, f32, angular_momentum_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out: w);
export!(rm_nbody_center_of_mass, f64, center_of_mass_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out_pos: w, out_vel: w);
export!(rm_nbody_center_of_mass_f32, f32, center_of_mass_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out_pos: w, out_vel: w);
export!(rm_nbody_to_center_of_mass_frame, f64, to_center_of_mass_frame_impl, mu: p, mu_len: l, pos: w, pos_len: l, vel: w, vel_len: l);
export!(rm_nbody_to_center_of_mass_frame_f32, f32, to_center_of_mass_frame_impl, mu: p, mu_len: l, pos: w, pos_len: l, vel: w, vel_len: l);
export!(rm_nbody_min_free_fall_time, f64, min_free_fall_time_impl, mu: p, mu_len: l, pos: v, pos_len: l, out: o);
export!(rm_nbody_min_free_fall_time_f32, f32, min_free_fall_time_impl, mu: p, mu_len: l, pos: v, pos_len: l, out: o);
export!(rm_nbody_min_crossing_time, f64, min_crossing_time_impl, pos: v, pos_len: l, vel: v, vel_len: l, out: o);
export!(rm_nbody_min_crossing_time_f32, f32, min_crossing_time_impl, pos: v, pos_len: l, vel: v, vel_len: l, out: o);
export!(rm_nbody_hill_radius, f64, hill_radius_impl, a: s, e: s, mu_body: s, mu_central: s, out: o);
export!(rm_nbody_hill_radius_f32, f32, hill_radius_impl, a: s, e: s, mu_body: s, mu_central: s, out: o);
export!(rm_nbody_virial_ratio, f64, virial_ratio_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, softening: s, out: o);
export!(rm_nbody_virial_ratio_f32, f32, virial_ratio_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, softening: s, out: o);

integrator!(rm_nbody_leapfrog_kdk, f64, leapfrog_kdk);
integrator!(rm_nbody_leapfrog_dkd, f64, leapfrog_dkd);
integrator!(rm_nbody_yoshida4, f64, yoshida4);
integrator!(rm_nbody_yoshida6, f64, yoshida6);
integrator!(rm_nbody_triple_jump6, f64, triple_jump6);
integrator!(rm_nbody_triple_jump8, f64, triple_jump8);
jacobi!(rm_nbody_to_jacobi, f64, to_jacobi);
jacobi!(rm_nbody_from_jacobi, f64, from_jacobi);
export!(rm_nbody_closest_pair, f64, closest_pair_impl, pos: v, pos_len: l, out_i: u, out_j: u, out_distance: o; "Finds the first closest pair; `pos_len` counts bodies, outputs are two indices and a distance.");
export!(rm_nbody_linear_closest_approach, f64, linear_closest_approach_impl, r1: v, v1: v, r2: v, v2: v, dt: s, out: q; "Finds straight-line closest approach; each input has three values, out has two: time and distance. Input vectors may overlap.");
integrator!(rm_nbody_leapfrog_kdk_f32, f32, leapfrog_kdk);
integrator!(rm_nbody_leapfrog_dkd_f32, f32, leapfrog_dkd);
integrator!(rm_nbody_yoshida4_f32, f32, yoshida4);
integrator!(rm_nbody_yoshida6_f32, f32, yoshida6);
integrator!(rm_nbody_triple_jump6_f32, f32, triple_jump6);
integrator!(rm_nbody_triple_jump8_f32, f32, triple_jump8);
jacobi!(rm_nbody_to_jacobi_f32, f32, to_jacobi);
jacobi!(rm_nbody_from_jacobi_f32, f32, from_jacobi);
export!(rm_nbody_closest_pair_f32, f32, closest_pair_impl, pos: v, pos_len: l, out_i: u, out_j: u, out_distance: o; "Finds the first closest pair; `pos_len` counts bodies, outputs are two indices and a distance.");
export!(rm_nbody_linear_closest_approach_f32, f32, linear_closest_approach_impl, r1: v, v1: v, r2: v, v2: v, dt: s, out: q; "Finds straight-line closest approach; each input has three values, out has two: time and distance. Input vectors may overlap.");

export!(rm_nbody_add, f64, add_impl, a: v, b: v, out: w);
export!(rm_nbody_add_f32, f32, add_impl, a: v, b: v, out: w);
export!(rm_nbody_sub, f64, sub_impl, a: v, b: v, out: w);
export!(rm_nbody_sub_f32, f32, sub_impl, a: v, b: v, out: w);
export!(rm_nbody_scale, f64, scale_impl, s: s, a: v, out: w);
export!(rm_nbody_scale_f32, f32, scale_impl, s: s, a: v, out: w);
export!(rm_nbody_dot, f64, dot_impl, a: v, b: v, out: o);
export!(rm_nbody_dot_f32, f32, dot_impl, a: v, b: v, out: o);
export!(rm_nbody_cross, f64, cross_impl, a: v, b: v, out: w);
export!(rm_nbody_cross_f32, f32, cross_impl, a: v, b: v, out: w);
export!(rm_nbody_norm, f64, norm_impl, a: v, out: o);
export!(rm_nbody_norm_f32, f32, norm_impl, a: v, out: o);
export!(rm_nbody_kick, f64, kick_impl, vel: w, vel_len: l, acc: v, acc_len: l, h: s);
export!(rm_nbody_kick_f32, f32, kick_impl, vel: w, vel_len: l, acc: v, acc_len: l, h: s);
export!(rm_nbody_drift, f64, drift_impl, pos: w, pos_len: l, vel: v, vel_len: l, h: s);
export!(rm_nbody_drift_f32, f32, drift_impl, pos: w, pos_len: l, vel: v, vel_len: l, h: s);
export!(rm_nbody_changeover_weight, f64, changeover_weight_impl, r: s, r_crit: s, out: o);
export!(rm_nbody_changeover_weight_f32, f32, changeover_weight_impl, r: s, r_crit: s, out: o);
export!(rm_nbody_changeover_weight_derivative, f64, changeover_weight_derivative_impl, r: s, r_crit: s, out: o);
export!(rm_nbody_changeover_weight_derivative_f32, f32, changeover_weight_derivative_impl, r: s, r_crit: s, out: o);
export!(rm_nbody_mutual_hill_radius, f64, mutual_hill_radius_impl, a1: s, a2: s, mu1: s, mu2: s, mu_central: s, out: o);
export!(rm_nbody_mutual_hill_radius_f32, f32, mutual_hill_radius_impl, a1: s, a2: s, mu1: s, mu2: s, mu_central: s, out: o);
export!(rm_nbody_linear_collision_time, f64, linear_collision_time_impl, r1: v, v1: v, r2: v, v2: v, radius_sum: s, dt: s, out_present: u, out: o);
export!(rm_nbody_linear_collision_time_f32, f32, linear_collision_time_impl, r1: v, v1: v, r2: v, v2: v, radius_sum: s, dt: s, out_present: u, out: o);
export!(rm_nbody_merge_pair, f64, merge_pair_impl, mu1: s, r1: v, v1: v, mu2: s, r2: v, v2: v, out: o; "Merge two bodies; out holds seven values: combined mu, position and velocity.");
export!(rm_nbody_merge_pair_f32, f32, merge_pair_impl, mu1: s, r1: v, v1: v, mu2: s, r2: v, v2: v, out: o; "Merge two bodies; out holds seven values: combined mu, position and velocity.");
integrator!(rm_nbody_suzuki4, f64, suzuki4);
integrator!(rm_nbody_suzuki4_f32, f32, suzuki4);
integrator!(rm_nbody_suzuki6, f64, suzuki6);
integrator!(rm_nbody_suzuki6_f32, f32, suzuki6);

/// The kind of a code: the low 8 bits.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the kind of a code, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

const VERSION_LEN: usize = ricemath_nbody::VERSION.len() + 1;

static VERSION_Z: [u8; VERSION_LEN] = const {
    let mut a = [0_u8; VERSION_LEN];
    let mut rest = ricemath_nbody::VERSION.as_bytes();
    let mut dst: &mut [u8] = &mut a;
    while let ([b, tail @ ..], [d, dtail @ ..]) = (rest, dst) {
        *d = *b;
        rest = tail;
        dst = dtail;
    }
    a
};

/// The version of the core crate, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_version() -> *const c_char {
    VERSION_Z.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::null;
    use core::ptr::null_mut;
    use ricemath_nbody as core_fns;

    /// A call of an export; the arrays of each test are valid for their lengths.
    macro_rules! c {
        ($call:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: the pointers are valid arrays of the stated lengths, or null on purpose.
            let r = unsafe { $call($($arg),*, null_mut()) };
            r
        }};
    }

    macro_rules! checked {
        ($d:ident, $detailed:ident, $out:ident; $call:ident($($arg:expr),*), $code:expr, $field:expr, $reason:expr) => {{
            $d = dirty_detail();
            let ptr = if $detailed { &raw mut $d } else { null_mut() };
            // SAFETY: valid arrays and output, or null/overlapping to test rejection;
            // detail is a separate aligned writable struct or null.
            let code = unsafe { $call($($arg),*, ptr) };
            assert_eq!(code, $code);
            if $detailed { check_detail(&$d, $code, $field, $reason); }
            assert_eq!($out.to_bits(), M.to_bits());
        }};
    }

    macro_rules! tests_for {
        ($m:ident, $t:ty, $u:ty, $acc:ident, $en:ident, $mom:ident, $am:ident, $com:ident, $tocom:ident,
         $ff:ident, $cr:ident, $hill:ident, $vir:ident,
         $kdk:ident, $dkd:ident, $y4:ident, $j6:ident, $j8:ident, $to:ident, $from:ident, $pair:ident, $linear:ident) => {
            mod $m {
                use super::*;
                const MU: [$t; 3] = [1.0, 0.1, 0.01];
                const POS: [[$t; 3]; 3] = [[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [-3.0, 0.5, 0.2]];
                const VEL: [[$t; 3]; 3] = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.2, -0.5, 0.1]];
                const M: $t = 7.0;
                const MV: [$t; 3] = [M; 3];

                fn bits(v: [$t; 3]) -> [$u; 3] {
                    v.map(<$t>::to_bits)
                }


                #[test]
                fn integrators_same_bits() {
                    type CIntegrator = unsafe extern "C" fn(*const $t, usize, W<$t>, usize, W<$t>, usize, W<$t>, usize, $t, $t, u32, *mut RmNbodyErrorDetail) -> i32;
                    type CoreIntegrator = fn(&[$t], &mut [[$t; 3]], &mut [[$t; 3]], &mut [[$t; 3]], $t, $t, u32) -> Result<(), Error>;
                    let calls: [(CIntegrator, CoreIntegrator); 5] = [($kdk, core_fns::leapfrog_kdk::<$t>),
                        ($dkd, core_fns::leapfrog_dkd::<$t>), ($y4, core_fns::yoshida4::<$t>),
                        ($j6, core_fns::triple_jump6::<$t>), ($j8, core_fns::triple_jump8::<$t>)];
                    for (c_fn, core_fn) in calls {
                        for steps in [0, 1, 10] {
                            let (mut p, mut v, mut a) = (POS, VEL, [MV; 3]);
                            let (mut wp, mut wv, mut wa) = (p, v, a);
                            assert_eq!(c!(c_fn(MU.as_ptr(), 3, p.as_mut_ptr(), 3, v.as_mut_ptr(), 3,
                                a.as_mut_ptr(), 3, 0.01, 0.01, steps)), 0);
                            assert_eq!(core_fn(&MU, &mut wp, &mut wv, &mut wa, 0.01, 0.01, steps), Ok(()));
                            assert_eq!((p.map(bits), v.map(bits), a.map(bits)), (wp.map(bits), wv.map(bits), wa.map(bits)));
                        }
                    }
                }

                #[test]
                fn jacobi_and_encounters_same_bits() {
                    type CJacobi = unsafe extern "C" fn(*const $t, usize, V<$t>, usize, V<$t>, usize, W<$t>, usize, W<$t>, usize, *mut RmNbodyErrorDetail) -> i32;
                    type CoreJacobi = fn(&[$t], &[[$t; 3]], &[[$t; 3]], &mut [[$t; 3]], &mut [[$t; 3]]) -> Result<(), Error>;
                    let calls: [(CJacobi, CoreJacobi); 2] = [($to, core_fns::to_jacobi::<$t>), ($from, core_fns::from_jacobi::<$t>)];
                    for (c_fn, core_fn) in calls {
                        let (mut p, mut v, mut wp, mut wv) = ([MV; 3], [MV; 3], [MV; 3], [MV; 3]);
                        assert_eq!(c!(c_fn(MU.as_ptr(), 3, POS.as_ptr(), 3, VEL.as_ptr(), 3,
                            p.as_mut_ptr(), 3, v.as_mut_ptr(), 3)), 0);
                        assert_eq!(core_fn(&MU, &POS, &VEL, &mut wp, &mut wv), Ok(()));
                        assert_eq!((p.map(bits), v.map(bits)), (wp.map(bits), wv.map(bits)));
                    }
                    let (mut i, mut j, mut d) = (99, 99, M);
                    assert_eq!(c!($pair(POS.as_ptr(), 3, &raw mut i, &raw mut j, &raw mut d)), 0);
                    assert_eq!(Ok((i, j, d.to_bits())), core_fns::closest_pair(&POS).map(|(i,j,d)| (i,j,d.to_bits())));
                    for (r1, v1, r2, v2, dt) in [([0.0; 3], [0.0; 3], [2.0,1.0,0.0], [-1.0,0.0,0.0], 4.0),
                        ([0.0; 3], [1.0,0.0,0.0], [3.0,1.0,0.0], [0.0; 3], 10.0)] {
                        let mut out = [M; 2];
                        assert_eq!(c!($linear(&raw const r1, &raw const v1, &raw const r2, &raw const v2, dt, &raw mut out)), 0);
                        assert_eq!(Ok(out.map(<$t>::to_bits)), core_fns::linear_closest_approach(r1,v1,r2,v2,dt).map(|a| a.map(<$t>::to_bits)));
                    }
                }

                #[test]
                fn integrator_encounter_doc_examples() {
                    let (mut p, mut v, mut a) = ([[0.0; 3]], [[2.0,0.0,0.0]], [[M; 3]]);
                    assert_eq!(c!($kdk([1.0].as_ptr(), 1, p.as_mut_ptr(), 1, v.as_mut_ptr(), 1, a.as_mut_ptr(), 1, 0.0, 0.5, 2)), 0);
                    assert_eq!(p.map(bits), [[2.0,0.0,0.0]].map(bits));
                    let (mut i, mut j, mut d) = (99,99,M);
                    assert_eq!(c!($pair([[0.0; 3], [3.0,4.0,0.0]].as_ptr(), 2, &raw mut i, &raw mut j, &raw mut d)), 0);
                    assert_eq!((i,j,d.to_bits()), (0,1,<$t>::to_bits(5.0)));
                    let mut out = [M; 2];
                    assert_eq!(c!($linear(&[0.0; 3], &[0.0; 3], &[2.0,1.0,0.0], &[-1.0,0.0,0.0], 4.0, &raw mut out)), 0);
                    assert_eq!(out.map(<$t>::to_bits), [2.0,1.0].map(<$t>::to_bits));
                }

                #[test]
                fn new_errors_and_details() {
                    for detailed in [true, false] {
                        let mut detail = dirty_detail();
                        let dp = if detailed { &raw mut detail } else { null_mut() };
                        let (mut p, mut v, mut a) = (POS, VEL, [MV; 3]);
                        // SAFETY: arrays are valid, detail is separate or null.
                        assert_eq!(unsafe { $y4(MU.as_ptr(),3,p.as_mut_ptr(),3,v.as_mut_ptr(),3,a.as_mut_ptr(),3,0.01,<$t>::NAN,1,dp) },2561);
                        if detailed { check_detail(&detail,2561,"dt","must be finite"); }
                        assert_eq!((p.map(bits),v.map(bits),a.map(bits)),(POS.map(bits),VEL.map(bits),[MV; 3].map(bits)));
                        let (mut i,mut j,mut d) = (99,99,M);
                        // SAFETY: valid input and separate scalar outputs and detail.
                        assert_eq!(unsafe { $pair(POS.as_ptr(),1,&raw mut i,&raw mut j,&raw mut d,dp) },257);
                        if detailed { check_detail(&detail,257,"pos","must hold at least two bodies"); }
                        // SAFETY: null out_j is rejected before any output is written.
                        assert_eq!(unsafe { $pair(POS.as_ptr(),3,&raw mut i,null_mut(),&raw mut d,dp) },1027);
                        if detailed { check_detail(&detail,1027,"out_j","the pointer is null"); }
                        assert_eq!((i,j,d.to_bits()),(99,99,M.to_bits()));
                    }
                    let (mut p,mut v,mut a) = (POS,VEL,[MV; 3]);
                    assert_eq!(c!($y4(MU.as_ptr(),3,p.as_mut_ptr(),3,v.as_mut_ptr(),3,a.as_mut_ptr(),2,0.01,0.01,1)),1793);
                    assert_eq!(c!($y4(MU.as_ptr(),3,p.as_mut_ptr(),3,v.as_mut_ptr(),3,null_mut(),3,0.01,0.01,1)),1795);
                    let ptr = p.as_mut_ptr();
                    assert_eq!(c!($y4(MU.as_ptr(),3,ptr,3,ptr,3,a.as_mut_ptr(),3,0.01,0.01,1)),1281);
                    assert_eq!((p.map(bits),v.map(bits),a.map(bits)),(POS.map(bits),VEL.map(bits),[MV; 3].map(bits)));
                    assert_eq!(c!($to(MU.as_ptr(),3,POS.as_ptr(),3,VEL.as_ptr(),3,p.as_mut_ptr(),3,v.as_mut_ptr(),2)),2305);
                    assert_eq!(c!($from(MU.as_ptr(),3,ptr,3,VEL.as_ptr(),3,ptr,3,v.as_mut_ptr(),3)),1793);
                    assert_eq!((p.map(bits),v.map(bits)),(POS.map(bits),VEL.map(bits)));
                    let mut out = [M; 2];
                    assert_eq!(c!($linear(&MV,&MV,&MV,&MV,-1.0,&raw mut out)),1281);
                    assert_eq!(c!($linear(&MV,&MV,null(),&MV,1.0,&raw mut out)),771);
                    assert_eq!(out.map(<$t>::to_bits), [M; 2].map(<$t>::to_bits));
                }

                #[test]
                fn caller_owned_details() {
                    let mut d;
                    let mut acc = [MV; 3];
                    let mut out = M;
                    for detailed in [true, false] {
                        checked!(d, detailed, out; $acc(MU.as_ptr(), 3, POS.as_ptr(), 3, -1.0, acc.as_mut_ptr(), 3),
                            1281, "softening", "must be at least 0");
                        assert_eq!(acc, [MV; 3]);
                        checked!(d, detailed, out; $hill(1.0, 1.0, 0.001, 1.0, &raw mut out),
                            513, "e", "must be finite, at least 0 and below 1");
                        let pos = [[0.0; 3]; 2];
                        checked!(d, detailed, out; $en(MU.as_ptr(), 2, pos.as_ptr(), 2, VEL.as_ptr(), 2, 0.0, &raw mut out),
                            2, "", "two bodies at the same position and softening 0");
                        checked!(d, detailed, out; $en(MU.as_ptr(), 3, POS.as_ptr(), 3, VEL.as_ptr(), 3, 0.0, null_mut()),
                            2051, "out", "the pointer is null");
                        let mut pos = POS;
                        let ptr = pos.as_mut_ptr();
                        checked!(d, detailed, out; $acc(MU.as_ptr(), 3, ptr, 3, 0.0, ptr, 3),
                            1537, "acc", "the array overlaps another array argument");
                        assert_eq!(pos, POS);
                        if detailed {
                            // SAFETY: out and detail are separate aligned writable objects.
                            assert_eq!(unsafe { $hill(1.0, 0.1, 0.001, 1.0, &raw mut out, &raw mut d) }, 0);
                            check_detail(&d, 0, "", "");
                            out = M;
                        }
                    }
                }

                #[cfg(feature = "std")]
                #[test]
                fn independent_thread_details() {
                    std::thread::scope(|scope| {
                        for (a, e, out_null, code, field) in [
                            (<$t>::NAN, 0.0, false, 257, "a"),
                            (1.0, 1.0, false, 513, "e"),
                            (1.0, 0.0, true, 1283, "out"),
                            (1.0, 0.0, false, 769, "mu_body"),
                        ] {
                            scope.spawn(move || {
                                let mut d = dirty_detail();
                                let mut out = 7.0;
                                let ptr = if out_null { null_mut() } else { &raw mut out };
                                assert_eq!(
                                    // SAFETY: output and detail are separate valid objects, or output is null.
                                    unsafe { $hill(a, e, -1.0, 1.0, ptr, &raw mut d) },
                                    code
                                );
                                assert_eq!(d.code, code);
                                check_text(&d.field, field);
                            });
                        }
                    });
                }

                #[test]
                fn same_bits_as_core() {
                    for s in [0.0, 0.1] {
                        let mut o = M;
                        assert_eq!(
                            c!($en(
                                MU.as_ptr(),
                                3,
                                POS.as_ptr(),
                                3,
                                VEL.as_ptr(),
                                3,
                                s,
                                &raw mut o
                            )),
                            0
                        );
                        assert_eq!(
                            Ok(o.to_bits()),
                            core_fns::energy(&MU, &POS, &VEL, s).map(<$t>::to_bits)
                        );
                        o = M;
                        assert_eq!(
                            c!($vir(
                                MU.as_ptr(),
                                3,
                                POS.as_ptr(),
                                3,
                                VEL.as_ptr(),
                                3,
                                s,
                                &raw mut o
                            )),
                            0
                        );
                        assert_eq!(
                            Ok(o.to_bits()),
                            core_fns::virial_ratio(&MU, &POS, &VEL, s).map(<$t>::to_bits)
                        );
                    }
                }

                #[test]
                fn field_and_invariants_same_bits() {
                    for s in [0.0, 0.1] {
                        let (mut v3, mut w3) = (MV, MV);
                        let mut acc = [MV; 3];
                        assert_eq!(
                            c!($acc(
                                MU.as_ptr(),
                                3,
                                POS.as_ptr(),
                                3,
                                s,
                                acc.as_mut_ptr(),
                                3
                            )),
                            0
                        );
                        let mut want = [MV; 3];
                        assert_eq!(core_fns::accelerations(&MU, &POS, s, &mut want), Ok(()));
                        assert_eq!(acc.map(bits), want.map(bits));
                        assert_eq!(c!($mom(MU.as_ptr(), 3, VEL.as_ptr(), 3, &raw mut v3)), 0);
                        assert_eq!(Ok(bits(v3)), core_fns::momentum(&MU, &VEL).map(bits));
                        assert_eq!(
                            c!($am(
                                MU.as_ptr(),
                                3,
                                POS.as_ptr(),
                                3,
                                VEL.as_ptr(),
                                3,
                                &raw mut v3
                            )),
                            0
                        );
                        assert_eq!(
                            Ok(bits(v3)),
                            core_fns::angular_momentum(&MU, &POS, &VEL).map(bits)
                        );
                        assert_eq!(
                            c!($com(
                                MU.as_ptr(),
                                3,
                                POS.as_ptr(),
                                3,
                                VEL.as_ptr(),
                                3,
                                &raw mut v3,
                                &raw mut w3
                            )),
                            0
                        );
                        let want = core_fns::center_of_mass(&MU, &POS, &VEL)
                            .map(|[a, b]| [bits(a), bits(b)]);
                        assert_eq!(Ok([bits(v3), bits(w3)]), want);
                    }
                }

                #[test]
                fn frame_and_timescales_same_bits() {
                    let (mut pos, mut vel) = (POS, VEL);
                    assert_eq!(
                        c!($tocom(
                            MU.as_ptr(),
                            3,
                            pos.as_mut_ptr(),
                            3,
                            vel.as_mut_ptr(),
                            3
                        )),
                        0
                    );
                    let (mut wp, mut wv) = (POS, VEL);
                    assert_eq!(
                        core_fns::to_center_of_mass_frame(&MU, &mut wp, &mut wv),
                        Ok(())
                    );
                    assert_eq!((pos.map(bits), vel.map(bits)), (wp.map(bits), wv.map(bits)));
                    let mut o = M;
                    assert_eq!(c!($ff(MU.as_ptr(), 3, POS.as_ptr(), 3, &raw mut o)), 0);
                    assert_eq!(
                        Ok(o.to_bits()),
                        core_fns::min_free_fall_time(&MU, &POS).map(<$t>::to_bits)
                    );
                    assert_eq!(c!($cr(POS.as_ptr(), 3, VEL.as_ptr(), 3, &raw mut o)), 0);
                    assert_eq!(
                        Ok(o.to_bits()),
                        core_fns::min_crossing_time(&POS, &VEL).map(<$t>::to_bits)
                    );
                    assert_eq!(c!($hill(1.0, 0.1, 0.001, 1.0, &raw mut o)), 0);
                    assert_eq!(
                        Ok(o.to_bits()),
                        core_fns::hill_radius::<$t>(1.0, 0.1, 0.001, 1.0).map(<$t>::to_bits)
                    );
                }

                #[test]
                fn doc_examples() {
                    let mut v = MV;
                    let (mu, vel): ([$t; 1], [[$t; 3]; 1]) = ([2.0], [[1.0, -2.0, 0.5]]);
                    assert_eq!(c!($mom(mu.as_ptr(), 1, vel.as_ptr(), 1, &raw mut v)), 0);
                    assert_eq!(v, [2.0, -4.0, 1.0]);
                    let (mu, pos): ([$t; 2], [[$t; 3]; 2]) =
                        ([1.0; 2], [[0.0; 3], [2.0, 4.0, 6.0]]);
                    let vel: [[$t; 3]; 2] = [[1.0, 0.0, 0.0]; 2];
                    let mut w = MV;
                    assert_eq!(
                        c!($com(
                            mu.as_ptr(),
                            2,
                            pos.as_ptr(),
                            2,
                            vel.as_ptr(),
                            2,
                            &raw mut v,
                            &raw mut w
                        )),
                        0
                    );
                    assert_eq!((v, w), ([1.0, 2.0, 3.0], [1.0, 0.0, 0.0]));
                }

                #[test]
                fn core_errors_keep_outputs() {
                    let mut acc = [MV; 2];
                    assert_eq!(
                        c!($acc(
                            MU.as_ptr(),
                            3,
                            POS.as_ptr(),
                            3,
                            0.0,
                            acc.as_mut_ptr(),
                            2
                        )),
                        1537
                    );
                    assert_eq!(acc, [MV; 2]);
                    let bad: [$t; 3] = [-1.0, 0.1, 0.01];
                    let mut acc = [MV; 3];
                    assert_eq!(
                        c!($acc(
                            bad.as_ptr(),
                            3,
                            POS.as_ptr(),
                            3,
                            0.0,
                            acc.as_mut_ptr(),
                            3
                        )),
                        257
                    );
                    assert_eq!(
                        c!($acc(
                            MU.as_ptr(),
                            3,
                            POS.as_ptr(),
                            3,
                            -1.0,
                            acc.as_mut_ptr(),
                            3
                        )),
                        1281
                    );
                    assert_eq!(acc, [MV; 3]);
                    let mut o = M;
                    assert_eq!(c!($hill(1.0, 1.0, 0.001, 1.0, &raw mut o)), 513);
                    let (mu, pos, vel): ([$t; 2], [[$t; 3]; 2], [[$t; 3]; 2]) =
                        ([1.0; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
                    assert_eq!(
                        c!($en(
                            mu.as_ptr(),
                            2,
                            pos.as_ptr(),
                            2,
                            vel.as_ptr(),
                            2,
                            0.0,
                            &raw mut o
                        )),
                        2
                    );
                    assert_eq!(o.to_bits(), M.to_bits());
                }

                #[test]
                fn null_and_overlap() {
                    let mut o = M;
                    assert_eq!(
                        c!($en(
                            null(),
                            3,
                            POS.as_ptr(),
                            3,
                            VEL.as_ptr(),
                            3,
                            0.0,
                            &raw mut o
                        )),
                        259
                    );
                    assert_eq!(
                        c!($en(
                            null(),
                            0,
                            POS.as_ptr(),
                            3,
                            VEL.as_ptr(),
                            3,
                            0.0,
                            &raw mut o
                        )),
                        259
                    );
                    assert_eq!(
                        c!($en(
                            MU.as_ptr(),
                            3,
                            POS.as_ptr(),
                            3,
                            VEL.as_ptr(),
                            3,
                            0.0,
                            null_mut()
                        )),
                        2051
                    );
                    assert_eq!(o.to_bits(), M.to_bits());
                    let mut pos = POS;
                    let p = pos.as_mut_ptr();
                    assert_eq!(c!($acc(MU.as_ptr(), 3, p, 3, 0.0, p, 3)), 1537);
                    assert_eq!(pos, POS);
                    assert_eq!(c!($tocom(MU.as_ptr(), 3, p, 3, p.wrapping_add(1), 2)), 1281);
                }
            }
        };
    }

    tests_for!(
        f64_tests,
        f64,
        u64,
        rm_nbody_accelerations,
        rm_nbody_energy,
        rm_nbody_momentum,
        rm_nbody_angular_momentum,
        rm_nbody_center_of_mass,
        rm_nbody_to_center_of_mass_frame,
        rm_nbody_min_free_fall_time,
        rm_nbody_min_crossing_time,
        rm_nbody_hill_radius,
        rm_nbody_virial_ratio,
        rm_nbody_leapfrog_kdk,
        rm_nbody_leapfrog_dkd,
        rm_nbody_yoshida4,
        rm_nbody_triple_jump6,
        rm_nbody_triple_jump8,
        rm_nbody_to_jacobi,
        rm_nbody_from_jacobi,
        rm_nbody_closest_pair,
        rm_nbody_linear_closest_approach
    );
    tests_for!(
        f32_tests,
        f32,
        u32,
        rm_nbody_accelerations_f32,
        rm_nbody_energy_f32,
        rm_nbody_momentum_f32,
        rm_nbody_angular_momentum_f32,
        rm_nbody_center_of_mass_f32,
        rm_nbody_to_center_of_mass_frame_f32,
        rm_nbody_min_free_fall_time_f32,
        rm_nbody_min_crossing_time_f32,
        rm_nbody_hill_radius_f32,
        rm_nbody_virial_ratio_f32,
        rm_nbody_leapfrog_kdk_f32,
        rm_nbody_leapfrog_dkd_f32,
        rm_nbody_yoshida4_f32,
        rm_nbody_triple_jump6_f32,
        rm_nbody_triple_jump8_f32,
        rm_nbody_to_jacobi_f32,
        rm_nbody_from_jacobi_f32,
        rm_nbody_closest_pair_f32,
        rm_nbody_linear_closest_approach_f32
    );

    fn dirty_detail() -> RmNbodyErrorDetail {
        RmNbodyErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn check_text<const N: usize>(bytes: &[c_char; N], text: &str) {
        let bytes = bytes.map(|b| b.to_ne_bytes()[0]);
        let (value, tail) = bytes.split_at(text.len());
        assert_eq!(core::str::from_utf8(value), Ok(text));
        assert!(tail.iter().all(|b| *b == 0));
        assert_ne!(tail, []);
    }

    fn check_detail(d: &RmNbodyErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }

    #[test]
    fn detail_layout() {
        use core::mem::offset_of;
        assert_eq!(size_of::<RmNbodyErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmNbodyErrorDetail, code),
                offset_of!(RmNbodyErrorDetail, set),
                offset_of!(RmNbodyErrorDetail, expected),
                offset_of!(RmNbodyErrorDetail, found),
                offset_of!(RmNbodyErrorDetail, index),
                offset_of!(RmNbodyErrorDetail, expected_value),
                offset_of!(RmNbodyErrorDetail, found_value),
                offset_of!(RmNbodyErrorDetail, field),
                offset_of!(RmNbodyErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_NBODY_DETAIL_EXPECTED,
                RM_NBODY_DETAIL_FOUND,
                RM_NBODY_DETAIL_INDEX,
                RM_NBODY_DETAIL_EXPECTED_VALUE,
                RM_NBODY_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }

    #[test]
    fn core_faults_and_text_boundaries() {
        let inputs = [
            "mu",
            "mu_len",
            "pos",
            "pos_len",
            "vel",
            "vel_len",
            "softening",
            "out",
        ];
        check_detail(
            &fault_of(
                &Error::InvalidInput {
                    name: "vel",
                    reason: "each part must be finite",
                },
                &inputs,
            )
            .detail(),
            1281,
            "vel",
            "each part must be finite",
        );
        let no_value = Error::NoValue {
            reason: "the total mass is zero",
        };
        check_detail(
            &fault_of(&no_value, &inputs).detail(),
            2,
            "",
            "the total mass is zero",
        );
        for (text, want) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            check_text(&d.field, want);
            check_text(&d.reason, text);
        }
    }

    #[test]
    fn reason_text_boundary() {
        const LONG: &str = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";
        const MULTIBYTE: &str = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxé";
        for (text, len) in [(LONG, 127), (MULTIBYTE, 126)] {
            let mut reason = [0; 128];
            copy_text(text, &mut reason);
            check_text(&reason, text.get(..len).unwrap_or(""));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut d = dirty_detail();
        let result = run(
            || -> Result<(), Error> { std::panic::resume_unwind(Box::new(())) },
            &[],
        );
        assert_eq!(finish(result, &raw mut d), 4);
        check_detail(&d, 4, "", "the library had an internal error");
    }

    #[test]
    fn error_codes_and_names() {
        let inputs = ["mu", "mu_len", "pos", "pos_len", "vel"];
        let e = Error::InvalidInput {
            name: "vel",
            reason: "x",
        };
        assert_eq!(error_code(&e, &inputs), 1281);
        let e = Error::InvalidInput {
            name: "zz",
            reason: "x",
        };
        assert_eq!(error_code(&e, &inputs), 1);
        assert_eq!(rm_nbody_error_kind(1537), 1);
        for (k, n) in [
            "ok",
            "invalid_input",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
            "unknown",
        ]
        .iter()
        .enumerate()
        {
            let k = if k == 6 {
                99
            } else {
                i32::try_from(k).unwrap_or(0)
            };
            // SAFETY: the function returns a static C string.
            let s = unsafe { core::ffi::CStr::from_ptr(rm_nbody_error_kind_name(k)) };
            assert_eq!(s.to_str(), Ok(*n));
        }
        // SAFETY: the function returns a static C string.
        let v = unsafe { core::ffi::CStr::from_ptr(rm_nbody_version()) };
        assert_eq!(v.to_str(), Ok(ricemath_nbody::VERSION));
    }
}

unsafe fn moment_of_inertia_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    out: *mut T,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(out, 4, "out")?;
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let pos = unsafe { sl(pos, pos_len) };
    let value = run(
        || ricemath_nbody::invariants::moment_of_inertia(mu, pos),
        &["mu", "mu_len", "pos", "pos_len", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn moment_of_inertia_rate_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    vel: V<T>,
    vel_len: usize,
    out: *mut T,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(vel, 4, "vel")?;
    nn(out, 6, "out")?;
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let pos = unsafe { sl(pos, pos_len) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let vel = unsafe { sl(vel, vel_len) };
    let value = run(
        || ricemath_nbody::invariants::moment_of_inertia_rate(mu, pos, vel),
        &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn inertia_tensor_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    out: *mut T,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(out, 4, "out")?;
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let pos = unsafe { sl(pos, pos_len) };
    let value = run(
        || ricemath_nbody::invariants::inertia_tensor(mu, pos),
        &["mu", "mu_len", "pos", "pos_len", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out.cast::<[[T; 3]; 3]>(), value) };
    Ok(())
}

unsafe fn pair_semi_major_axis_impl<T: Float>(mu_pair: T, dr: V<T>, dv: V<T>, out: *mut T) -> R {
    nn(dr, 1, "dr")?;
    nn(dv, 2, "dv")?;
    nn(out, 3, "out")?;
    // SAFETY: the non-null caller pointer holds one aligned three-value vector.
    let dr = unsafe { dr.read() };
    // SAFETY: the non-null caller pointer holds one aligned three-value vector.
    let dv = unsafe { dv.read() };
    let value = run(
        || ricemath_nbody::timescales::pair_semi_major_axis(mu_pair, dr, dv),
        &["mu_pair", "dr", "dv", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn pair_eccentricity_impl<T: Float>(mu_pair: T, dr: V<T>, dv: V<T>, out: *mut T) -> R {
    nn(dr, 1, "dr")?;
    nn(dv, 2, "dv")?;
    nn(out, 3, "out")?;
    // SAFETY: the non-null caller pointer holds one aligned three-value vector.
    let dr = unsafe { dr.read() };
    // SAFETY: the non-null caller pointer holds one aligned three-value vector.
    let dv = unsafe { dv.read() };
    let value = run(
        || ricemath_nbody::timescales::pair_eccentricity(mu_pair, dr, dv),
        &["mu_pair", "dr", "dv", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn min_pair_period_impl<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    vel: V<T>,
    vel_len: usize,
    out: *mut T,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(vel, 4, "vel")?;
    nn(out, 6, "out")?;
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let mu = unsafe { sl(mu, mu_len) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let pos = unsafe { sl(pos, pos_len) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let vel = unsafe { sl(vel, vel_len) };
    let value = run(
        || ricemath_nbody::timescales::min_pair_period(mu, pos, vel),
        &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out, value) };
    Ok(())
}

unsafe fn kepler_drift_impl<T: Float>(gm: T, pos: V<T>, vel: V<T>, dt: T, out: *mut T) -> R {
    nn(pos, 1, "pos")?;
    nn(vel, 2, "vel")?;
    nn(out, 4, "out")?;
    // SAFETY: the non-null caller pointer holds one aligned three-value vector.
    let pos = unsafe { pos.read() };
    // SAFETY: the non-null caller pointer holds one aligned three-value vector.
    let vel = unsafe { vel.read() };
    let value = run(
        || ricemath_nbody::jacobi::kepler_drift(gm, pos, vel, dt),
        &["gm", "pos", "vel", "dt", "out"],
    )?;
    // SAFETY: non-null caller output holds the complete result, and input borrows have ended.
    unsafe { put(out.cast::<[[T; 3]; 2]>(), value) };
    Ok(())
}

/// Flat C boundary for caller-owned integration workspaces.
macro_rules! wisdom_holman_export {
    ($name:ident, $t:ty) => {
        /// Advances the system with separate work arrays; lengths count bodies.
        ///
        /// # Safety
        /// Arrays must be aligned and valid for their body counts; writable arrays
        /// must be separate. `detail` is null or a separate writable record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            mu: *const $t,
            mu_len: usize,
            pos: W<$t>,
            pos_len: usize,
            vel: W<$t>,
            vel_len: usize,
            acc: W<$t>,
            acc_len: usize,
            jpos: W<$t>,
            jpos_len: usize,
            jvel: W<$t>,
            jvel_len: usize,
            dt: $t,
            steps: u32,
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            let result = (|| {
                nn(mu, 0, "mu")?;
                nn(pos, 2, "pos")?;
                nn(vel, 4, "vel")?;
                nn(acc, 6, "acc")?;
                nn(jpos, 8, "jpos")?;
                nn(jvel, 10, "jvel")?;
                ov(mu, mu_len, pos, pos_len, 2, "pos")?;
                ov(mu, mu_len, vel, vel_len, 4, "vel")?;
                ov(pos, pos_len, vel, vel_len, 4, "vel")?;
                ov(mu, mu_len, acc, acc_len, 6, "acc")?;
                ov(pos, pos_len, acc, acc_len, 6, "acc")?;
                ov(vel, vel_len, acc, acc_len, 6, "acc")?;
                ov(mu, mu_len, jpos, jpos_len, 8, "jpos")?;
                ov(pos, pos_len, jpos, jpos_len, 8, "jpos")?;
                ov(vel, vel_len, jpos, jpos_len, 8, "jpos")?;
                ov(acc, acc_len, jpos, jpos_len, 8, "jpos")?;
                ov(mu, mu_len, jvel, jvel_len, 10, "jvel")?;
                ov(pos, pos_len, jvel, jvel_len, 10, "jvel")?;
                ov(vel, vel_len, jvel, jvel_len, 10, "jvel")?;
                ov(acc, acc_len, jvel, jvel_len, 10, "jvel")?;
                ov(jpos, jpos_len, jvel, jvel_len, 10, "jvel")?;
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let mu = unsafe { sl(mu, mu_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let pos = unsafe { slm(pos, pos_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let vel = unsafe { slm(vel, vel_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let acc = unsafe { slm(acc, acc_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let jpos = unsafe { slm(jpos, jpos_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let jvel = unsafe { slm(jvel, jvel_len) };
                run(
                    || {
                        ricemath_nbody::jacobi::wisdom_holman(
                            mu, pos, vel, acc, jpos, jvel, dt, steps,
                        )
                    },
                    &[
                        "mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "acc", "acc_len",
                        "jpos", "jpos_len", "jvel", "jvel_len", "dt", "steps",
                    ],
                )
            })();
            finish(result, detail)
        }
    };
}

/// Flat C boundary for caller-owned integration workspaces.
macro_rules! leapfrog_kdk_compensated_export {
    ($name:ident, $t:ty) => {
        /// Advances the system with separate work arrays; lengths count bodies.
        ///
        /// # Safety
        /// Arrays must be aligned and valid for their body counts; writable arrays
        /// must be separate. `detail` is null or a separate writable record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            mu: *const $t,
            mu_len: usize,
            pos: W<$t>,
            pos_len: usize,
            vel: W<$t>,
            vel_len: usize,
            acc: W<$t>,
            acc_len: usize,
            pos_c: W<$t>,
            pos_c_len: usize,
            vel_c: W<$t>,
            vel_c_len: usize,
            softening: $t,
            dt: $t,
            steps: u32,
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            let result = (|| {
                nn(mu, 0, "mu")?;
                nn(pos, 2, "pos")?;
                nn(vel, 4, "vel")?;
                nn(acc, 6, "acc")?;
                nn(pos_c, 8, "pos_c")?;
                nn(vel_c, 10, "vel_c")?;
                ov(mu, mu_len, pos, pos_len, 2, "pos")?;
                ov(mu, mu_len, vel, vel_len, 4, "vel")?;
                ov(pos, pos_len, vel, vel_len, 4, "vel")?;
                ov(mu, mu_len, acc, acc_len, 6, "acc")?;
                ov(pos, pos_len, acc, acc_len, 6, "acc")?;
                ov(vel, vel_len, acc, acc_len, 6, "acc")?;
                ov(mu, mu_len, pos_c, pos_c_len, 8, "pos_c")?;
                ov(pos, pos_len, pos_c, pos_c_len, 8, "pos_c")?;
                ov(vel, vel_len, pos_c, pos_c_len, 8, "pos_c")?;
                ov(acc, acc_len, pos_c, pos_c_len, 8, "pos_c")?;
                ov(mu, mu_len, vel_c, vel_c_len, 10, "vel_c")?;
                ov(pos, pos_len, vel_c, vel_c_len, 10, "vel_c")?;
                ov(vel, vel_len, vel_c, vel_c_len, 10, "vel_c")?;
                ov(acc, acc_len, vel_c, vel_c_len, 10, "vel_c")?;
                ov(pos_c, pos_c_len, vel_c, vel_c_len, 10, "vel_c")?;
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let mu = unsafe { sl(mu, mu_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let pos = unsafe { slm(pos, pos_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let vel = unsafe { slm(vel, vel_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let acc = unsafe { slm(acc, acc_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let pos_c = unsafe { slm(pos_c, pos_c_len) };
                // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
                let vel_c = unsafe { slm(vel_c, vel_c_len) };
                run(
                    || {
                        ricemath_nbody::leapfrog::leapfrog_kdk_compensated(
                            mu,
                            pos,
                            vel,
                            acc,
                            (pos_c, vel_c),
                            softening,
                            dt,
                            steps,
                        )
                    },
                    &[
                        "mu",
                        "mu_len",
                        "pos",
                        "pos_len",
                        "vel",
                        "vel_len",
                        "acc",
                        "acc_len",
                        "pos_c",
                        "pos_c_len",
                        "vel_c",
                        "vel_c_len",
                        "softening",
                        "dt",
                        "steps",
                    ],
                )
            })();
            finish(result, detail)
        }
    };
}

export!(rm_nbody_moment_of_inertia, f64, moment_of_inertia_impl, mu: p, mu_len: l, pos: v, pos_len: l, out: o);
export!(rm_nbody_moment_of_inertia_f32, f32, moment_of_inertia_impl, mu: p, mu_len: l, pos: v, pos_len: l, out: o);
export!(rm_nbody_moment_of_inertia_rate, f64, moment_of_inertia_rate_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out: o);
export!(rm_nbody_moment_of_inertia_rate_f32, f32, moment_of_inertia_rate_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out: o);
export!(rm_nbody_inertia_tensor, f64, inertia_tensor_impl, mu: p, mu_len: l, pos: v, pos_len: l, out: o; "`inertia_tensor`: out holds 9 contiguous values.");
export!(rm_nbody_inertia_tensor_f32, f32, inertia_tensor_impl, mu: p, mu_len: l, pos: v, pos_len: l, out: o; "`inertia_tensor`: out holds 9 contiguous values.");
export!(rm_nbody_pair_semi_major_axis, f64, pair_semi_major_axis_impl, mu_pair: s, dr: v, dv: v, out: o);
export!(rm_nbody_pair_semi_major_axis_f32, f32, pair_semi_major_axis_impl, mu_pair: s, dr: v, dv: v, out: o);
export!(rm_nbody_pair_eccentricity, f64, pair_eccentricity_impl, mu_pair: s, dr: v, dv: v, out: o);
export!(rm_nbody_pair_eccentricity_f32, f32, pair_eccentricity_impl, mu_pair: s, dr: v, dv: v, out: o);
export!(rm_nbody_min_pair_period, f64, min_pair_period_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out: o);
export!(rm_nbody_min_pair_period_f32, f32, min_pair_period_impl, mu: p, mu_len: l, pos: v, pos_len: l, vel: v, vel_len: l, out: o);
export!(rm_nbody_kepler_drift, f64, kepler_drift_impl, gm: s, pos: v, vel: v, dt: s, out: o; "`kepler_drift`: out holds 6 contiguous values.");
export!(rm_nbody_kepler_drift_f32, f32, kepler_drift_impl, gm: s, pos: v, vel: v, dt: s, out: o; "`kepler_drift`: out holds 6 contiguous values.");
export!(rm_nbody_wisdom_holman, f64, wisdom_holman_impl, mu: p, mu_len: l, pos: w, pos_len: l, vel: w, vel_len: l, acc: w, acc_len: l, jpos: w, jpos_len: l, jvel: w, jvel_len: l, dt: s, steps: c);
export!(rm_nbody_wisdom_holman_f32, f32, wisdom_holman_impl, mu: p, mu_len: l, pos: w, pos_len: l, vel: w, vel_len: l, acc: w, acc_len: l, jpos: w, jpos_len: l, jvel: w, jvel_len: l, dt: s, steps: c);
export!(rm_nbody_leapfrog_kdk_compensated, f64, leapfrog_kdk_compensated_impl, mu: p, mu_len: l, pos: w, pos_len: l, vel: w, vel_len: l, acc: w, acc_len: l, pos_c: w, pos_c_len: l, vel_c: w, vel_c_len: l, softening: s, dt: s, steps: c);
export!(rm_nbody_leapfrog_kdk_compensated_f32, f32, leapfrog_kdk_compensated_impl, mu: p, mu_len: l, pos: w, pos_len: l, vel: w, vel_len: l, acc: w, acc_len: l, pos_c: w, pos_c_len: l, vel_c: w, vel_c_len: l, softening: s, dt: s, steps: c);

#[cfg(test)]
mod copy_text_tests {
    use super::copy_text;
    use core::ffi::c_char;

    #[test]
    fn version_storage_includes_its_terminator() {
        // Given the core version, when the C version is exported, then its
        // backing array contains exactly those bytes followed by one nul.
        // Check storage before reading: a missing terminator must fail without
        // a CStr scan beyond the mutated allocation.
        assert_eq!(super::VERSION_Z.len(), ricemath_nbody::VERSION.len() + 1);
        assert_eq!(
            super::VERSION_Z.split_last(),
            Some((&0, ricemath_nbody::VERSION.as_bytes()))
        );
        // SAFETY: the exported version points to static nul-terminated storage.
        let version = unsafe { core::ffi::CStr::from_ptr(super::rm_nbody_version()) };
        assert_eq!(version.to_bytes(), ricemath_nbody::VERSION.as_bytes());
    }

    fn bytes(dst: &[c_char]) -> Vec<u8> {
        dst.iter().map(|c| c.to_ne_bytes()[0]).collect()
    }

    #[test]
    fn cut_inside_a_multibyte_char_backs_up_to_a_boundary() {
        // "aé" is 3 bytes; a 3-byte buffer keeps 2 bytes, which cuts "é": only "a" stays.
        let mut dst: [c_char; 3] = [1; 3];
        copy_text("a\u{e9}", &mut dst);
        assert_eq!(bytes(&dst), [b'a', 1, 1]);
        // Two 2-byte chars in a 4-byte buffer: 3 bytes would cut, so 2 stay.
        let mut dst: [c_char; 4] = [0; 4];
        copy_text("\u{e9}\u{e9}", &mut dst);
        assert_eq!(bytes(&dst), [0xc3, 0xa9, 0, 0]);
        // A first char wider than the room gives an empty text.
        let mut dst: [c_char; 2] = [0; 2];
        copy_text("\u{e9}", &mut dst);
        assert_eq!(bytes(&dst), [0, 0]);
    }

    #[test]
    fn exact_length_keeps_the_final_nul_slot() {
        let mut dst: [c_char; 4] = [0; 4];
        copy_text("abcd", &mut dst);
        assert_eq!(bytes(&dst), [b'a', b'b', b'c', 0]);
        let mut dst: [c_char; 5] = [0; 5];
        copy_text("abcd", &mut dst);
        assert_eq!(bytes(&dst), [b'a', b'b', b'c', b'd', 0]);
        let mut dst: [c_char; 0] = [];
        copy_text("abcd", &mut dst);
    }
}
