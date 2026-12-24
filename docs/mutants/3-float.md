Not caught before this row: 5; killed by this row: 1; equivalent: 4.

Locations refer to the unchanged production source of `src/float.rs`, function
`f64_to_f32`. The new tests are in `tests/mutants_3_float.rs`.

## Killed

| Location           | Mutation     | Test                                                                             |
| ------------------ | ------------ | -------------------------------------------------------------------------------- |
| `src/float.rs:157` | `>>` to `<<` | `nan_payload_high_bits_are_kept`: the NaN payload bit 50 must become f32 bit 21. |

## Equivalent

| Location           | Mutation    | Reason                                                                                                                                                                                                   |
| ------------------ | ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `src/float.rs:159` | `\|` to `^` | In `0x7f80_0000 \| payload`, `payload` is at most `0x007f_ffff` (bits 0..=22) and `0x7f80_0000` holds only bits 23..=30, so they share no bit.                                                           |
| `src/float.rs:165` | `\|` to `^` | `fraction` is masked to bits 0..=51, so it never has bit 52 set and `fraction \| (1 << 52)` equals `fraction ^ (1 << 52)`.                                                                               |
| `src/float.rs:166` | `<` to `<=` | At `exponent == 897` the subnormal branch computes `round_significand(significand, 926 - 897)`, which equals the normal branch's `(0 << 23) + round_significand(significand, 29)`.                       |
| `src/float.rs:176` | `\|` to `^` | `sign` holds only bit 31 and `magnitude` is at most `0x7fff_ffff` (infinity `0x7f80_0000` plus a payload below `0x0080_0000`, or a rounded finite value at most `0x7f80_0000`), so the two share no bit. |

## Validation

cargo-mutants 27.1.0 with `--re f64_to_f32` added to the requested command (for
time) tested 36 of the function's mutants before the session time limit: 33
caught, 3 missed (159:21, 165:36, 166:21, all listed as equivalent above), no
timeouts. The 176:42 mutant was not reached in that run. The quiet-bit mutant
`157:30 | to ^` is caught by `quiet_nan_stays_a_quiet_nan`.
