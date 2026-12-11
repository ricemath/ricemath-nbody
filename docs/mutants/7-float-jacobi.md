Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/float.rs:159 `f64_to_f32` | `0x7f80_0000 \| payload` `\|` to `^` | The payload is at most 23 bits (`fraction >> 29` or the quiet bit 0x0040_0000), so it shares no bit with 0x7f80_0000 and `\|` equals `^`. |
| src/float.rs:165 `f64_to_f32` | `fraction \| (1 << 52)` `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it and `\|` equals `^`. |
| src/float.rs:166 `f64_to_f32` | `exponent < 897` to `<=` | At exponent 897 the subnormal branch shifts by 926 - 897 = 29 and adds exponent field 0, which is the same value as the normal branch `(897 - 897) << 23` plus a shift of 29. |
| src/float.rs:176 `f64_to_f32` | `sign \| magnitude` `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most 0x7f80_0000, so the two share no bit. |
| src/jacobi.rs:257 `stumpff` | `z > 0` to `>=` | Here `\|z\| >= 0.1` (the series branch took smaller values), so `z` is never 0 in this branch. |
| src/jacobi.rs:282 `universal_anomaly` | `\|\|` to `&&` | A nonfinite `chi` or `delta` makes `z`, `c`, `s` or the result of `kepler_drift` nonfinite, and `kepler_drift` returns `NoValue` for both the break and the continue path. |
| src/jacobi.rs:376 `kepler_drift` | `r > 0` to `>=` | With `r == 0` the term `root_gm / (r * r0)` is infinite, so `fd` or `gd` is nonfinite and the `all(is_finite)` test fails the same way. |
| src/timescales.rs:169 `min_crossing_time` | `skip(i + 1)` `+` to `*` | `skip(i * 1)` adds only the pair `(i, i)`, whose relative velocity is 0, so `w > 0` is false and the pair is ignored. |
