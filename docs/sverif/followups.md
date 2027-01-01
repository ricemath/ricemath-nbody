# Repair ledger for the open independent-check findings

This ledger supersedes the old work proposals below. F9 is **repaired**. F3 is **remaining**: the table distinguishes completed evidence from work that still requires implementation. A reason here is not a claim that a coverage gap passed. No new grade is assigned.

The F9 test failed before the production repair in eight cases; after repair it passes. The new extreme-input regression also failed before the conversion checks. `propagated_uncertainty_that_does_not_fit_f32_is_unavailable` and `overflowed_variance_is_not_silently_zero` specifically guard representability and NaN-variance handling. The old Monte Carlo corner assertion was corrected to test the documented first-order Jacobian, retain the warning, and demonstrate that nonlinear samples crossing the seam still vary.

| Statement | Status | Proof or precise remaining reason |
|---|---|---|
| D1.15 | remaining | Unavailable source inventories cannot be classified from the checkout; the required honest SKIPPED statement remains. No upstream completeness claim is made. |
| D2.17 | repaired | `python3 -I tools/sverif/fresh_points.py --compare-os` now compares all 35 families. Wisdom-Holman route S uses a dense Jacobi matrix and inverse, directed full force sums and eccentric-anomaly Kepler motion, sharing no universal-variable drift or transform code with O. Maximum normalized difference is 1.939e-29, below the limit 1. |
| D3.7 | remaining | The existing competing-NaN matrix passes; mixed length/domain/nonfinite competing faults remain unenumerated. That requires additional tests in this repository. |
| D3.8 | remaining | Overflow rejection probes pass, but the documented failure-state guarantees of every mutating routine have not been mapped to assertions. This remains repository work. |
| D3.9 | remaining | Zero-step probes pass, including the compensated zero-step test r3::d4_6_compensated_reversal_and_zero_steps_both_types. A u32::MAX loop without an early return exceeds the test-time limit; no such run was added. |
| D4.8 | remaining | The ignored f32 triple_jump8 probe still fails: ratio 64.35172053743437 at n=16, outside [128,512]. It remains ignored with its finding-specific reason. A truncation-dominated independent example is still needed; no bound was widened. |
| D4.9 | remaining | The existing eccentric-orbit energy-window test passes. Circular-orbit energy error may converge faster than the nominal method order, so a two-sided order-ratio claim needs a suitable nondegenerate example and a rounding analysis. |
| D4.14 | repaired | Already repaired: `r3::f3_d4_14_tangent_contact_with_rounded_distance` and `r3::f3_d4_14_touching_and_near_miss_paths_both_types` pass without ignore. |
| D5.2 | remaining | Existing C error tests do not enumerate every pointer argument of every export; a per-export null/overlap/status matrix remains repository work. |
| D5.3 | remaining | As D5.2: full per-export pointer/length/output enumeration remains unimplemented, rather than inferred from shared helpers. |
| D5.12 | remaining | C fresh replay still explicitly lists 32 uncovered families; cgo has no complete independent fresh replay. Existing fixture/parity tests cannot establish the requested fresh-family claim. |
| D5.13 | remaining | The Python test does not assert which backend is installed. A backend assertion and a fresh replay through the installed pyo3 wheel are still needed. |
| D5.14 | remaining | An item-to-executable-probe map for all supporting binding declarations is still missing; numerical replay alone does not establish supporting-item coverage. |
| D6.1 | remaining | Core documentation audit passes. Per-declaration documentation fields on the C, Python and wasm surfaces remain incomplete; generated header changes must go through their generator. |
| D6.2 | remaining | Core units are checked. Binding output-unit mapping remains repository work; no blanket units claim is made. |
| D6.3 | remaining | Core f32 behavior is documented. Binding declarations still need an exhaustive mapping of the f32 range and rounding rules. |
| D6.4 | remaining | Existing examples cover selected calls. A public-item-to-example map remains missing for the binding surfaces. |
| D6.5 | remaining | Core error documentation is checked. Binding declarations still need their per-item errors and output-mutation contracts. |
| D6.6 | remaining | The cited paper texts and verified locators are unavailable locally. No citation locator can be supplied honestly from memory; source acquisition and reading are outside this offline repair. |
| D7.2 | remaining | The fresh replay has a tolerance map, but fixture/property/binding assertion constants still need an exhaustive audit against their specs. |
| D7.3 | remaining | The 34-family O/S check passes independently of the crate. That does not audit how every generator selected k; that separate audit remains repository work. |
| D7.4 | remaining | Not every promised O/P route is mapped to a both-type assertion; the unresolved order and binding gaps are listed separately rather than treated as proved. |
| D1.20 | repaired | `split_and_units::d1_20_d2_21_hybrid_independent_split_map_both_types` calls both hybrid integrators for positive, negative, zero dt and zero steps in both types. Existing tests/hybrid.rs covers the encounter trajectory. |
| D2.21 | repaired | `split_and_units::d1_20_d2_21_hybrid_independent_split_map_both_types` replays `tests/sverif/generated/hybrid_split.tsv`, generated at 60 digits by `tools/oracle/gen_hybrid_split.py`. The reference is the democratic-heliocentric kick / central-momentum drift / Kepler map, rather than an exact trajectory or Jacobi map. |
| D2.24 | repaired | `r5::f9_changeover_u_gradient_below_ramp_start` is enabled and passes for f32/f64, including both propagate forms; both uncertain fresh-point tests now include every below-ramp row. |
| D3.23 | repaired | `open_findings::d3_23_d3_24_field_limits_both_types` adds n=0/1, coincidences, smallest subnormal and MAX masses with zero/positive softening; existing r5 tiled-edge tests cover tile and shape errors. |
| D3.24 | repaired | `open_findings::d3_23_d3_24_field_limits_both_types` adds n=0/1 and coincident cases in both types; the existing r5 edge test covers theta and workspace errors. |
| D3.25 | remaining | tests/hybrid.rs checks selected argument errors and zero steps. Its matrix is not exhaustive in both types (Shells, workspace, extreme and competing inputs remain). |
| D3.27 | repaired | The F9 regression and `open_findings::d3_27_d3_28_changeover_extremes_both_types` pass. Clamped nominal gradients stay zero, seam warnings remain, and subnormal/MAX inputs give finite results or errors. |
| D3.28 | repaired | `open_findings::d3_28_d3_30_hill_and_henon_uncertainty_extremes_both_types` and the changeover extreme probe pass after rejecting overflow on conversion to f32. Tests include exact, subnormal and MAX standard deviations. |
| D3.30 | repaired | `open_findings::d3_28_d3_30_hill_and_henon_uncertainty_extremes_both_types` checks each Henon input at zero, negative, NaN, infinity, smallest subnormal and MAX. Invalid nominal inputs give Plain(InvalidInput); available fields are finite. |
| D3.31 | remaining | `split_and_units::d3_31_d4_26_henon_normalization_and_atomic_overflow_both_types` now checks zero-total/negative/nonfinite masses and overflow atomicity in both conversion directions. Per-component nonfinite position/velocity cases and all to_henon failure states still need enumeration. |
| D4.23 | remaining | Theta=0 exactness and finite nonzero-theta error bounds pass. Monotonic error for every theta is not guaranteed by a monopole approximation: cancellation and changing cell acceptance can alter the error. A justified system-specific statement remains needed. |
| D4.24 | remaining | Independent no-encounter split-map replay passes in both types (`split_and_units::d1_20_d2_21_hybrid_independent_split_map_both_types`). Existing tests/hybrid.rs covers encounter improvement and reversal. A separate explicit long-run central-energy probe remains. |
| D4.25 | repaired | `open_findings::d4_25_batch_monotonicity_and_derivative_both_types` checks range and monotonicity over 121 points and the 5e-3 derivative bound on the well-conditioned interior. Grid spacing 0.01 has second-order central-difference truncation; seams are covered separately. |
| D4.26 | repaired | `split_and_units::d3_31_d4_26_henon_normalization_and_atomic_overflow_both_types` checks both types: total mass 1, energy -1/4, virial length M²/(4|E|)=2 for M=4 and E=-2, G=L³/(M T²)=1, and caller-supplied G=2 in henon_units_hm86. The bound is 64 eps for the finite sum, square root and energy evaluation. |
| D5.15 | remaining | An exhaustive presence/deferred inventory of the added functions across every language surface remains unwritten; absence is not being classified as a numerical defect. |
| D6.8 | repaired | `python3 -I tools/bibliography.py --check` exits 0. This enforces the entry/method-section-or-missing-reason rule for the current public inventory. |
| D6.9 | remaining | The older core-item documentation audit does not exhaustively map all added functions; their per-item method/units/errors/f32 audit remains repository work. |
| D7.10 | remaining | Added functions have module tests, but a complete per-function both-type/error-case inventory is not yet established, especially for the hybrid forms. |

