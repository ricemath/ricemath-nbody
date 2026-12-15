//! Four f64 lanes or eight f32 lanes. No fused operations or horizontal sums.
use crate::encounter::{changeover_weight, changeover_weight_derivative};
use crate::timescales::pair_semi_major_axis;
use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

macro_rules! kernel {
    ($name:ident, $t:ty, $load:ident, $store:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name(input: [[$t; 8]; 5], kind: u8) -> ([$t; 8], [$t; 8]) {
            let [a, b, x, y, z] = input;
            // SAFETY: each array holds at least one vector; loads are unaligned.
            let a = unsafe { $load(a.as_ptr()) };
            // SAFETY: b holds at least one vector.
            let b = unsafe { $load(b.as_ptr()) };
            // SAFETY: x holds at least one vector.
            let x = unsafe { $load(x.as_ptr()) };
            // SAFETY: y holds at least one vector.
            let y = unsafe { $load(y.as_ptr()) };
            // SAFETY: z holds at least one vector.
            let z = unsafe { $load(z.as_ptr()) };
            let add: unsafe fn(_, _) -> _ = $add;
            // SAFETY: AVX2 was checked; the pointer also supports older intrinsic signatures.
            let add = |a, b| unsafe { add(a, b) };
            let sub: unsafe fn(_, _) -> _ = $sub;
            // SAFETY: AVX2 was checked; the pointer also supports older intrinsic signatures.
            let sub = |a, b| unsafe { sub(a, b) };
            let mul: unsafe fn(_, _) -> _ = $mul;
            // SAFETY: AVX2 was checked; the pointer also supports older intrinsic signatures.
            let mul = |a, b| unsafe { mul(a, b) };
            let div: unsafe fn(_, _) -> _ = $div;
            // SAFETY: AVX2 was checked; the pointer also supports older intrinsic signatures.
            let div = |a, b| unsafe { div(a, b) };
            let set: unsafe fn(_) -> _ = $set;
            // SAFETY: AVX2 was checked before entering this function.
            let c = |v| unsafe { set(v) };
            let (stage, value) = if kind == 2 {
                let w = sub(
                    div(c(2.0), a),
                    div(add(add(mul(x, x), mul(y, y)), mul(z, z)), b),
                );
                (w, div(c(1.0), w))
            } else {
                let width = div(mul(b, c(9.0)), c(10.0));
                let y = div(sub(a, div(b, c(10.0))), width);
                let value = if kind == 0 {
                    mul(
                        mul(mul(y, y), y),
                        add(c(10.0), mul(y, sub(mul(c(6.0), y), c(15.0)))),
                    )
                } else {
                    let first = mul(mul(c(30.0), y), y);
                    let second = mul(mul(mul(c(60.0), y), y), y);
                    let third = mul(mul(mul(mul(c(30.0), y), y), y), y);
                    div(add(sub(first, second), third), width)
                };
                (y, value)
            };
            let mut stages = [0.0; 8];
            let mut values = [0.0; 8];
            // SAFETY: each destination holds at least one vector; stores are unaligned.
            unsafe { $store(stages.as_mut_ptr(), stage) };
            // SAFETY: values holds at least one vector.
            unsafe { $store(values.as_mut_ptr(), value) };
            (stages, values)
        }
    };
}
kernel!(
    eval64,
    f64,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
kernel!(
    eval32,
    f32,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);

fn evaluate<T: Float>(input: [[T; 8]; 5], kind: u8) -> ([T; 8], [T; 8]) {
    if T::MANTISSA_DIGITS == 24 {
        let input = input.map(|v| v.map(|x| <f32 as Float>::from_f64(x.to_f64())));
        // SAFETY: only called after available() reports AVX2 support.
        let (a, b) = unsafe { eval32(input, kind) };
        (
            a.map(|v| T::from_f64(f64::from(v))),
            b.map(|v| T::from_f64(f64::from(v))),
        )
    } else {
        // SAFETY: only called after available() reports AVX2 support.
        let (a, b) = unsafe { eval64(input.map(|v| v.map(Float::to_f64)), kind) };
        (a.map(T::from_f64), b.map(T::from_f64))
    }
}

pub(crate) fn weights<T: Float>(r: &[T], c: &[T], out: &mut [Result<T, Error>], derivative: bool) {
    let lanes = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    let scalar = if derivative {
        changeover_weight_derivative
    } else {
        changeover_weight
    };
    for ((r, c), out) in r
        .chunks(lanes)
        .zip(c.chunks(lanes))
        .zip(out.chunks_mut(lanes))
    {
        if out.len() < lanes {
            for ((&r, &c), slot) in r.iter().zip(c).zip(out) {
                *slot = scalar(r, c);
            }
            continue;
        }
        let mut a = [T::ZERO; 8];
        let mut b = [T::ONE; 8];
        for ((a, b), (&r, &c)) in a.iter_mut().zip(&mut b).zip(r.iter().zip(c)) {
            *a = r;
            *b = c;
        }
        let (ys, values) = evaluate([a, b, a, a, a], u8::from(derivative));
        for ((((&r, &c), y), value), slot) in r.iter().zip(c).zip(ys).zip(values).zip(out) {
            *slot = if !(r.is_finite() && r >= T::ZERO && c.is_finite() && c > T::ZERO) {
                scalar(r, c)
            } else if y <= T::ZERO {
                Ok(T::ZERO)
            } else if y >= T::ONE {
                Ok(if derivative { T::ZERO } else { T::ONE })
            } else if value.is_finite() {
                Ok(value)
            } else {
                scalar(r, c)
            };
        }
    }
}

pub(crate) fn pair<T: Float>(mu: &[T], dr: &[[T; 3]], dv: &[[T; 3]], out: &mut [Result<T, Error>]) {
    let lanes = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    for (((mu, dr), dv), out) in mu
        .chunks(lanes)
        .zip(dr.chunks(lanes))
        .zip(dv.chunks(lanes))
        .zip(out.chunks_mut(lanes))
    {
        if out.len() < lanes {
            for (((&mu, &dr), &dv), slot) in mu.iter().zip(dr).zip(dv).zip(out) {
                *slot = pair_semi_major_axis(mu, dr, dv);
            }
            continue;
        }
        let mut input = [[T::ZERO; 8]; 5];
        let [radii, masses, xs, ys, zs] = &mut input;
        for (((((r, m), x), y), z), ((&mu, &dr), &[vx, vy, vz])) in radii
            .iter_mut()
            .zip(masses)
            .zip(xs)
            .zip(ys)
            .zip(zs)
            .zip(mu.iter().zip(dr).zip(dv))
        {
            *r = crate::vector::norm(dr);
            *m = mu;
            *x = vx;
            *y = vy;
            *z = vz;
        }
        let radii = *radii;
        let (stages, values) = evaluate(input, 2);
        for ((((((&mu, &dr), &dv), r), w), value), slot) in mu
            .iter()
            .zip(dr)
            .zip(dv)
            .zip(radii)
            .zip(stages)
            .zip(values)
            .zip(out)
        {
            *slot = if mu.is_finite()
                && mu > T::ZERO
                && dr.iter().chain(&dv).all(|v| v.is_finite())
                && r.is_finite()
                && r > T::ZERO
                && w.is_finite()
                && value.is_finite()
            {
                Ok(value)
            } else {
                pair_semi_major_axis(mu, dr, dv)
            };
        }
    }
}
