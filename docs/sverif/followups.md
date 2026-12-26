KEY_TAIL: SVERIF-FIX-R5-1-CHANGEOVER-U-CLAMPED-GRAD
TITLE: Nbody SVERIF R5: zero std_dev of changeover _u forms below the ramp
SIZE: m
DEPENDS_ON: none
TEXT: Finding F9 (grade C), D2.24 and D3.27. changeover_weight_u, changeover_weight_derivative_u and the two _propagate forms use the polynomial gradient (30 y^2 / width) for r just below r_crit / 10, where the weight and the plain derivative are clamped to 0; the std_dev is not 0 (for example 5e-13 in f64 at r = 0.09999 r_crit with std_dev 3e-4 of r). Clamp the gradient and the second derivative at both ends of the ramp as the plain functions do. Turn on r5::f9_changeover_u_gradient_below_ramp_start and remove the skip of the below-ramp points in r5::uncertain_points.
Files it may change: src/encounter_u.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given r = 0.9999, 0.99 and 0.5 times r_crit / 10 in f32 and f64 and nonzero std_devs, when tests/sverif.rs::r5::f9_changeover_u_gradient_below_ramp_start runs without ignore, then the std_dev of changeover_weight_u and changeover_weight_derivative_u is 0 and the derivative value is 0.
2. Given the fresh points of tests/sverif/generated/fresh_points_added.tsv for changeover_weight_u and changeover_weight_derivative_u, when r5::d2_24_d2_25_d2_26_uncertain_fresh_points_f64 and _f32 run without the skip, then they pass.
3. Given the unchanged fixtures, when the gate runs, then every replay passes with unchanged tolerances.

KEY_TAIL: SVERIF-FIX-R5-2-ADDED-SCOPE-COVERAGE
TITLE: Nbody SVERIF R5: check the added functions that recheck 4 left SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (grade B), the statements D1.20, D2.21, D3.23-D3.25, D3.28, D3.30, D3.31, D4.23-D4.26, D5.15, D6.8, D6.9 and D7.10 of the section "Scope added since 2026-12-08". Add the hybrid_c99 and hybrid_dll98 oracle trajectories and edge tests, the coincident-body, n = 0 and n = 1 cases of the tiled and tree forces, the _u and _propagate edge cases of the Henon and changeover forms, the theta ordering of the tree error, and the binding and documentation inventory of the 23 functions. Report a defect as a test with an ignore that names its finding; change no library code.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points_added.tsv, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given hybrid_c99 and hybrid_dll98 with bodies farther apart than every r_crit, when the new tests in tests/sverif.rs run, then the state equals the mpmath trajectory of the named base integrator within the stated bound, in f32 and f64.
2. Given coincident bodies, n = 0 and n = 1, when the tiled and tree tests run, then each case gives the Result that docs/sverif/dod.md D3.23 and D3.24 state.
3. Given the _u and _propagate forms at subnormal and largest finite inputs, when the new edge tests run, then each gives an UncertainError or a finite value, never Ok with NaN.
4. Given docs/sverif/report.md, when it is read, then D1.20, D2.21, D3.23-D3.25, D3.28, D3.30, D3.31, D4.23-D4.26, D5.15, D6.8, D6.9 and D7.10 each have yes or no with evidence, or SKIPPED with a reason.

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
Files it may change: capi/src/lib.rs (doc comments), capi/include/ricemath_nbody.h (generated), matlab/generated/ (generated), python/pyrmathnbody/__init__.pyi, wasm/js/nbody.d.ts, go/*.go (comments), tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding declaration, when tests/sverif.rs::documentation_audit_binding_declarations_are_mapped runs, then it asserts units, domain, f32 rule and errors.
2. Given the changed comments, when the gate runs, then the generated files are current and no code line is changed.
