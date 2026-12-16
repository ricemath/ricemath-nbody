//! C exports of the hybrid encounter-switching integrators; the declarations are in
//! `capi/include/ricemath_nbody_hybrid.h`.

use super::{Fault, R, RmNbodyErrorDetail, W, finish, nn, ov, run, sl, slm};
use ricemath_nbody::Float;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};

/// The caller arrays of one call; lengths count bodies.
struct Arrays<T> {
    mu: (*const T, usize),
    pos: (W<T>, usize),
    vel: (W<T>, usize),
    r_crit: (*const T, usize),
    q: (W<T>, usize),
    v: (W<T>, usize),
    close: (*mut u8, usize),
}

/// Byte range of an array, for the pairwise overlap check.
fn bytes<X>(p: *const X, n: usize) -> (*const u8, usize) {
    (p.cast(), n.saturating_mul(size_of::<X>()))
}

/// Checks the arrays, then calls `core` with slices of them.
///
/// # Safety
/// Each non-null array is aligned and valid for its count.
unsafe fn with_arrays<T: Float>(
    a: &Arrays<T>,
    names: &[&str],
    core: impl FnOnce(
        &[T],
        &mut [[T; 3]],
        &mut [[T; 3]],
        &[T],
        HybridWork<'_, T>,
    ) -> Result<(), ricemath_nbody::Error>,
) -> R {
    nn(a.mu.0, 0, "mu")?;
    nn(a.pos.0, 2, "pos")?;
    nn(a.vel.0, 4, "vel")?;
    nn(a.r_crit.0, 6, "r_crit")?;
    nn(a.q.0, 8, "q")?;
    nn(a.v.0, 10, "v")?;
    nn(a.close.0, 12, "close")?;
    // In argument order; the flag marks the arrays that the call changes.
    let list: [((*const u8, usize), bool, i32, &'static str); 7] = [
        (bytes(a.mu.0, a.mu.1), false, 0, "mu"),
        (bytes(a.pos.0, a.pos.1), true, 2, "pos"),
        (bytes(a.vel.0, a.vel.1), true, 4, "vel"),
        (bytes(a.r_crit.0, a.r_crit.1), false, 6, "r_crit"),
        (bytes(a.q.0, a.q.1), true, 8, "q"),
        (bytes(a.v.0, a.v.1), true, 10, "v"),
        (bytes(a.close.0, a.close.1), true, 12, "close"),
    ];
    for (i, &((p, n), changed, k, field)) in list.iter().enumerate() {
        for &((other, m), other_changed, ..) in list.iter().take(i) {
            if changed || other_changed {
                ov(other, m, p, n, k, field)?;
            }
        }
    }
    // SAFETY: non-null and valid for its count; the bytes are made valid `bool` values here.
    unsafe { a.close.0.write_bytes(0, a.close.1) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let mu = unsafe { sl(a.mu.0, a.mu.1) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let r_crit = unsafe { sl(a.r_crit.0, a.r_crit.1) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let pos = unsafe { slm(a.pos.0, a.pos.1) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let vel = unsafe { slm(a.vel.0, a.vel.1) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let q = unsafe { slm(a.q.0, a.q.1) };
    // SAFETY: non-null caller array is valid for its count; mutable overlaps were checked.
    let v = unsafe { slm(a.v.0, a.v.1) };
    // SAFETY: as above; every byte is zero, which is `false`.
    let close = unsafe { slm(a.close.0.cast::<bool>(), a.close.1) };
    let work = HybridWork { q, v, close };
    run(|| core(mu, pos, vel, r_crit, work), names)
}

/// The argument names of one C function, in order, for the error code.
macro_rules! names {
    ($($last:literal),*) => {
        &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "r_crit", "r_crit_len", "q", "q_len",
            "v", "v_len", "close", "close_len", "dt", "steps", $($last),*]
    };
}

/// Flat C boundary of [`hybrid_c99`].
macro_rules! c99_export {
    ($name:ident, $t:ty) => {
        /// Advances the system with the changeover method; lengths count bodies.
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
            r_crit: *const $t,
            r_crit_len: usize,
            q: W<$t>,
            q_len: usize,
            v: W<$t>,
            v_len: usize,
            close: *mut u8,
            close_len: usize,
            dt: $t,
            steps: u32,
            substeps: u32,
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            let arrays = Arrays {
                mu: (mu, mu_len),
                pos: (pos, pos_len),
                vel: (vel, vel_len),
                r_crit: (r_crit, r_crit_len),
                q: (q, q_len),
                v: (v, v_len),
                close: (close, close_len),
            };
            // SAFETY: the C caller keeps the array rule of this function.
            let result: Result<(), Fault> = unsafe {
                with_arrays(&arrays, names!("substeps"), |mu, pos, vel, rc, work| {
                    hybrid_c99(mu, pos, vel, rc, work, dt, steps, substeps)
                })
            };
            finish(result, detail)
        }
    };
}

/// Flat C boundary of [`hybrid_dll98`].
macro_rules! dll98_export {
    ($name:ident, $t:ty) => {
        /// Advances the system with nested time steps; lengths count bodies.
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
            r_crit: *const $t,
            r_crit_len: usize,
            q: W<$t>,
            q_len: usize,
            v: W<$t>,
            v_len: usize,
            close: *mut u8,
            close_len: usize,
            dt: $t,
            steps: u32,
            levels: u8,
            substeps: u8,
            ratio: $t,
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            let arrays = Arrays {
                mu: (mu, mu_len),
                pos: (pos, pos_len),
                vel: (vel, vel_len),
                r_crit: (r_crit, r_crit_len),
                q: (q, q_len),
                v: (v, v_len),
                close: (close, close_len),
            };
            let shells = Shells {
                levels,
                substeps,
                ratio,
            };
            // SAFETY: the C caller keeps the array rule of this function.
            let result: Result<(), Fault> = unsafe {
                with_arrays(
                    &arrays,
                    names!("levels", "substeps", "ratio"),
                    |mu, pos, vel, rc, work| {
                        hybrid_dll98(mu, pos, vel, rc, work, dt, steps, shells)
                    },
                )
            };
            finish(result, detail)
        }
    };
}

c99_export!(rm_nbody_hybrid_c99, f64);
c99_export!(rm_nbody_hybrid_c99_f32, f32);
dll98_export!(rm_nbody_hybrid_dll98, f64);
dll98_export!(rm_nbody_hybrid_dll98_f32, f32);
