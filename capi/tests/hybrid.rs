//! The C exports of the hybrid integrators give the bits and the errors of the Rust functions.

use core::ptr::null_mut;
use ricemath_nbody::Float;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody_capi as c;

/// One C call on `n` bodies; the arguments of the method follow the arrays.
macro_rules! call {
    ($f:expr, $n:expr; $mu:expr, $p:expr, $u:expr, $rc:expr, $q:expr, $w:expr, $cl:expr; $($x:expr),+) => {
        $f($mu, $n, $p, $n, $u, $n, $rc, $n, $q, $n, $w, $n, $cl, $n, $($x,)+ null_mut())
    };
}

macro_rules! agrees {
    ($test:ident, $t:ty, $c99:ident, $dll:ident) => {
        #[test]
        fn $test() {
            // Given an encounter, when C and Rust integrate it, then the bits are equal.
            let mu: [$t; 3] = [1.0, 1e-5, 1e-5];
            let rc: [$t; 3] = [0.08; 3];
            let pos: [[$t; 3]; 3] = [[0.0; 3], [1.0, 0.0, 0.0], [1.02, 0.03, 0.0]];
            let vel: [[$t; 3]; 3] = [[0.0; 3], [0.0, 1.0, 0.0], [-0.03, 0.99, 0.0]];
            for nested in [false, true] {
                let (mut p, mut u, mut q, mut w) = (pos, vel, pos, vel);
                let mut close = [false; 3];
                let work = HybridWork { q: &mut q, v: &mut w, close: &mut close };
                let (mut cp, mut cu, mut cq, mut cw) = (pos, vel, pos, vel);
                // Bytes that are not a `bool`: the work array may hold any value.
                let mut flags = [7_u8; 3];
                let code = if nested {
                    let shells = Shells { levels: 3, substeps: 3, ratio: <$t>::HALF };
                    hybrid_dll98(&mu, &mut p, &mut u, &rc, work, 0.1, 20, shells).unwrap();
                    // SAFETY: separate arrays of three bodies.
                    unsafe {
                        call!(c::$dll, 3; mu.as_ptr(), cp.as_mut_ptr(), cu.as_mut_ptr(), rc.as_ptr(),
                            cq.as_mut_ptr(), cw.as_mut_ptr(), flags.as_mut_ptr(); 0.1, 20, 3, 3, 0.5)
                    }
                } else {
                    hybrid_c99(&mu, &mut p, &mut u, &rc, work, 0.1, 20, 8).unwrap();
                    // SAFETY: separate arrays of three bodies.
                    unsafe {
                        call!(c::$c99, 3; mu.as_ptr(), cp.as_mut_ptr(), cu.as_mut_ptr(), rc.as_ptr(),
                            cq.as_mut_ptr(), cw.as_mut_ptr(), flags.as_mut_ptr(); 0.1, 20, 8)
                    }
                };
                assert_eq!(code, c::RM_NBODY_OK);
                let rust = p.iter().chain(&u).flatten();
                for (a, b) in rust.zip(cp.iter().chain(&cu).flatten()) {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
            }
        }
    };
}

agrees!(f64_bits, f64, rm_nbody_hybrid_c99, rm_nbody_hybrid_dll98);
agrees!(
    f32_bits,
    f32,
    rm_nbody_hybrid_c99_f32,
    rm_nbody_hybrid_dll98_f32
);

#[test]
fn errors_name_the_argument() {
    // Given a bad argument, when called, then the code has its position.
    let at = |kind: i32, k: i32| kind + 256 * (k + 1);
    let mu = [1.0, 1e-5];
    let rc = [0.1; 2];
    let mut p = [[0.0; 3], [1.0, 0.0, 0.0]];
    let (mut u, mut q, mut w) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
    let mut close = [0_u8; 2];
    let mut run = |rc_ptr: *const f64, q_ptr: *mut [f64; 3], substeps: u32| {
        // SAFETY: each pointer is null or an array of two bodies.
        unsafe {
            call!(c::rm_nbody_hybrid_c99, 2; mu.as_ptr(), p.as_mut_ptr(), u.as_mut_ptr(), rc_ptr,
                q_ptr, w.as_mut_ptr(), close.as_mut_ptr(); 0.1, 1, substeps)
        }
    };
    let null = c::RM_NBODY_NULL_POINTER;
    let invalid = c::RM_NBODY_INVALID_INPUT;
    assert_eq!(run(core::ptr::null(), q.as_mut_ptr(), 8), at(null, 6));
    let overlap = q.as_mut_ptr();
    assert_eq!(run(overlap.cast(), overlap, 8), at(invalid, 8));
    assert_eq!(run(rc.as_ptr(), q.as_mut_ptr(), 0), at(invalid, 16));
}
