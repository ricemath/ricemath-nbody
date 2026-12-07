KEY_TAIL: SVERIF-FIX-R3-1-KEPLER-F32-RETURN-STEP
TITLE: Nbody SVERIF R3: fix the f32 kepler_drift NoValue on a signed return step
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5, D2.11 and D3.17. For the fresh f32 row with gm 0.8999999761581421 and dt 4, the forward kepler_drift step meets its bound, but the return step with -dt gives Err(NoValue). Find the cause in the universal-variable solver (iteration bound, start value or f32 rounding) and fix it in the implementation without changing tolerances or fixtures. Turn on fresh_kepler_drift_has_no_library_errors in tests/sverif.rs.
Files it may change: src/jacobi.rs, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh f32 and f64 kepler_drift rows, when tests/sverif.rs::fresh_kepler_drift_has_no_library_errors runs without ignore, then no forward or return step gives an error.
2. Given each fresh row, when tests/sverif.rs::fresh_integrators_f32 and fresh_integrators_f64 run, then the return step brings the position back within the existing round-trip bound.
3. Given the unchanged kepler_drift fixtures, when the gate runs, then tests/kepler_drift.rs and the binding replays pass with unchanged tolerances.

KEY_TAIL: SVERIF-FIX-R3-2-CORE-BOUNDARY-MATRIX
TITLE: Nbody SVERIF R3: close the D3 boundary and error matrix
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D3.1-D3.4, D3.6-D3.16 and D3.18-D3.20. Write table-driven both-type tests that replace each argument with each nonfinite value, signed zero, subnormal and largest finite value, and check workspace lengths, validation order and outputs on failure. Name the exact error variant for each case. Report an implementation failure with a finding-specific ignored test; do not fix it.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec function and each of its float arguments, when tests/sverif.rs replaces the argument with NaN, +inf and -inf in f32 and f64, then the documented error variant is returned and outputs are unchanged.
2. Given wrong slice lengths n-1 and n+1 for each output and scratch argument, when the functions run, then InvalidInput is returned before any mutation.
3. Given the domain endpoints of D3.10-D3.16 and D3.18-D3.20, when the tests/sverif.rs matrix runs in both types, then each outcome matches the spec, and docs/sverif/report.md maps each statement to its test.

KEY_TAIL: SVERIF-FIX-R3-3-CORE-PROPERTIES
TITLE: Nbody SVERIF R3: prove the remaining D4 properties in both types
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D4.1-D4.11, D4.13-D4.15, D4.17, D4.18 and D4.20. Add both-type property tests with scale-based bounds for softening and non-power-of-two scaling, invariants, reversibility and convergence ratios, Jacobi center-of-mass and reduced mass, encounter exchange, a tighter f32 changeover derivative, f32 tangency and one-zero-mass merger, inertia tensor symmetry and trace, Wisdom-Holman two-body equivalence, compensation improvement and vector/stage symmetry.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed D4 statement, when tests/sverif.rs runs in f32 and f64, then the stated property holds within a bound justified against its spec.
2. Given a property that fails, when the test runs, then it is a finding-specific ignored test and docs/sverif/report.md names the finding.
3. Given the evidence map in docs/sverif/report.md, when it is read, then each listed D4 statement names its test or the exact remaining gap.

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-FRESH-REPLAY
TITLE: Nbody SVERIF R3: replay fresh points through every binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D5.2, D5.3, D5.12 and D5.14. Replay tests/sverif/generated/fresh_points.tsv through C, cgo, wasm and ctypes; check promised bit equality with the core and pure Go numeric bounds. Enumerate the C null, overlap and status cases per function and map each public supporting item to a probe. Report defects without changing library code.
Files it may change: capi/tests/replay_later.rs, go/cgo/nbodycgo_data_test.go, wasm/tests/replay.mjs, python/tests/test_sverif.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when the binding replay tests in the named files run, then all 35 families in both types meet their bound, and bit-equal wrappers match core bits.
2. Given each C function, when capi/tests/replay_later.rs passes a null or overlapping pointer, then the documented status is returned.
3. Given the public supporting items of every binding, when docs/sverif/report.md is read, then each item names an executable probe.

KEY_TAIL: SVERIF-FIX-R3-5-DOCUMENTATION-FIELDS
TITLE: Nbody SVERIF R3: add the missing per-item documentation fields
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D6.1-D6.5 (follow-ups FU-DOC-1, FU-DOC-2, FU-DOC-4 of the R2-6 audit in docs/sverif/report.md). Add per-item units, domain and f32 notes to the 43 core public functions; add an Errors or cannot-fail statement and an output-on-failure statement to kick, drift, add, sub, scale, dot, cross and norm; map binding declaration docs item by item. Write no citation locator that was not read (D6.6, D1.15 stay SKIPPED while texts are unavailable). Extend documentation_audit_core_items_are_inventoried so that it asserts the fields.
Files it may change: src/*.rs (doc comments only), tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 43 core public functions, when tests/sverif.rs::documentation_audit_core_items_are_inventoried runs, then it asserts units, domain, f32 rule and errors for each item.
2. Given the eight stage and vector helpers, when their docs are read, then each states whether it can fail and what it leaves in its output.
3. Given the changed doc comments, when the gate runs, then all doctests pass and no code line outside doc comments is changed.

KEY_TAIL: SVERIF-FIX-R3-6-ORACLE-TOLERANCE-MAP
TITLE: Nbody SVERIF R3: map O/S agreement, tolerances and route X per spec
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D2.17 and D7.2-D7.4 (follow-up FU-DOC-3). Compare route O of tools/oracle/formulas.py with the fresh generator for all 35 families, and write one reproducible command per tolerance, index and scale-zero claim. Map route X applicability per spec. Use only permitted oracle packages; type no reference digit.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh inputs of all 35 families, when the O and S routes are compared, then their disagreement is at most 1e-30 scale and docs/sverif/report.md records the command and maximum.
2. Given each tolerance constant in tests/sverif.rs, when docs/sverif/report.md is read, then it names the spec bound, the index and the scale-zero handling.
3. Given each spec, when the route X map in docs/sverif/report.md is read, then X is applied with its bound or marked not applicable with a reason.
