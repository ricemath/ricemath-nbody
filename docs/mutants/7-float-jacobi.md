Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

Lines named by the row text have moved; each place is given by function and operator.

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| `f64_to_f32`, `0x7f80_0000 \| payload` | `\|` to `^` | `payload` is below 2^23 and `0x7f80_0000` has only bits 23 to 30, so the two share no bit. |
| `f64_to_f32`, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it. |
| `f64_to_f32`, `if exponent < 897` | `<` to `<=` | At exponent 897 the subnormal branch computes `round_significand(significand, 926 - 897 = 29)` and the normal branch computes `(0 << 23) + round_significand(significand, 29)`: the same value. |
| `f64_to_f32`, `sign \| magnitude` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000`, so the two share no bit. |
| `stumpff`, `else if z > T::ZERO` | `>` to `>=` | `z == 0` has `abs(z) < 0.1` and takes the series branch first, so the branch never sees zero. |
| `universal_anomaly`, `!chi.is_finite() \|\| !delta.is_finite()` | `\|\|` to `&&` | `delta` is `residual / derivative` and `residual` holds `chi * chi` terms, so `chi - delta` overflows only after `delta` is already nonfinite; no input found gives a nonfinite `chi` with a finite `delta`. |
| `kepler_drift`, `if r > T::ZERO && ...` | `>` to `>=` | At `r == 0` the term `root_gm / (r * r0)` is infinite and `gd` divides by `r`, so `result` holds a nonfinite value and the `all(is_finite)` test fails anyway. |
| `min_crossing_time`, `.skip(i + 1)` | `+` to `*` | `skip(i)` adds only the pair `(i, i)`, whose relative velocity is zero, so `w > 0` is false and the pair is skipped. |