Continuation boundary: complete F3 by adding the remaining both-type boundary/property probes, C/cgo fresh replay and pointer matrices, binding documentation/backend assertions, and the tolerance/function inventories listed above. Read source texts before adding locators. Keep the existing order window and fixture tolerances unchanged. These are not closed by this repair.

Validation of this continuation: focused Rust integration tests (76 enabled SVERIF tests, five hybrid tests, four unit tests), clippy with warnings denied, formatting, bibliography and fixture-integrity checks. The original f32 order-ratio test remains ignored; no tolerance was relaxed. The full gate is reserved for the factory under the session instruction and has not been claimed green here.

## Retained type-check findings

**repaired**: the scalar arguments of `tools/oracle/gen_hybrid_split.py` and
`tools/sverif/split_routes.py` now declare the arithmetic operators they require
through a structural `Scalar` protocol. Matrix arguments declare the mpmath matrix
base type, imported only for type checking; the cross product also accepts lists.
Mpmath creates scalar arithmetic methods at runtime, so its public constructor
aliases cannot serve as static type declarations here. No arithmetic expression,
precision, reference row, tolerance or lint rule changed.

Proof: `pyright tools/oracle/gen_hybrid_split.py tools/sverif/split_routes.py`
reproduced all 23 operator/index errors before this repair and now reports zero
errors and warnings. The focused `ruff check --config tools/lint/ruff-baseline.toml`
for those files passes. `python3 -I tools/sverif/fresh_points.py --compare-os`
passes for all 35 families. The hybrid generator reproduces all ten stored data
rows, excluding its environment-version header. `cargo test --offline --locked
-j 2 --test sverif` passes 76 tests, with the previously documented D4.8 probe
still ignored. The complete gate is reserved for factory verification.


## Retained unused-import finding

**repaired**: `tools/sverif/split_routes.py` postpones annotation evaluation and
uses matrix types directly in annotations. This preserves the type-only import
while making its uses visible to Vulture. Scalar return annotations use the same
postponed form. Numerical expressions and stored reference data are unchanged.

Proof: `vulture tools/sverif/split_routes.py --min-confidence 90` reported unused
import `_matrix` before the repair and no longer reports that import afterward.
Its existing unused protocol-parameter reports remain outside this finding.
`pyright tools/oracle/gen_hybrid_split.py tools/sverif/split_routes.py` reports
zero errors and warnings; focused Ruff passes. The independent O/S comparison
passes all 35 families, and the SVERIF integration target passes 76 tests with
one previously documented ignored order-ratio probe. Full-gate validation remains
reserved for the factory.

---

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
