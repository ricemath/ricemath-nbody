Before this row 4 mutants were not caught; this row kills 4 and lists 0 as equivalent (the cargo-mutants tool was not on the machine, so each change was reasoned by hand against the new tests).

| Location                               | Mutation    | Killed by                                                                                             |
| -------------------------------------- | ----------- | ----------------------------------------------------------------------------------------------------- |
| `capi/src/lib.rs` `ov`, `an > 0`       | `>` to `>=` | `empty_vel_range_inside_acc_is_not_an_overlap` (an empty range inside another must not give code 769) |
| `capi/src/lib.rs` `ov`, `a0 < b1`      | `<` to `<=` | `acc_range_ending_where_vel_begins_is_accepted` (the end of one range equals the start of the other)  |
| `capi/src/lib.rs` `ov`, `b0 < a1`      | `<` to `<=` | `vel_range_ending_where_acc_begins_is_accepted` (same, other order)                                   |
| `capi/src/lib.rs` `VERSION_LEN`, `+ 1` | `+` to `*`  | `version_is_the_core_version_with_a_final_nul` (the byte after the version text must be 0)            |

No mutant here is equivalent: each one changes a result that a C caller can see.

## TIMEOUT

`copy_text`, `len -= 1` to `len /= 1`: the loop `while !text.is_char_boundary(len)` then never changes `len` when the cut is inside a multibyte character, so it runs with no limit. In the real code `len` falls by 1 each pass and stops at 0 at the latest, because index 0 is always a char boundary, so the loop has a limit. The test `cut_inside_a_multibyte_char_backs_up_to_a_boundary` (in the `copy_text_tests` module of `capi/src/lib.rs`) enters that loop with a cut inside a character; with the mutant it does not end, so the mutant is stopped by the time limit of the tool. The real code is not changed. No code in the real path can run without a limit.
