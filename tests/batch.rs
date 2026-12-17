//! Batch functions: each lane has the bits or the error of the scalar function.

use ricemath_nbody::batch::{
    BatchError, batch_kernel, changeover_weight_batch, changeover_weight_derivative_batch,
    pair_semi_major_axis_batch,
};
use ricemath_nbody::encounter::{changeover_weight, changeover_weight_derivative};
use ricemath_nbody::timescales::pair_semi_major_axis;
use ricemath_nbody::{Error, Float};

fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

const COUNTS: [usize; 12] = [0, 1, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200];

fn same64(a: Result<f64, Error>, b: Result<f64, Error>) {
    match (a, b) {
        (Ok(x), Ok(y)) => assert_eq!(x.to_bits(), y.to_bits()),
        (x, y) => assert_eq!(x, y),
    }
}

fn same32(a: Result<f32, Error>, b: Result<f32, Error>) {
    match (a, b) {
        (Ok(x), Ok(y)) => assert_eq!(x.to_bits(), y.to_bits()),
        (x, y) => assert_eq!(x, y),
    }
}

fn inputs(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut r: Vec<f64> = (0..n).map(|i| 0.01 * idx(i) + 0.03).collect();
    let mut c: Vec<f64> = (0..n).map(|i| 1.0 + 0.125 * idx(i % 7)).collect();
    if n > 3 {
        r[1] = f64::NAN;
        r[2] = f64::INFINITY;
        c[3] = -1.0;
    }
    (r, c)
}

#[test]
#[cfg(target_arch = "x86_64")]
fn kernel_matches_runtime_detection() {
    let mut expected = "scalar";
    if cfg!(all(feature = "simd", feature = "std"))
        && option_env!("RICEMATH_NBODY_FORCE_SCALAR").is_none()
        && std::is_x86_feature_detected!("avx2")
    {
        expected = "avx2";
    }
    assert_eq!(batch_kernel(), expected);
}

#[test]
#[cfg(target_arch = "aarch64")]
fn kernel_is_neon_with_feature() {
    let simd = cfg!(feature = "simd") && option_env!("RICEMATH_NBODY_FORCE_SCALAR").is_none();
    assert_eq!(batch_kernel(), if simd { "neon" } else { "scalar" });
}

#[test]
fn changeover_lanes_match_scalar() {
    for n in COUNTS {
        let (r, c) = inputs(n);
        let mut out = vec![Ok(0.0); n];
        let mut outd = vec![Ok(0.0); n];
        changeover_weight_batch(&r, &c, &mut out).unwrap();
        changeover_weight_derivative_batch(&r, &c, &mut outd).unwrap();
        for i in 0..n {
            same64(out[i], changeover_weight(r[i], c[i]));
            same64(outd[i], changeover_weight_derivative(r[i], c[i]));
        }
        let r32: Vec<f32> = r.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
        let c32: Vec<f32> = c.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
        let mut o32 = vec![Ok(0.0_f32); n];
        changeover_weight_batch(&r32, &c32, &mut o32).unwrap();
        for i in 0..n {
            same32(o32[i], changeover_weight(r32[i], c32[i]));
        }
        changeover_weight_derivative_batch(&r32, &c32, &mut o32).unwrap();
        for i in 0..n {
            same32(o32[i], changeover_weight_derivative(r32[i], c32[i]));
        }
    }
}

