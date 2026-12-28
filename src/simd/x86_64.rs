//! Four f64 lanes or eight f32 lanes. No fused operations or horizontal sums.
//!
//! Each kernel is one `#[target_feature(enable = "avx2")]` function with the whole loop inside it,
//! so no intrinsic is called through memory. The kernels read the input slices directly and check
//! a whole group with vector compares. A group with an invalid or unusual lane uses the scalar
//! function for that lane, so every result has the bits of the scalar function.
use crate::encounter::{changeover_weight, changeover_weight_derivative};
use crate::timescales::pair_semi_major_axis;
use crate::{Error, Float};
use core::arch::x86_64::{
    _CMP_EQ_OQ, _CMP_GE_OQ, _CMP_GT_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_and_pd, _mm256_and_ps,
    _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd,
    _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_pd, _mm256_sub_ps,
};

macro_rules! kernels {
    ($weights:ident, $pair:ident, $t:ty, $lanes:expr, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $sqrt:ident, $cmp:ident, $and:ident,
     $mask:ident) => {
        /// Weight or derivative of the changeover; all slices have the length of `out`.
        #[target_feature(enable = "avx2")]
        unsafe fn $weights(r: &[$t], c: &[$t], out: &mut [Result<$t, Error>], derivative: bool) {
            let scalar = if derivative {
                changeover_weight_derivative::<$t>
            } else {
                changeover_weight::<$t>
            };
            let zero = $set(0.0);
            let groups = r
                .chunks_exact($lanes)
                .zip(c.chunks_exact($lanes))
                .zip(out.chunks_exact_mut($lanes));
            for ((r, c), out) in groups {
                // SAFETY: the chunk r holds exactly one vector; the load is unaligned.
                let a = unsafe { $load(r.as_ptr()) };
                // SAFETY: the chunk c holds exactly one vector; the load is unaligned.
                let b = unsafe { $load(c.as_ptr()) };
                let ok_r = $and(
                    $cmp::<{ _CMP_GE_OQ }>(a, zero),
                    $cmp::<{ _CMP_EQ_OQ }>($sub(a, a), zero),
                );
                let ok_c = $and(
                    $cmp::<{ _CMP_GT_OQ }>(b, zero),
                    $cmp::<{ _CMP_EQ_OQ }>($sub(b, b), zero),
                );
                let valid = u32::from_ne_bytes($mask($and(ok_r, ok_c)).to_ne_bytes());
                let width = $div($mul(b, $set(9.0)), $set(10.0));
                let y = $div($sub(a, $div(b, $set(10.0))), width);
                let value = if derivative {
                    let first = $mul($mul($set(30.0), y), y);
                    let second = $mul($mul($mul($set(60.0), y), y), y);
                    let third = $mul($mul($mul($mul($set(30.0), y), y), y), y);
                    $div($add($sub(first, second), third), width)
                } else {
                    $mul(
                        $mul($mul(y, y), y),
                        $add($set(10.0), $mul(y, $sub($mul($set(6.0), y), $set(15.0)))),
                    )
                };
                let mut ys = [0.0; $lanes];
                let mut values = [0.0; $lanes];
                // SAFETY: ys holds one full vector; the store is unaligned.
                unsafe { $store(ys.as_mut_ptr(), y) };
                // SAFETY: values holds one full vector; the store is unaligned.
                unsafe { $store(values.as_mut_ptr(), value) };
                let lanes = out.iter_mut().zip(r).zip(c).zip(ys).zip(values);
                for (k, ((((slot, &r), &c), y), value)) in lanes.enumerate() {
                    *slot = if valid >> k & 1 == 0 {
                        scalar(r, c)
                    } else if y <= 0.0 {
                        Ok(0.0)
                    } else if y >= 1.0 {
                        Ok(if derivative { 0.0 } else { 1.0 })
                    } else if value.is_finite() {
                        Ok(value)
                    } else {
                        scalar(r, c)
                    };
                }
            }
            let done = out.len() - out.len() % $lanes;
            for ((slot, &r), &c) in out.iter_mut().zip(r).zip(c).skip(done) {
                *slot = scalar(r, c);
            }
        }

        /// Semi-major axis of pairs; all slices have the length of `out`.
        #[target_feature(enable = "avx2")]
        unsafe fn $pair(mu: &[$t], dr: &[[$t; 3]], dv: &[[$t; 3]], out: &mut [Result<$t, Error>]) {
            let zero = $set(0.0);
            // Column j of a group of rows.
            let column = |rows: &[[$t; 3]], j: usize| {
                let mut col = [0.0; $lanes];
                for (slot, row) in col.iter_mut().zip(rows) {
                    *slot = row.get(j).copied().unwrap_or(0.0);
                }
                col
            };
            let groups = mu
                .chunks_exact($lanes)
                .zip(dr.chunks_exact($lanes))
                .zip(dv.chunks_exact($lanes))
                .zip(out.chunks_exact_mut($lanes));
            for (((mu, dr), dv), out) in groups {
                let [cx, cy, cz] = [0, 1, 2].map(|j| column(dr, j));
                let [cp, cq, cs] = [0, 1, 2].map(|j| column(dv, j));
                // SAFETY: the chunk mu holds exactly one vector; the load is unaligned.
                let m = unsafe { $load(mu.as_ptr()) };
                // SAFETY: the column array holds one full vector; the load is unaligned.
                let x = unsafe { $load(cx.as_ptr()) };
                // SAFETY: the column array holds one full vector; the load is unaligned.
                let y = unsafe { $load(cy.as_ptr()) };
                // SAFETY: the column array holds one full vector; the load is unaligned.
                let z = unsafe { $load(cz.as_ptr()) };
                // SAFETY: the column array holds one full vector; the load is unaligned.
                let p = unsafe { $load(cp.as_ptr()) };
                // SAFETY: the column array holds one full vector; the load is unaligned.
                let q = unsafe { $load(cq.as_ptr()) };
                // SAFETY: the column array holds one full vector; the load is unaligned.
                let s = unsafe { $load(cs.as_ptr()) };
                // x - x is zero for a finite x and NaN for an infinite or NaN x.
                let finite_dr = $add($add($sub(x, x), $sub(y, y)), $sub(z, z));
                let finite_dv = $add($add($sub(p, p), $sub(q, q)), $sub(s, s));
                let r = $sqrt($add($add($mul(x, x), $mul(y, y)), $mul(z, z)));
                let w = $sub(
                    $div($set(2.0), r),
                    $div($add($add($mul(p, p), $mul(q, q)), $mul(s, s)), m),
                );
                let value = $div($set(1.0), w);
                let ok = $and(
                    $and(
                        $and(
                            $cmp::<{ _CMP_GT_OQ }>(m, zero),
                            $cmp::<{ _CMP_EQ_OQ }>($sub(m, m), zero),
                        ),
                        $and(
                            $cmp::<{ _CMP_EQ_OQ }>(finite_dr, zero),
                            $cmp::<{ _CMP_EQ_OQ }>(finite_dv, zero),
                        ),
                    ),
                    $and(
                        $and(
                            $cmp::<{ _CMP_GT_OQ }>(r, zero),
                            $cmp::<{ _CMP_EQ_OQ }>($sub(r, r), zero),
                        ),
                        $and(
                            $cmp::<{ _CMP_EQ_OQ }>($sub(w, w), zero),
                            $cmp::<{ _CMP_EQ_OQ }>($sub(value, value), zero),
                        ),
                    ),
                );
                let valid = u32::from_ne_bytes($mask(ok).to_ne_bytes());
                let mut values = [0.0; $lanes];
                // SAFETY: values holds one full vector; the store is unaligned.
                unsafe { $store(values.as_mut_ptr(), value) };
                let lanes = out.iter_mut().zip(mu).zip(dr).zip(dv).zip(values);
                for (k, ((((slot, &mu), &dr), &dv), value)) in lanes.enumerate() {
                    *slot = if valid >> k & 1 == 1 {
                        Ok(value)
                    } else {
                        pair_semi_major_axis(mu, dr, dv)
                    };
                }
            }
            let done = out.len() - out.len() % $lanes;
            let rest = out.iter_mut().zip(mu).zip(dr).zip(dv).skip(done);
            for (((slot, &mu), &dr), &dv) in rest {
                *slot = pair_semi_major_axis(mu, dr, dv);
            }
        }
    };
}
kernels! {
    weights64, pair64, f64, 4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_set1_pd,
    _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd, _mm256_div_pd, _mm256_sqrt_pd,
    _mm256_cmp_pd, _mm256_and_pd, _mm256_movemask_pd
}
kernels! {
    weights32, pair32, f32, 8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_set1_ps,
    _mm256_add_ps, _mm256_sub_ps, _mm256_mul_ps, _mm256_div_ps, _mm256_sqrt_ps,
    _mm256_cmp_ps, _mm256_and_ps, _mm256_movemask_ps
}

