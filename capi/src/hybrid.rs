//! C exports of the hybrid encounter-switching integrators; the declarations are in
//! `capi/include/ricemath_nbody_hybrid.h`.

use super::{Fault, R, RmNbodyErrorDetail, W, finish, nn, ov, run, sl, slm};
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};

/// Byte range of an array, for the pairwise overlap check.
fn bytes<X>(p: *const X, n: usize) -> (*const u8, usize) {
    (p.cast(), n.saturating_mul(size_of::<X>()))
}

/// Null and overlap checks of `mu pos vel r_crit q v close`, in argument order.
fn check(list: [(*const u8, usize); 7]) -> R {
    const NAMES: [&str; 7] = ["mu", "pos", "vel", "r_crit", "q", "v", "close"];
    // `mu` and `r_crit` are inputs; the call changes the other arrays.
    let changed = |i: usize| i != 0 && i != 3;
    for ((k, &(p, _)), name) in (0..).step_by(2).zip(&list).zip(NAMES) {
        nn(p, k, name)?;
    }
    for (i, (&(p, n), name)) in list.iter().zip(NAMES).enumerate() {
        let k = [0, 2, 4, 6, 8, 10, 12].into_iter().nth(i).unwrap_or(0);
        for (j, &(other, m)) in list.iter().take(i).enumerate() {
            if changed(i) || changed(j) {
                ov(other, m, p, n, k, name)?;
            }
        }
    }
    Ok(())
}

/// Flat C boundary of one integrator; `$x` are the arguments of its method.
macro_rules! export {
    ($name:ident, $t:ty, $core:expr, $($x:ident: $xt:ty),+) => {
        /// Advances the system; lengths count bodies.
        ///
        /// # Safety
        /// Arrays must be aligned and valid for their body counts; writable arrays
        /// must be separate. `detail` is null or a separate writable record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            mu: *const $t, mu_len: usize,
            pos: W<$t>, pos_len: usize,
            vel: W<$t>, vel_len: usize,
            r_crit: *const $t, r_crit_len: usize,
            q: W<$t>, q_len: usize,
            v: W<$t>, v_len: usize,
            close: *mut u8, close_len: usize,
            dt: $t, steps: u32, $($x: $xt,)+
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            const ARGS: &[&str] = &[
                "mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "r_crit", "r_crit_len",
                "q", "q_len", "v", "v_len", "close", "close_len", "dt", "steps",
                $(stringify!($x)),+
            ];
            let checked: Result<(), Fault> = check([
                bytes(mu, mu_len), bytes(pos, pos_len), bytes(vel, vel_len),
                bytes(r_crit, r_crit_len), bytes(q, q_len), bytes(v, v_len),
                bytes(close, close_len),
            ]);
            let result = checked.and_then(|()| {
                // SAFETY: non-null and valid for its count; this makes each byte a valid `bool`.
                unsafe { close.write_bytes(0, close_len) };
                // SAFETY: non-null caller arrays, valid for their counts.
                let (mu, r_crit) = unsafe { (sl(mu, mu_len), sl(r_crit, r_crit_len)) };
                // SAFETY: as above; no changed array overlaps another array.
                let (pos, vel) = unsafe { (slm(pos, pos_len), slm(vel, vel_len)) };
                // SAFETY: as above; every byte of `close` is zero, which is `false`.
                let work = unsafe {
                    HybridWork {
                        q: slm(q, q_len),
                        v: slm(v, v_len),
                        close: slm(close.cast::<bool>(), close_len),
                    }
                };
                run(|| $core(mu, pos, vel, r_crit, work, dt, steps), ARGS)
            });
            finish(result, detail)
        }
    };
}

/// The changeover method, [`hybrid_c99`].
macro_rules! c99_export {
    ($name:ident, $t:ty) => {
        export!($name, $t, |mu, pos, vel, rc, work, dt, steps| {
            hybrid_c99(mu, pos, vel, rc, work, dt, steps, substeps)
        }, substeps: u32);
    };
}

/// The nested time-step method, [`hybrid_dll98`].
macro_rules! dll98_export {
    ($name:ident, $t:ty) => {
        export!($name, $t, |mu, pos, vel, rc, work, dt, steps| {
            let shells = Shells { levels, substeps, ratio };
            hybrid_dll98(mu, pos, vel, rc, work, dt, steps, shells)
        }, levels: u8, substeps: u8, ratio: $t);
    };
}

c99_export!(rm_nbody_hybrid_c99, f64);
c99_export!(rm_nbody_hybrid_c99_f32, f32);
dll98_export!(rm_nbody_hybrid_dll98, f64);
dll98_export!(rm_nbody_hybrid_dll98_f32, f32);
