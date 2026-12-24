KEY_TAIL: SVERIF-FIX-R4-1-INVARIANT-OVERFLOW
TITLE: Nbody SVERIF R4: report NoValue when an invariant overflows
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6, D3.2 and D3.6. moment_of_inertia, inertia_tensor, moment_of_inertia_rate, angular_momentum, center_of_mass and to_center_of_mass_frame return Ok with an infinite value at the largest finite input; return NoValue and write nothing. Turn on boundary_matrix::f6_invariants_overflow_returns_ok_infinite. If a binding or fixture generator applies the same rule, report it.
Files it may change: src/invariants.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:

1. Given one input at the largest finite value in f32 and f64, when tests/sverif.rs::boundary_matrix::f6_invariants_overflow_returns_ok_infinite runs without ignore, then each listed function gives NoValue or a finite value.
2. Given the unchanged fixtures, when the gate runs, then every replay passes with unchanged tolerances.

KEY_TAIL: SVERIF-FIX-R4-2-INTEGRATOR-OVERFLOW
TITLE: Nbody SVERIF R4: report integrator arithmetic overflow as NoValue
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7, D3.6, D3.8 and D3.21. The seven fixed-step integrators and leapfrog_kdk_compensated with dt = +-MAX report InvalidInput for pos after they wrote the state; an arithmetic overflow of valid input is NoValue. A partial write on an integration error is documented and may stay. Turn on boundary_matrix::f7_integrator_overflow_reports_invalid_input_after_write.
Files it may change: src/leapfrog.rs, src/composition.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:

1. Given dt = +-MAX in f32 and f64, when tests/sverif.rs::boundary_matrix::f7_integrator_overflow_reports_invalid_input_after_write runs without ignore, then each integrator gives NoValue.
2. Given nonfinite or wrong-length input, when tests/sverif.rs::boundary_matrix runs, then InvalidInput and the checked order are unchanged.

KEY_TAIL: SVERIF-FIX-R4-3-TANGENT-CONTACT
TITLE: Nbody SVERIF R4: find tangent contact in linear_collision_time
SIZE: m
DEPENDS_ON: none
TEXT: Findings F8 (D3.15) and F3 (D4.14). linear_collision_time gives None for a tangent path whose minimum distance equals radius_sum, also when the start distance is not representable. Fix the discriminant without a fixture or tolerance change. Turn on boundary_matrix::f8_tangent_contact_is_a_collision and r3::f3_d4_14_tangent_contact_with_rounded_distance.
Files it may change: src/encounter.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:

1. Given the two tangent paths, when the two tests of tests/sverif.rs run without ignore, then each returns the contact time.
2. Given a just-missing path and the collision fixtures, when the gate runs, then the miss stays None and every replay passes with unchanged tolerances.

KEY_TAIL: SVERIF-FIX-R4-4-CORE-COVERAGE
TITLE: Nbody SVERIF R4: close the core, order and tolerance coverage gaps
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D2.17 (route S for wisdom_holman), D3.7, D3.8, D3.9, D4.8, D4.9 and D7.2-D7.4. The report names the exact gap of each. The ignored test r3::f3_d4_8_triple_jump8_f32_order_ratio fails by f32 rounding, and D4.9 names a circular orbit where the energy error falls faster than the window: if a statement cannot hold as written, record the measurement and ask the owner; do not change docs/sverif/dod.md.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:

1. Given wisdom_holman, when `python3 -I tools/sverif/fresh_points.py --compare-os` runs, then all 35 families are compared within 1e-30 scale.
2. Given D3.7-D3.9 and D7.2-D7.4, when docs/sverif/report.md is read, then each names an executable probe or the exact reason it stays SKIPPED.
3. Given D4.8 and D4.9, when tests/sverif.rs runs, then each is proved in f32 and f64 or the report quotes the measurement and the owner question.

KEY_TAIL: SVERIF-FIX-R4-5-BINDING-COVERAGE
TITLE: Nbody SVERIF R4: finish binding replay and error coverage
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D5.2, D5.3, D5.12, D5.13 and D5.14. Replay the 32 families of FRESH_UNCOVERED through C and all families through cgo; enumerate C null, overlap and status cases per function; show that the fresh replay and error checks run through pyo3; map each public supporting item to a probe. Report defects without a change of library code.
Files it may change: capi/tests/replay_later.rs, go/cgo/nbodycgo_data_test.go, python/tests/test_sverif.py, wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:

1. Given the fresh table, when the C and cgo tests run, then all 35 families in both types meet their bound.
2. Given each C function, when capi/tests/replay_later.rs passes null or overlapping pointers, then the documented status is returned.
3. Given the installed pyo3 module, when python/tests/test_sverif.py runs, then it asserts the backend and replays all families.
4. Given the public supporting items, when docs/sverif/report.md is read, then each names an executable probe.

KEY_TAIL: SVERIF-FIX-R4-6-BINDING-DOCS
TITLE: Nbody SVERIF R4: document units, domain and errors of binding items
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D6.1-D6.5. The C header comments are name labels, and the Python, wasm and Go declarations are not mapped for units, domain, f32 rule, errors and examples. Add the fields at their source (the C header is generated: change its source and rerun the generator). Write no citation locator that was not read; D6.6 and D1.15 stay SKIPPED.
Files it may change: capi/src/lib.rs (doc comments), capi/include/ricemath_nbody.h (generated), matlab/generated/ (generated), python/pyrmathnbody/**init**.pyi, wasm/js/nbody.d.ts, go/*.go (comments), tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:

1. Given each binding declaration, when tests/sverif.rs::documentation_audit_binding_declarations_are_mapped runs, then it asserts units, domain, f32 rule and errors.
2. Given the changed comments, when the gate runs, then the generated files are current and no code line is changed.
