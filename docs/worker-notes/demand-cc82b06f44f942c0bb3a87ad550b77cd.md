Implement the three center-of-mass inertia diagnostics in invariants.
Start with a failing Rust integration test, then generate independent oracle data.
Keep changes within the named task files and verify the focused test and project gate.
Confirmed the failing test reports all three missing APIs; using N9 sums and a second centered pass, with independent pair-form oracle validation.
Implemented the public APIs and documented their operation order; oracle generator now checks centered O against independent pair-form S and computes N13 tolerances.
Focused tests pass for both types, all error rows, tensor trace, exact shifts, and the straight-line derivative; generator O/S checks pass. Running lint and the full gate next.
Gate reached clippy; fixed test-only lint findings and added explicit validation-order checks, including zero mass with invalid vectors. Re-running the gate.
Ruff is clean; split tensor property checks into a helper to meet the cognitive-complexity lint without exceptions. Full gate is running again.
Full standard-mode tests and all 42 doctests pass; each generated file has 63 rows (23 errors). Remaining gate steps cover report consistency, no_std tests and documentation.
Complete: tools/gate.sh ended GATE GREEN, including all standard/no_std tests, doctests, documentation, and the microcontroller build. All three functions, generated data, independent oracle routes, properties, and spec are finished.
