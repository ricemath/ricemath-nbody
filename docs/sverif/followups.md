KEY_TAIL: SVERIF-FIX-R2-1-ROOT-EXPORTS
TITLE: Nbody SVERIF R2: export the 16 later functions at the Rust root
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4, D1.12. Add the 16 missing re-exports listed in docs/sverif/report.md and turn on root_exports_every_spec_function in tests/sverif.rs. Preserve module paths and implementations.
Files it may change: src/lib.rs, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 35 spec functions, when tests/sverif.rs::root_exports_every_spec_function runs without ignore, then no promised root export is missing.
2. Given each of the 16 later functions, when typed root calls compile in tests/sverif.rs for f32 and f64, then they have the existing module signatures.
3. Given the unchanged numerical implementations, when the gate runs, then existing module and binding tests pass without changed fixtures or tolerances.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-CLOSED-FORMS
TITLE: Nbody SVERIF R2: finish fresh points for closed forms and coordinates
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D2.2, D2.5-D2.10 and D2.15. Generate and replay fresh both-type points for to_center_of_mass_frame, to_jacobi, from_jacobi, closest_pair, linear_closest_approach, virial_ratio, changeover_weight, changeover_weight_derivative, mutual_hill_radius, linear_collision_time, merge_pair, moment_of_inertia, moment_of_inertia_rate, inertia_tensor, pair_semi_major_axis, pair_eccentricity and min_pair_period. Use existing independent oracle routes; never type reference digits. Turn on fresh_points_cover_every_spec_function only when its remaining integrator families also exist; otherwise keep its F3 reason. It must not be deleted or narrowed.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given new inputs outside existing fixture systems, when the generator runs with permitted oracle packages, then each listed function has type-rounded f32/f64 inputs and independent 60-digit expected values.
2. Given these rows, when tests/sverif.rs fresh_points_f64 and fresh_points_f32 run, then every listed family is dispatched and meets its spec bound, including exact indices and Option outcomes.
3. Given independent O/S and applicable X routes, when they check the generated inputs, then their required bounds hold and inapplicable X routes are explicit.
4. Given clamps, test particles, central mass and boundary trajectories, when generated edge cases replay, then valid and invalid outcomes agree with the documented domain without modifying implementation or loosening tolerances.

KEY_TAIL: SVERIF-FIX-R2-3-FRESH-INTEGRATORS
TITLE: Nbody SVERIF R2: finish fresh integrator and stage verification
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D2.3-D2.4, D2.11-D2.14, D2.16-D2.17. Generate and replay fresh leapfrog_kdk, leapfrog_dkd, yoshida4, triple_jump6, triple_jump8, kepler_drift, wisdom_holman, leapfrog_kdk_compensated, suzuki4 and suzuki6 maps. Add both-type vector/stage arithmetic-order probes. Turn on fresh_points_cover_every_spec_function when all 35 spec families exist; otherwise retain the unchanged F3 ignore reason and name the missing closed-form families. Use existing independent generator modules; report implementation failures without fixing them.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given newly drawn regular systems and both precisions, when signed one-step and multi-step maps replay in tests/sverif.rs, then all ten listed integrators meet independent O bounds.
2. Given original-scope O/S maps and applicable coarse X trajectories, when the generator compares them, then O/S disagreement is at most 1e-30 scale and X is treated as a trajectory check.
3. Given elliptic/parabolic/hyperbolic states and persistent corrections, when fresh integrator rows replay, then the spec regime and correction behavior is observable in tests/sverif.rs.
4. Given both-type vector and stage inputs, when algebraic and arithmetic-order probes run in tests/sverif.rs, then all eight helpers obey the documented order and signed round trips.

