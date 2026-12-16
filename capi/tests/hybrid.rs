//! The C exports of the hybrid integrators give the bits and the errors of the Rust functions.

use core::ptr::null_mut;
use ricemath_nbody::Float;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody_capi as c;

macro_rules! agrees {
    ($test:ident, $rust:ident, $t:ty, $c99:ident, $dll:ident) => {
        /// The result of the core function.
        fn $rust(
            nested: bool,
            mu: &[$t],
            rc: &[$t],
            mut p: [[$t; 3]; 3],
            mut u: [[$t; 3]; 3],
        ) -> [[[$t; 3]; 3]; 2] {
            let (mut q, mut w, mut close) = (p, u, [false; 3]);
            let work = HybridWork {
                q: &mut q,
                v: &mut w,
                close: &mut close,
            };
            if nested {
                let shells = Shells {
                    levels: 3,
                    substeps: 3,
                    ratio: <$t>::HALF,
                };
                hybrid_dll98(mu, &mut p, &mut u, rc, work, 0.1, 20, shells).unwrap();
            } else {
                hybrid_c99(mu, &mut p, &mut u, rc, work, 0.1, 20, 8).unwrap();
            }
            [p, u]
        }

        #[test]
        fn $test() {
            // Given an encounter, when C and Rust integrate it, then the bits are equal.
            let mu: [$t; 3] = [1.0, 1e-5, 1e-5];
            let rc: [$t; 3] = [0.08; 3];
            let pos: [[$t; 3]; 3] = [[0.0; 3], [1.0, 0.0, 0.0], [1.02, 0.03, 0.0]];
            let vel: [[$t; 3]; 3] = [[0.0; 3], [0.0, 1.0, 0.0], [-0.03, 0.99, 0.0]];
            for nested in [false, true] {
                let [p, u] = $rust(nested, &mu, &rc, pos, vel);
                let (mut cp, mut cu, mut cq, mut cw) = (pos, vel, pos, vel);
                // Bytes that are not a `bool`: the work array may hold any value.
                let mut flags = [7_u8; 3];
                let code = if nested {
                    // SAFETY: separate arrays of three bodies.
                    unsafe {
                        c::$dll(
                            mu.as_ptr(),
                            3,
                            cp.as_mut_ptr(),
                            3,
                            cu.as_mut_ptr(),
                            3,
                            rc.as_ptr(),
                            3,
                            cq.as_mut_ptr(),
                            3,
                            cw.as_mut_ptr(),
                            3,
                            flags.as_mut_ptr(),
                            3,
                            0.1,
                            20,
                            3,
                            3,
                            0.5,
                            null_mut(),
                        )
                    }
                } else {
                    // SAFETY: separate arrays of three bodies.
                    unsafe {
                        c::$c99(
                            mu.as_ptr(),
                            3,
                            cp.as_mut_ptr(),
                            3,
                            cu.as_mut_ptr(),
                            3,
                            rc.as_ptr(),
                            3,
                            cq.as_mut_ptr(),
                            3,
                            cw.as_mut_ptr(),
                            3,
                            flags.as_mut_ptr(),
                            3,
                            0.1,
                            20,
                            8,
                            null_mut(),
                        )
                    }
                };
                assert_eq!(code, c::RM_NBODY_OK);
                for (a, b) in p
                    .iter()
                    .chain(&u)
                    .flatten()
                    .zip(cp.iter().chain(&cu).flatten())
                {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
            }
        }
    };
}

agrees!(
    f64_bits,
    rust_f64,
    f64,
    rm_nbody_hybrid_c99,
    rm_nbody_hybrid_dll98
);
agrees!(
    f32_bits,
    rust_f32,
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
    let mut call = |rc_ptr: *const f64, q_ptr: *mut [f64; 3], substeps: u32| {
        // SAFETY: each pointer is null or an array of two bodies.
        unsafe {
            c::rm_nbody_hybrid_c99(
                mu.as_ptr(),
                2,
                p.as_mut_ptr(),
                2,
                u.as_mut_ptr(),
                2,
                rc_ptr,
                2,
                q_ptr,
                2,
                w.as_mut_ptr(),
                2,
                close.as_mut_ptr(),
                2,
                0.1,
                1,
                substeps,
                null_mut(),
            )
        }
    };
    let null = c::RM_NBODY_NULL_POINTER;
    let invalid = c::RM_NBODY_INVALID_INPUT;
    assert_eq!(call(core::ptr::null(), q.as_mut_ptr(), 8), at(null, 6));
    let overlap = q.as_mut_ptr();
    assert_eq!(call(overlap.cast(), overlap, 8), at(invalid, 8));
    assert_eq!(call(rc.as_ptr(), q.as_mut_ptr(), 0), at(invalid, 16));
}
