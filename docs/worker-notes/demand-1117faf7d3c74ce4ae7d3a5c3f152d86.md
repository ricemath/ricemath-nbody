Implement Wisdom-Holman Jacobi splitting within the named file set.
First add and run a failing Rust test; generate independent high-precision data.
Validate two-body equivalence, reversibility, energy behavior and input errors.
Run the focused Rust tests and project gate; retain generated provenance.
Failing two-body test confirmed missing API; implemented allocation-free splitting with existing maps and Kepler drift.
Added independent O/X generator, both precision replays, error cases and energy/reversal properties; generating data next.
Focused tests now exercise both generated precisions, all error rows, two-body equivalence and energy/reversal; checking lint and full gate.
Fixed f32 overflow test setup to use finite type-specific masses; all three focused tests pass in 0.25 seconds. Generator lint is clean.
Full project gate reached GATE GREEN, including no_std and microcontroller build. Added f32 and zero-step/validation edge tests; final generator replay pending.
Five focused tests pass (0.21 s), including f32 Kepler/reversal and preservation on zero steps or invalid scratch. Final source/data regeneration is running.
Final gate again reached GATE GREEN with all five tests. Non-test additions total 299 lines; final regeneration completed f64 and is processing f32.
Completed: final generator recreated both data files; all 70 generated cases and five focused tests pass (0.18 s). Final full gate ends GATE GREEN; no work remains.
