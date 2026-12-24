Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

# Equivalent mutants in `src/float.rs`, `src/jacobi.rs` and `src/timescales.rs`

Source: cargo-mutants 27.1.0 at commit 15d5d3f5be. Each line names the function and the operator,
because line numbers can move. The reason column has one sentence that a reviewer can check in the code.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/float.rs:159` (`f64_to_f32`), col 21 | `0x7f80_0000 \| payload` to `^` | `payload` is 0 or `(fraction >> 29) \| 0x0040_0000` with `fraction` below `1 << 52`, so its set bits are all inside `0x007f_ffff`, which shares no bit with `0x7f80_0000`, and XOR of disjoint bits equals OR. |
| `src/float.rs:165` (`f64_to_f32`), col 36 | `fraction \| (1_u64 << 52)` to `^` | `fraction` is `bits & 0x000f_ffff_ffff_ffff`, so bit 52 is always clear and XOR equals OR. |
| `src/float.rs:166` (`f64_to_f32`), col 21 | `exponent < 897` to `<=` | At `exponent == 897` the subnormal branch returns `round_significand(significand, 926 - 897)` and the normal branch returns `((897 - 897) << 23) + round_significand(significand, 29)`, which are the same expression. |
| `src/float.rs:176` (`f64_to_f32`), col 42 | `sign \| magnitude` to `^` | `sign` is only bit 31 and every branch keeps `magnitude` at or below `0x7fff_ffff` (the normal branch reaches at most `(253 << 23) + (1 << 24) == 0x7f80_0000` for `exponent <= 1150`), so XOR of disjoint bits equals OR. |
| `src/jacobi.rs:257` (`stumpff`), col 17 | `z > T::ZERO` to `>=` | Both signed zeros take the earlier `z.abs() < 0.1` series branch and NaN makes both `>` and `>=` false, so the branch test never sees an input where the two operators differ. |
| `src/jacobi.rs:282` (`universal_anomaly`), col 29 | `!chi.is_finite() \|\| !delta.is_finite()` to `&&` | The forms differ only when a finite `delta` makes finite `chi - delta` overflow, which needs `\|chi\|` at least half an ulp of `T::MAX` (`2^970` in `f64`, `2^103` in `f32`), but a finite `residual` needs `b * chi * chi * chi`, `alpha * chi * chi` and `r0 * chi` to be finite with `b = 1 - alpha * r0` either exactly 0 (then `alpha * r0` rounds to 1, so `\|chi\|^3 <= MAX^2`, `\|chi\| <= 2^683` or `2^86`) or at least `EPSILON / 2` in size (so `\|chi\| <= 2^359` or `2^51`), and a nonfinite `residual` gives a nonfinite `delta`, so the overflow case cannot occur. |
| `src/jacobi.rs:376` (`kepler_drift`), col 10 | `r > T::ZERO` to `>=` | When `r == 0`, `fd = root_gm / (r * r0) * (...)` is infinite or NaN and `pos` is nonzero by the input check, so `fd * pos` gives a nonfinite velocity component and the `all(is_finite)` term of the same condition rejects the result. |
| `src/timescales.rs:169` (`min_crossing_time`), col 54 | `skip(i + 1)` to `skip(i * 1)` | The only extra pair is a body with itself, whose `dv = sub(vi, vi)` is exactly zero for the checked finite components, so `w == 0` and the `w > T::ZERO` guard skips it. |

No mutant showed that the real code is wrong. This row adds no test, because each of the 8 mutants is
equivalent; earlier rows (`tests/mutants_2_jacobi_timescales.rs`, `tests/mutants_3_float.rs`,
`tests/mutants_4_float_jacobi.rs`) already test the boundaries named above.