/// Views a slice of `T` as a slice of `U`. Only used when `T` and `U` are the same type.
///
/// # Safety
/// `T` and `U` must be the same type.
unsafe fn same<T, U>(s: &[T]) -> &[U] {
    // SAFETY: the caller says T is U, so pointer, length and layout agree.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}

/// Mutable form of [`same`].
///
/// # Safety
/// `T` and `U` must be the same type.
unsafe fn same_mut<T, U>(s: &mut [T]) -> &mut [U] {
    // SAFETY: the caller says T is U, so pointer, length and layout agree.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<U>(), s.len()) }
}

/// Weights for all elements. Call only after `available()` is true; slice lengths are equal.
pub(crate) fn weights<T: Float>(r: &[T], c: &[T], out: &mut [Result<T, Error>], derivative: bool) {
    // Float is sealed to f32 and f64: T is f32 with 24 mantissa digits and f64 otherwise.
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: T is f32 here.
        let r = unsafe { same(r) };
        // SAFETY: T is f32 here.
        let c = unsafe { same(c) };
        // SAFETY: T is f32 here.
        let out = unsafe { same_mut(out) };
        // SAFETY: the caller checked AVX2.
        unsafe { weights32(r, c, out, derivative) };
    } else {
        // SAFETY: T is f64 here.
        let r = unsafe { same(r) };
        // SAFETY: T is f64 here.
        let c = unsafe { same(c) };
        // SAFETY: T is f64 here.
        let out = unsafe { same_mut(out) };
        // SAFETY: the caller checked AVX2.
        unsafe { weights64(r, c, out, derivative) };
    }
}

/// Semi-major axes for all pairs. Call only after `available()` is true; lengths are equal.
pub(crate) fn pair<T: Float>(mu: &[T], dr: &[[T; 3]], dv: &[[T; 3]], out: &mut [Result<T, Error>]) {
    // Float is sealed to f32 and f64: T is f32 with 24 mantissa digits and f64 otherwise.
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: T is f32 here.
        let mu = unsafe { same(mu) };
        // SAFETY: T is f32 here.
        let dr = unsafe { same(dr) };
        // SAFETY: T is f32 here.
        let dv = unsafe { same(dv) };
        // SAFETY: T is f32 here.
        let out = unsafe { same_mut(out) };
        // SAFETY: the caller checked AVX2.
        unsafe { pair32(mu, dr, dv, out) };
    } else {
        // SAFETY: T is f64 here.
        let mu = unsafe { same(mu) };
        // SAFETY: T is f64 here.
        let dr = unsafe { same(dr) };
        // SAFETY: T is f64 here.
        let dv = unsafe { same(dv) };
        // SAFETY: T is f64 here.
        let out = unsafe { same_mut(out) };
        // SAFETY: the caller checked AVX2.
        unsafe { pair64(mu, dr, dv, out) };
    }
}