KEY_TAIL: SVERIF-FIX-R2-4-CORE-COVERAGE
TITLE: Nbody SVERIF R2: complete the core boundary and property evidence map
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, the remaining SKIPPED D3 and D4 statements, plus D7.2-D7.4. Reuse passing tests before adding narrowly missing both-type assertions; record exact requirement-to-test mappings in the report. Prioritize the explicit f32 exclusions in gravity, Jacobi, changeover derivatives and collision/merger properties. No ignored test is turned on by this row; the F3 fresh inventory probe belongs to the fresh-point rows. Report any newly discovered failure with a finding-specific ignored regression rather than changing implementation.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every remaining D3/D4 statement, when existing executable evidence is mapped, then tests/sverif.rs or a named existing Rust test proves each required case/type or the report identifies the precise remaining gap.
2. Given the explicit missing f32 properties, when tests/sverif.rs runs, then scale-based gravity/Jacobi/changeover/collision assertions pass or reproduce an identified implementation defect.
3. Given boundary, validation-order and mutation guarantees, when targeted cases run in tests/sverif.rs, then expected variants/fields and unchanged outputs are asserted instead of accepting any result.
4. Given numerical assertions and X applicability, when the evidence map is reviewed, then each bound, exact index and scale-zero case is justified against its spec and missing coverage is retained.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-EVIDENCE
TITLE: Nbody SVERIF R2: prove remaining fresh binding replay and public contracts
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D5.2-D5.3, D5.12 and D5.14. Preserve the closed F1/F2 data replay. Add fresh-row binding replay and contract-specific bits/errors; enumerate rather than infer pointer/status/supporting-item coverage. Group checks by C, cgo, wasm and ctypes, with pure Go numeric bounds. No existing ignored SVERIF probe is turned on by this binding row. Report implementation defects without changing library code.
Files it may change: capi/tests/replay_later.rs, go/cgo/nbodycgo_data_test.go, wasm/tests/replay.mjs, python/tests/test_sverif.py, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given available generated fresh points, when the named binding replay tests run, then each present family is checked against its independent bound and uncovered families remain explicit.
2. Given wrappers promising Rust bit equality, when valid both-type calls are compared in the named binding test files, then outputs match core bits; pure Go uses the spec numeric bounds.
3. Given invalid input and undefined-value rows, when binding probes run, then variants, fields and result shapes match the core contracts.
4. Given C pointer checks and public supporting items, when probes are inventoried in docs/sverif/report.md, then each requirement names executable evidence or a precise unresolved case.

KEY_TAIL: SVERIF-FIX-R2-6-DOCUMENTATION-AUDIT
TITLE: Nbody SVERIF R2: audit public documentation and source evidence
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3, D1.15, D6.1-D6.6, D7.1-D7.4. Map actual public items to unit/domain/f32/error/example/citation evidence rather than relying on section headings. No ignored numerical test is turned on by this audit. Use only provenance-approved available sources; leave unavailable texts SKIPPED. Read no denied source, fabricate no locator, and change no task plan. Record needed documentation corrections as follow-ups instead of silently rewriting protected files.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the core and binding inventories, when each public item's documentation is audited, then the report names units, domain, f32 rule, errors/mutation, example and citation evidence or the exact missing field.
2. Given available source texts and PROVENANCE.md, when citation claims are checked, then read status and locators are truthful; missing upstream inventories remain explicitly SKIPPED.
3. Given existing doctests and binding examples, when the gate runs, then their results are recorded without treating a successful example as proof for undocumented public items.
4. Given generator routes, when evidence is mapped, then independent/tolerance claims each have a reproducible command or remain unresolved.

## Follow-ups from R2-6 documentation audit

Protected files (`src/*.rs`, bindings, specs, PROVENANCE.md) are not edited by this row. Needed corrections:

- FU-DOC-1: add per-item units and domain text, checked by a test, to the 43 core public functions in `src/`. Currently only crate-level text states units.
- FU-DOC-2: add an `# Errors` or "cannot fail" statement and an output-on-failure (mutation) statement to `kick`, `drift`, `add`, `sub`, `scale`, `dot`, `cross`, `norm`. Add a per-item f32 note to the 42 items whose block lacks the word `f32`.
- FU-DOC-3: add a per-spec map of route X applicability, tolerance index and scale-zero cases, with one reproducible command per claim.
- FU-DOC-4: map binding declaration docs (C header, cgo, wasm, ctypes, Go) to units, domain, errors and example, item by item.
- FU-DOC-5: if a paper locator is ever cited, read the paper first and add a PROVENANCE.md row; until then write no locator.

- R2-4 R2 report updated