#[test]
fn semi_major_axis_lanes_match_scalar() {
    for n in COUNTS {
        let mu: Vec<f64> = (0..n).map(|i| 1.0 + idx(i % 5)).collect();
        let mut dr: Vec<[f64; 3]> = (0..n).map(|i| [1.0 + idx(i) * 0.01, 0.5, 0.0]).collect();
        let mut dv: Vec<[f64; 3]> = (0..n).map(|i| [0.0, 0.3 + idx(i) * 0.001, 0.1]).collect();
        if n > 3 {
            dr[1][0] = f64::NAN;
            dv[2][1] = f64::INFINITY;
            dr[3] = [0.0; 3];
        }
        let mut out = vec![Ok(0.0); n];
        pair_semi_major_axis_batch(&mu, &dr, &dv, &mut out).unwrap();
        for i in 0..n {
            same64(out[i], pair_semi_major_axis(mu[i], dr[i], dv[i]));
        }
        let mus32: Vec<f32> = mu.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
        let dra: Vec<[f32; 3]> = dr.iter().map(|v| v.map(<f32 as Float>::from_f64)).collect();
        let dvb: Vec<[f32; 3]> = dv.iter().map(|v| v.map(<f32 as Float>::from_f64)).collect();
        let mut o32 = vec![Ok(0.0_f32); n];
        pair_semi_major_axis_batch(&mus32, &dra, &dvb, &mut o32).unwrap();
        for i in 0..n {
            same32(o32[i], pair_semi_major_axis(mus32[i], dra[i], dvb[i]));
        }
    }
}

#[test]
fn wrong_length_errors_and_writes_nothing() {
    let sentinel = Ok(7.0_f64);
    let mut out = [sentinel; 3];
    let e = changeover_weight_batch(&[1.0; 2], &[1.0; 3], &mut out);
    assert_eq!(
        e,
        Err(BatchError {
            name: "r",
            expected: 3,
            actual: 2
        })
    );
    let e = changeover_weight_derivative_batch(&[1.0; 3], &[1.0; 4], &mut out);
    assert_eq!(
        e,
        Err(BatchError {
            name: "r_crit",
            expected: 3,
            actual: 4
        })
    );
    let e = pair_semi_major_axis_batch(&[1.0; 3], &[[1.0; 3]; 3], &[[1.0; 3]; 1], &mut out);
    assert_eq!(
        e,
        Err(BatchError {
            name: "dv",
            expected: 3,
            actual: 1
        })
    );
    let e = pair_semi_major_axis_batch(&[1.0; 2], &[[1.0; 3]; 3], &[[1.0; 3]; 3], &mut out);
    assert_eq!(
        e,
        Err(BatchError {
            name: "mu_pair",
            expected: 3,
            actual: 2
        })
    );
    assert!(out.iter().all(|v| *v == sentinel));
}

#[test]
fn extreme_lanes_match_scalar() {
    // Given extreme inputs in mixed lanes, when batched, then values and errors match scalar bits.
    fn check<T: Float>() {
        let mut state = 7_u64;
        let values: Vec<T> = (0..4096)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                T::from_f64(f64::from_bits(state))
            })
            .chain([T::ZERO, -T::ZERO, T::MIN_POSITIVE, T::MAX, T::NAN])
            .collect();
        let radii: Vec<T> = values.iter().copied().rev().collect();
        let dr: Vec<_> = values.iter().map(|&v| [v, T::ZERO, T::ONE]).collect();
        let dv: Vec<_> = radii.iter().map(|&v| [v, T::ONE, -T::ONE]).collect();
        let mut out = vec![Ok(T::ZERO); values.len()];
        for derivative in [false, true] {
            let scalar = if derivative {
                changeover_weight_derivative
            } else {
                changeover_weight
            };
            let batch = if derivative {
                changeover_weight_derivative_batch
            } else {
                changeover_weight_batch
            };
            batch(&values, &radii, &mut out).unwrap();
            for ((&a, &b), &result) in values.iter().zip(&radii).zip(&out) {
                same64(result.map(Float::to_f64), scalar(a, b).map(Float::to_f64));
            }
        }
        pair_semi_major_axis_batch(&values, &dr, &dv, &mut out).unwrap();
        for (((&m, &r), &v), &result) in values.iter().zip(&dr).zip(&dv).zip(&out) {
            same64(
                result.map(Float::to_f64),
                pair_semi_major_axis(m, r, v).map(Float::to_f64),
            );
        }
    }
    check::<f32>();
    check::<f64>();
}
