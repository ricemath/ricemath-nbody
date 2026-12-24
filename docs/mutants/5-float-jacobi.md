Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

# Equivalent mutants in `src/float.rs`, `src/jacobi.rs` and `src/timescales.rs`

Source: cargo-mutants 27.1.0 at commit 820297aaf3. Each line below names the function and the operator,
because line numbers can move.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/float.rs:159` (`f64_to_f32`), col 21 | `0x7f80_0000 \| payload` to `^` | `payload` is `(fraction >> 29) \| 0x0040_0000` or 0, so it has bits only in `0x007f_ffff`, and that mask is disjoint from `0x7f80_0000`. Because the operands share no set bit, XOR gives the same result as OR. |
| `src/float.rs:165` (`f64_to_f32`), col 36 | `fraction \| (1_u64 << 52)` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff` (bits 0 to 51), so bit 52 is always clear and XOR gives the same result as OR. |
| `src/float.rs:166` (`f64_to_f32`), col 21 | `exponent < 897` to `<=` | At `exponent == 897` the subnormal branch gives `round_significand(significand, 926 - 897)`, which is `round_significand(significand, 29)`, and the normal branch gives `((897 - 897) << 23) + round_significand(significand, 29)`, which is the same value. |
| `src/float.rs:176` (`f64_to_f32`), col 42 | `sign \| magnitude` to `^` | `sign` is only bit 31, and every branch keeps `magnitude` at or below `0x7fff_ffff`: NaN and infinity are at most `0x7fff_ffff`, and the normal branch reaches at most `(253 << 23) + (1 << 24)`, which is `0x7f80_0000`. The bits are disjoint, so XOR gives the same result as OR. |
| `src/jacobi.rs:257` (`stumpff`), col 17 | `z > T::ZERO` to `>=` | `z == 0` (either sign) already takes the series branch through `z.abs() < 0.1`, and for NaN both `>` and `>=` are false, so this branch test never sees an input where the two operators differ. |
| `src/jacobi.rs:282` (`universal_anomaly`), col 29 | `!chi.is_finite() \|\| !delta.is_finite()` to `&&` | `chi` is finite on entry to each update after the first check, and `chi - delta` with a nonfinite `delta` is nonfinite. So the two forms differ only when finite `chi - delta` overflows with a finite `delta`. That needs `\|chi\| + \|delta\|` above `T::MAX` while `chi * chi * chi` and `r0 * chi` in the same residual stay finite. A hand search of about 30,000 `(r0, radial, sqrt(gm), alpha, dt)` points in `f64` and `f32` (powers of ten from 1e-300 to `MAX`, both signs) found no such input, so no test kills it today. |
| `src/jacobi.rs:376` (`kepler_drift`), col 10 | `r > T::ZERO` to `>=` | When `r == 0`, `fd = root_gm / (r * r0) * (...)` is infinite or NaN, and `pos` is nonzero by the input check. The velocity `fd * pos + gd * vel` therefore has a nonfinite component, and the `all(is_finite)` term in the same condition rejects the result. |
| `src/timescales.rs:169` (`min_crossing_time`), col 54 | `skip(i + 1)` to `skip(i * 1)` | The extra pair is a body with itself, for which `dv = sub(vi, vi)` is exactly zero (the components are checked as finite), so `w == 0`. The `w > T::ZERO` guard skips the pair, and the result does not change. |

No mutant showed that the real code is wrong.
