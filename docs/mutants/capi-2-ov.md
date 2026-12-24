Not caught before this row: 2; killed by this row: 2; equivalent: 0.

The locations below use the original report's line numbers and identify the
current expressions by name. No production code is changed.

| Location                              | Mutation    | Observable difference and regression test                                                                                                                                                                                                                         |
| ------------------------------------- | ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `capi/src/lib.rs:195`, `ov`, `bn > 0` | `>` to `>=` | A zero-length input whose pointer lies strictly inside a mutable array is incorrectly rejected; `capi/tests/mutants_2_ov.rs` tests both stage exports in both precisions against the core stage result.                                                           |
| `capi/src/lib.rs:959`, `VERSION_LEN`  | `+` to `*`  | Multiplying the core version length by one removes the allocated nul slot; `copy_text_tests::version_storage_includes_its_terminator` checks the exact backing-array length, bytes, terminator and exported pointer without scanning beyond a mutated allocation. |

There are no equivalent mutants among the two reported survivors.

## Timeout

| Location                           | Mutation                 | Loop bound                                                                                                                                                        |
| ---------------------------------- | ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `capi/src/lib.rs:159`, `copy_text` | `len -= 1` to `len /= 1` | Division by one leaves `len` unchanged when truncation splits a UTF-8 character, so the while loop has no iteration limit and never reaches a character boundary. |

The existing multibyte truncation unit test exercises that condition. Production
code is unchanged: its decrement reaches a boundary in at most three iterations
because UTF-8 characters occupy at most four bytes. The mutated loop has no such
progress guarantee.

## Validation

The required cargo-mutants 27.1.0 command was run twice. The first scan reported
62 mutants: 55 caught, one missed (`VERSION_LEN`), five unviable and one timeout.
The final scan, with all new tests present, reported 62 mutants: 56 caught, zero
missed, five unviable and the documented `copy_text` timeout. Its exit status was
3 because of that timeout. Both reported survivors are now caught.

The five new integration tests and the version-storage unit test pass, each in
under 0.01 seconds. All-target C API clippy and workspace formatting checks pass.
The first gate attempt passed Rust tests with and without default features,
doctests, C smoke tests and embedded builds, then stopped because staticcheck's
default cache directory was read-only. The final gate used writable caches under
`target/`, exited 0 and ended with `GATE GREEN`. It also passed Go checks,
WebAssembly replay, Python tests and Perl tests. Its existing MATLAB tool checks
printed `have: command not found` and skipped those checks; this test-only row
does not change the gate.
