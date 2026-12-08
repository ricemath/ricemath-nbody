Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

# Equivalent mutants in `src/float.rs`, `src/jacobi.rs` and `src/timescales.rs`

Source of the list: cargo-mutants 27.1.0 on `src/float.rs`, `src/jacobi.rs` and `src/timescales.rs`.
The line numbers are those of the mutation report; they match the current code. No mutant shows a
defect in the real code. `tests/mutants_4_float_jacobi.rs` checks the observable behavior at each
site (exact bits at the f32 conversion boundaries, Kepler drift values and errors, crossing times). A
later code change that makes a mutant observable will make one of these tests fail.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/float.rs:159:21` (`f64_to_f32`) | `0x7f80_0000 \| payload` to `^` | `payload` is `(fraction >> 29) \| 0x0040_0000` with `fraction < 2^52`, so it is below `2^23` and has no bit in common with `0x7f80_0000`; `\|` and `^` give the same bits. |
| `src/float.rs:165:36` (`f64_to_f32`) | `fraction \| (1_u64 << 52)` to `^` | `fraction` is `bits & 0x000f_ffff_ffff_ffff`, so bit 52 is always clear and setting or toggling it gives the same value. |
| `src/float.rs:166:21` (`f64_to_f32`) | `exponent < 897` to `<=` | At `exponent == 897` the subnormal branch gives `round_significand(significand, 29)` and the normal branch gives `(0 << 23) + round_significand(significand, 29)`, which is the same number. |
| `src/float.rs:176:42` (`f64_to_f32`) | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (the NaN pattern, infinity, or a finite value whose rounding carry stops at `0x7f80_0000`), so the two have no bit in common. |
| `src/jacobi.rs:257:17` (`stumpff`) | `z > T::ZERO` to `>=` | This branch runs only when `z.abs() < 0.1` is false, so `z` is never zero there, and for `NaN` both `>` and `>=` are false. |
| `src/jacobi.rs:282:29` (`universal_anomaly`) | `!chi.is_finite() \|\| !delta.is_finite()` to `&&` | A nonfinite `delta` makes `chi - delta` nonfinite. A finite `delta` needs a finite residual, which bounds `abs(chi)` far below the half unit in the last place of `MAX` (the terms `r0 * chi`, `b * chi^3 * s` and `alpha * chi^2` must all be finite). So `chi - delta` stays finite, the two tests are always true or false together, and `\|\|` equals `&&`. |
| `src/jacobi.rs:376:10` (`kepler_drift`) | `r > T::ZERO` to `>=` | When `r` is zero, `fd = root_gm / (r * r0) * (...)` and `gd = 1 - chi * chi * c / r` are infinite or `NaN`, so the `all(is_finite)` test in the same condition is false and the result is the same `Error::NoValue`. |
| `src/timescales.rs:169:54` (`min_crossing_time`) | `skip(i + 1)` to `skip(i * 1)` | The added pair is body `i` with itself, where `dv = sub(vi, vi)` is exactly zero (the inputs are checked finite), so `w > T::ZERO` is false and the pair is skipped. |

## Method

`cargo mutants` could not run in the authoring session (the session needed an approval for it that
it did not have). The list above is from the mutation report in the task. The reason for each entry
was checked against the code of each function.
