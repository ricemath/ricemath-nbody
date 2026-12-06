4 previously uncaught; 0 killed by this row; 4 equivalent.

The locations refer to the unchanged production source. These four mutations were
already classified as equivalent in `1-jacobi-encounter.md`; this row checks their
boundary behavior explicitly rather than claiming that equivalent mutations can
be killed. No production code or generated reference values change.

| Location | Mutation | Reason |
|---|---|---|
| `src/jacobi.rs:225`, `stumpff` | `>` to `>=` | Both signed zeros take the preceding `abs(z) < 0.1` series branch, so the changed comparison cannot distinguish them. |
| `src/jacobi.rs:250`, `universal_anomaly` | `||` to `&&` | A nonfinite delta makes the updated chi nonfinite, while a nonfinite iterate propagates through the Stumpff and residual arithmetic to a nonfinite delta, so both guards reject with the same convergence error. |
| `src/jacobi.rs:327`, `kepler_drift` | `>` to `>=` | At zero final radius, division by `r` in `fd` and `gd` makes the resulting velocity nonfinite, so the following result-finiteness check still rejects the state. |
| `src/timescales.rs:137`, `min_crossing_time` | `+` to `*` | `i * 1` equals `i`, adding only self-pairs whose finite velocities subtract to zero and fail the `w > 0` guard. |

Boundary checks in `tests/mutants_2_jacobi_timescales.rs` cover both float types:
exact crossing times in either body order, singleton and equal-velocity errors,
coincident moving bodies, nonfinite Kepler seeds in either time direction, and
underflowed radii. The existing `stumpff_zero_has_exact_limits` unit test checks
the removable singularity; its companion checks both signs of zero in both types.

Validation results will be recorded after the mutation runs and project gate.
