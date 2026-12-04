Not caught before this row: 2; killed by this row: 2; equivalent: 0.

The locations below use the original report's line numbers and identify the
current expressions by name. No production code is changed.

| Location | Mutation | Observable difference and regression test |
|---|---|---|
| `capi/src/lib.rs:195`, `ov`, `bn > 0` | `>` to `>=` | A zero-length input whose pointer lies strictly inside a mutable array is incorrectly rejected; `capi/tests/mutants_2_ov.rs` tests both stage exports in both precisions against the core stage result. |
| `capi/src/lib.rs:959`, `VERSION_LEN` | `+` to `*` | Multiplying the core version length by one removes the allocated nul slot; `copy_text_tests::version_storage_includes_its_terminator` checks the exact backing-array length, bytes, terminator and exported pointer without scanning beyond a mutated allocation. |

There are no equivalent mutants among the two reported survivors.

## Timeout

| Location | Mutation | Loop bound |
|---|---|---|
| `capi/src/lib.rs:159`, `copy_text` | `len -= 1` to `len /= 1` | Division by one leaves `len` unchanged when truncation splits a UTF-8 character, so the while loop has no iteration limit and never reaches a character boundary. |

The existing multibyte truncation unit test exercises that condition. Production
code is unchanged: its decrement reaches a boundary in at most three iterations
because UTF-8 characters occupy at most four bytes. The mutated loop has no such
progress guarantee.

## Validation

Validation results will be recorded after the mutation runs and project gate.
