Not caught before this row: 5; killed by this row: 2; equivalent: 3.

Locations refer to the unchanged production source of `src/float.rs`, function
`f64_to_f32`. The new tests are in `tests/mutants_3_float.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/float.rs:157` | `>>` to `<<` | `nan_payload_high_bits_are_kept`: the NaN payload bit 50 must become f32 bit 21. |
| `src/float.rs:159` | `\|` to `^` | `quiet_nan_stays_a_quiet_nan`: a quiet NaN must stay a NaN, not become infinity. |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `src/float.rs:165` | `\|` to `^` | `fraction` is masked to bits 0..=51, so it never has bit 52 set and `fraction \| (1 << 52)` equals `fraction ^ (1 << 52)`. |
| `src/float.rs:166` | `<` to `<=` | At `exponent == 897` the subnormal branch computes `round_significand(significand, 926 - 897)`, which equals the normal branch's `(0 << 23) + round_significand(significand, 29)`. |
| `src/float.rs:176` | `\|` to `^` | `sign` holds only bit 31 and `magnitude` is at most `0x7fff_ffff` (infinity `0x7f80_0000` plus a payload below `0x0080_0000`, or a rounded finite value at most `0x7f80_0000`), so the two share no bit. |
