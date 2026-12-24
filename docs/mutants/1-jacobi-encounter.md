32 previously uncaught; 28 killed by this row; 4 equivalent.

Locations below refer to the unchanged production source. Regression tests are in
`tests/mutants_1_jacobi_encounter.rs`, `gravity::tests`, and `jacobi::mutation_tests`.
No production behavior or generated reference data was changed.

| Location                          | Mutation   | Code fact / regression                                                                                                            |
| --------------------------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------- |
| encounter:135                     | `<` → `<=` | Clamping changes negative zero to positive zero at the lower time limit.                                                          |
| encounter:138                     | `>` → `>=` | At a zero interval, clamping changes a negative-zero time to positive zero.                                                       |
| encounter:142 (first comparison)  | `>` → `<`  | A distant interior near miss needs the cancellation-free perpendicular distance.                                                  |
| encounter:142 (second comparison) | `<` → `>`  | A distant interior near miss needs the cancellation-free perpendicular distance.                                                  |
| encounter:149                     | `&&` → `   |                                                                                                                                   | `      | A finite time cannot make an overflowing distance valid.                                                                                            |
| encounter:201                     | `<` → `<=` | Zero-radius point contact is valid.                                                                                               |
| encounter:201                     | `<` → `==` | A negative radius must identify `radius_sum` as invalid.                                                                          |
| encounter:205                     | `<` → `<=` | Initial contact is valid even for a zero interval.                                                                                |
| encounter:205                     | `<` → `==` | A negative interval must identify `dt` as invalid.                                                                                |
| encounter:221                     | `<` → `<=` | Exact tangency in a 3-4-5 triangle has zero discriminant and still collides.                                                      |
| encounter:323                     | `<` → `<=` | Zero radius is valid and has zero weight.                                                                                         |
| encounter:364                     | `<` → `<=` | Zero radius is valid and has zero derivative.                                                                                     |
| gravity:26                        | `>` → `>=` | The private squared-distance helper must reject zero before taking a reciprocal.                                                  |
| jacobi:215                        | `<` → `<=` | At the threshold, sine/cosine reconstruction must preserve the libm result bits.                                                  |
| jacobi:225                        | `>` → `>=` | Equivalent: zero is always handled by the preceding `abs(z) < 0.1` series branch.                                                 |
| jacobi:236                        | `>` → `>=` | The exact parabolic root chi=20000 needs all 50 updates with the specified seed.                                                  |
| jacobi:239 (first product)        | `*` → `+`  | The scaled hyperbolic case converges with the specified seed, while the additive seed overflows the hyperbolic functions.         |
| jacobi:239 (division)             | `/` → `*`  | A wide hyperbolic orbit requires division by its large initial radius.                                                            |
| jacobi:247 (subtraction)          | `-` → `+`  | Outgoing radial hyperbolic motion must preserve its exact initial energy and angular momentum.                                    |
| jacobi:247 (inner product)        | `*` → `+`  | Outgoing radial hyperbolic motion must preserve its exact initial energy and angular momentum.                                    |
| jacobi:247 (inner product)        | `*` → `/`  | Outgoing radial hyperbolic motion must preserve its exact initial energy and angular momentum.                                    |
| jacobi:250                        | `          |                                                                                                                                   | `→`&&` | Equivalent: nonfinite delta makes the updated chi nonfinite, and a nonfinite iterate produces nonfinite delta, so both predicates reject the solve. |
| jacobi:327 (comparison)           | `>` → `>=` | Equivalent: a zero final radius makes the velocity nonfinite through division by r, so the remaining finiteness check rejects it. |
| jacobi:327 (first conjunction)    | `&&` → `   |                                                                                                                                   | `      | Finite position components can still have an overflowing norm, which must be rejected.                                                              |
| jacobi:327 (second conjunction)   | `&&` → `   |                                                                                                                                   | `      | Finite output components do not remove the requirement for a finite final radius.                                                                   |
| jacobi:406                        | `          |                                                                                                                                   | `→`&&` | Either zero duration or zero steps must leave Jacobi scratch storage untouched.                                                                     |
| timescales:82                     | `>` → `>=` | Coincident massless particles must be skipped before evaluating their undefined time.                                             |
| timescales:137                    | `+` → `*`  | Equivalent: `skip(i)` adds only the self-pair, whose squared relative speed is zero and is skipped.                               |
| timescales:140                    | `>` → `>=` | A stationary coincident pair must not hide a finite crossing time from a third body.                                              |
| timescales:264                    | `>` → `>=` | Zero potential must retain its specific error value instead of dividing by zero.                                                  |
| timescales:344                    | `>` → `>=` | A parabolic-only system must retain the error saying there is no bound pair.                                                      |
| timescales:369                    | `>` → `>=` | A nonzero separation can have a squared norm that underflows and must retain its radius error.                                    |

Observed production issue (left unchanged): `linear_collision_time` for relative
position `[2, 1, 0]`, velocity `[-1, 0, 0]`, radius 1 and duration 2 returns `None`
although the exact path is tangent at time 2; rounding `sqrt(5)` before forming
`c = (d - radius) * (d + radius)` makes the computed discriminant negative.
The regression uses exact 3-4-5 geometry instead.

Validation: cargo-mutants 27.1.0 selected exactly the 32 reported location/operator
changes and ran `--lib --test mutants_1_jacobi_encounter`: 28 caught, four missed
(the equivalents above), zero timeouts and zero unviable mutations.
The requested unfiltered sweep discovered 627 mutations; it was interrupted after
24 outcomes because repeated full-suite builds exceeded the session budget, so
this report does not claim a completed unfiltered sweep.
`tools/gate.sh` exited zero with its final line `GATE GREEN`, including std,
no_std, clippy, C checks and Go checks; writable caches were placed under `target/`.
