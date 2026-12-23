//! The four-pair blocked `accelerations` must give the same bits as the scalar pair loop of the
//! previous version. The previous loop is copied here as `old_accelerations`.

use ricemath_nbody::vector::{dot, sub};
use ricemath_nbody::{Error, Float, accelerations};

/// The previous scalar pair loop, copied unchanged (one pair at a time, sums in pair order).
fn old_accelerations<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    acc: &mut [[T; 3]],
) -> Result<(), Error> {
    acc.fill([T::ZERO; 3]);
    let e2 = softening * softening;
    let mut rest: &mut [[T; 3]] = acc;
    for (i, (&mi, &pi)) in mu.iter().zip(pos).enumerate() {
        let Some((ai, tail)) = core::mem::take(&mut rest).split_first_mut() else {
            break;
        };
        for ((&mj, &pj), aj) in mu.iter().zip(pos).skip(i + 1).zip(tail.iter_mut()) {
            let d = sub(pj, pi);
            let d2 = dot(d, d) + e2;
            if d2 <= T::ZERO {
                return Err(Error::NoValue {
                    reason: "old: zero distance",
                });
            }
            let r = d2.sqrt();
            let f = T::ONE / (d2 * r);
            let fi = mj * f;
            let fj = mi * f;
            for ((a, b), &dc) in ai.iter_mut().zip(aj.iter_mut()).zip(&d) {
                *a = *a + fi * dc;
                *b = *b - fj * dc;
            }
        }
        rest = tail;
    }
    if acc.iter().flatten().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "old: overflow",
        })
    }
}

/// Deterministic pseudo-random values in [-1, 1) from a linear congruential step (test data only).
fn lcg(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    let top = f64::from(u32::try_from(*state >> 32).unwrap_or(0));
    top / 4_294_967_296.0 - 1.0
}

/// Values of the given count with a mix of ordinary, zero, signed zero, subnormal and large inputs.
fn inputs(n: usize, seed: u64) -> (Vec<f64>, Vec<[f64; 3]>) {
    let mut s = seed;
    let mu = (0..n)
        .map(|k| {
            if k % 7 == 3 {
                0.0
            } else {
                0.5 + lcg(&mut s).abs()
            }
        })
        .collect();
    let pos = (0..n)
        .map(|k| match k % 11 {
            5 => [-0.0, 0.0, -0.0],
            6 => [f64::MIN_POSITIVE / 4.0, 0.0, 0.0],
            _ => [lcg(&mut s) * 3.0, lcg(&mut s) * 3.0, lcg(&mut s) * 3.0],
        })
        .collect();
    (mu, pos)
}

/// Compares the old and the new code bit for bit, including the result.
fn same_bits<T: Float>(mu: &[T], pos: &[[T; 3]], softening: T) -> Result<(), String> {
    let mut old = vec![[T::ZERO; 3]; mu.len()];
    let mut new = vec![[T::ZERO; 3]; mu.len()];
    let r_old = old_accelerations(mu, pos, softening, &mut old);
    let r_new = accelerations(mu, pos, softening, &mut new);
    if r_old.is_ok() != r_new.is_ok() {
        return Err(format!("result differs: old {r_old:?} new {r_new:?}"));
    }
    if r_old.is_err() {
        return Ok(());
    }
    for (a, b) in old.iter().flatten().zip(new.iter().flatten()) {
        if a.to_f64().to_bits() != b.to_f64().to_bits() {
            return Err(format!("bits differ: {a:?} {b:?}"));
        }
    }
    Ok(())
}

#[test]
fn blocked_sums_have_the_old_bits_for_f64() -> Result<(), String> {
    // Given the old and the new code, when they run on the same inputs, then every output bit is equal.
    for n in [2, 3, 5, 100, 1000] {
        for seed in 1..4_u64 {
            let (mu, pos) = inputs(n, seed);
            same_bits(&mu, &pos, 0.0)?;
            same_bits(&mu, &pos, 0.25)?;
        }
    }
    Ok(())
}

#[test]
fn blocked_sums_have_the_old_bits_for_f32() -> Result<(), String> {
    // Given the old and the new code in f32, when they run on the same inputs, then every bit is equal.
    for n in [2, 3, 5, 100, 1000] {
        let (mu, pos) = inputs(n, 9);
        // Test data only: the decimal text of each value is rounded to f32 (no cast).
        let mu32: Vec<f32> = mu
            .iter()
            .map(|x| x.to_string().parse().unwrap_or(0.0))
            .collect();
        let pos32: Vec<[f32; 3]> = pos
            .iter()
            .map(|p| p.map(|x| x.to_string().parse().unwrap_or(0.0)))
            .collect();
        same_bits(&mu32, &pos32, 0.0_f32)?;
        same_bits(&mu32, &pos32, 0.5_f32)?;
    }
    Ok(())
}

#[test]
fn special_values_keep_the_old_result() -> Result<(), String> {
    // Given infinite, NaN, zero-distance and overflowing inputs, when both codes run, then they agree.
    let cases: [(Vec<f64>, Vec<[f64; 3]>, f64); 4] = [
        (
            vec![1.0, f64::INFINITY, 1.0, 1.0, 1.0],
            vec![[0.0; 3]; 5],
            0.0,
        ),
        (
            vec![1.0, 1.0, 1.0, 1.0, 1.0],
            vec![[f64::NAN, 0.0, 0.0]; 5],
            0.0,
        ),
        (vec![1.0, 1.0, 1.0, 1.0, 1.0], vec![[0.0; 3]; 5], 0.0),
        (
            vec![f64::MAX, f64::MAX, 1.0, 1.0, 1.0],
            vec![[0.0; 3], [1e-300, 0.0, 0.0], [1.0; 3], [2.0; 3], [3.0; 3]],
            0.0,
        ),
    ];
    for (mu, pos, s) in &cases {
        same_bits(mu, pos, *s)?;
    }
    Ok(())
}

/// Hand benchmark (run with `--release --ignored --nocapture`): median of five samples, ns per pair.
#[test]
#[ignore = "timing run by hand, see docs/benchmarks.md"]
fn time_old_and_new_accelerations() -> Result<(), String> {
    for n in [100, 1000] {
        let (mu, pos) = inputs(n, 5);
        let mut acc = vec![[0.0_f64; 3]; n];
        let pairs = f64::from(u32::try_from(n * (n - 1) / 2).unwrap_or(0));
        let mut old_t = Vec::new();
        let mut new_t = Vec::new();
        for _ in 0..5 {
            let start = std::time::Instant::now();
            for _ in 0..3 {
                old_accelerations(&mu, &pos, 0.1, &mut acc).map_err(|e| format!("{e:?}"))?;
            }
            old_t.push(start.elapsed().as_secs_f64() * 1e9 / (3.0 * pairs));
            let start = std::time::Instant::now();
            for _ in 0..3 {
                accelerations(&mu, &pos, 0.1, &mut acc).map_err(|e| format!("{e:?}"))?;
            }
            new_t.push(start.elapsed().as_secs_f64() * 1e9 / (3.0 * pairs));
        }
        old_t.sort_by(f64::total_cmp);
        new_t.sort_by(f64::total_cmp);
        println!(
            "n={n} old_ns_per_pair={:.3} new_ns_per_pair={:.3}",
            old_t[2], new_t[2]
        );
    }
    Ok(())
}
