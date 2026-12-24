4 previously uncaught; 0 killed by this row; 4 equivalent.

The locations refer to the unchanged production source. These four mutations were
already classified as equivalent in `1-jacobi-encounter.md`; this row checks their
boundary behavior explicitly rather than claiming that equivalent mutations can
be killed. No production code or generated reference values change.

| Location                                     | Mutation    | Reason                                                                                                                                                           |
| -------------------------------------------- | ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `src/jacobi.rs:225`, `stumpff`               | `>` to `>=` | Both signed zeros take the preceding `abs(z) < 0.1` series branch, so the changed comparison cannot distinguish them.                                            |
| `src/jacobi.rs:250`, `universal_anomaly`     | `           |                                                                                                                                                                  | `to`&&` | A nonfinite delta makes the updated chi nonfinite, while a nonfinite iterate propagates through the Stumpff and residual arithmetic to a nonfinite delta, so both guards reject with the same convergence error. |
| `src/jacobi.rs:327`, `kepler_drift`          | `>` to `>=` | At zero final radius, division by `r` in `fd` and `gd` makes the resulting velocity nonfinite, so the following result-finiteness check still rejects the state. |
| `src/timescales.rs:137`, `min_crossing_time` | `+` to `*`  | `i * 1` equals `i`, adding only self-pairs whose finite velocities subtract to zero and fail the `w > 0` guard.                                                  |

Boundary checks in `tests/mutants_2_jacobi_timescales.rs` cover both float types:
exact crossing times in either body order, singleton and equal-velocity errors,
coincident moving bodies, nonfinite Kepler seeds in either time direction, and
underflowed radii. The existing `stumpff_zero_has_exact_limits` unit test checks
the removable singularity; its companion checks both signs of zero in both types.

Validation with cargo-mutants 27.1.0: a focused run selected exactly the four
location/operator changes above and ran the complete package test suite for each;
all four were reported MISSED, with zero timeouts and zero unviable mutations.
This is expected for equivalent mutations, not a claim that tests killed them.
The focused command used the requested package and file filters, `--no-shuffle`,
`-j 4`, `--jobserver-tasks 2`, and this additional `--re` filter:

```text
(src/jacobi.rs:(225:17|327:10): replace > with >=|src/jacobi.rs:250:29: replace \|\| with &&|src/timescales.rs:137:54: replace \+ with \*)
```

The requested unfiltered command discovered 399 mutations and was interrupted
for the session time budget after 44 completed outcomes (37 caught, 7 unviable,
zero missed, zero timeouts); no completed unfiltered sweep or repeat is claimed.
The new tests passed in both standard and no_std modes, each well below five
seconds (the entire integration test binary finished in at most 0.06 seconds).
The full project gate passed formatting, Clippy, standard and no_std tests,
documentation, microcontroller builds, C, Go (including race tests and cross
builds), wasm, Python, Perl, MATLAB/Octave, Excel, and XLL build/lint checks.
It could not finish the final Wine harness: wineserver cannot create its server
directory under read-only `/run/user/1000/wine`. The repository helper already
supplies a temporary `XDG_RUNTIME_DIR`; redirecting the outer runtime directory
did not resolve the failure. No gate checks were skipped or changed, and no
`GATE GREEN` result is claimed. Staticcheck's earlier cache permission failure
was resolved by directing `XDG_CACHE_HOME` under `target/` while preserving the
existing Go build cache.
