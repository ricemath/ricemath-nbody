# SVERIF recheck 2: release 0.1 against docs/sverif/dod.md

Grade: C, the lowest grade of the open findings F3 (B) and F5 (C).
Rechecked on 2026-12-07 against base d6165e12c919dd49b271041ec74aea127f756de0, after the merged fix rows R2-1 to R2-6.
Recheck 1 (2026-12-06, base ba03c371e68c8b99bc4f9bb05563c423989416bb) graded B; its evidence E1-E8 is kept below, and E9-E12 are new.
This is a verification report; implementation changes belong to follow-up rows.
A passing existing fixture test is evidence for that test, not a substitute for a fresh-point or exhaustive-coverage requirement.

## Findings

- F1 (was C, D5.9): **closed**. `cgo_binding_has_every_function` is enabled and passes. It now checks both the f64 declaration and F32 counterpart for all 16 formerly missing functions. The compiled cgo replay and error tests provide call evidence (E4).
- F2 (was B, missing later-function replay in D5.12): **closed**. `capi/tests/replay_later.rs` replays all 16 later families in both precisions, asserts value/error coverage, and explicitly checks collision/merger errors. E3 passes. The cgo tests replay the later data against pure Go (E4). D5.12 as a whole remains incomplete under F3: fresh binding replay and promised bit equality are separate obligations.
- F3 (B): **open, narrowed**, verification coverage. Closed part: fresh rows now exist for all 35 spec functions in both types; `fresh_points_cover_every_spec_function` is enabled and passes, and `fresh_points_f64`, `fresh_points_f32`, `fresh_integrators_f64`, `fresh_integrators_f32` pass (E9). Open part: the D3, D4, D5, D6 and D7 statements still marked SKIPPED below, and D2.17 (O/S agreement for the 27 families added by R2-2 and R2-3 is not independently rechecked). Existing fixtures and successful calls alone do not close them.
- F4 (was B, D1.12): **closed**. `root_exports_every_spec_function` is enabled and passes, and `root_paths_name_the_later_functions_for_f32_and_f64` passes (E9). All 16 formerly missing names are exported at the Rust root.
- F6 (C, D3.2, D3.6): **open**, implementation failure found by R3-2. With one input at the largest finite value, `moment_of_inertia`, `inertia_tensor`, `moment_of_inertia_rate`, `angular_momentum`, `center_of_mass` and `to_center_of_mass_frame` return `Ok` with an infinite value, in f64 and f32, instead of `NoValue`. Ignored test `boundary_matrix::f6_invariants_overflow_returns_ok_infinite` (E14). Not fixed here.
- F7 (C, D3.6, D3.8, D3.21): **open**, implementation failure found by R3-2. The seven fixed-step integrators and `leapfrog_kdk_compensated` with `dt` = +-MAX overwrite `pos`/`vel`, then return `InvalidInput { name: "pos" }` for the arithmetic overflow; an overflow of valid input is `NoValue` in the Error contract. Both types. Ignored test `boundary_matrix::f7_integrator_overflow_reports_invalid_input_after_write` (E14). Not fixed here.
- F8 (C, D3.15): **open**, implementation failure found by R3-2. `linear_collision_time` gives `None` for a tangent path whose minimum distance equals `radius_sum` exactly at t = 2 inside [0, 4]; its doc solves `|r2-r1+(v2-v1)t| = radius_sum` on the closed interval, so the answer is `Some(2)`. Ignored test `boundary_matrix::f8_tangent_contact_is_a_collision` (E14). Not fixed here.
- F5 (C, D2.11, D3.17): **open**, implementation failure found by the fresh rows. For one fresh f32 row (gm 0.8999999761581421, dt 4) the forward `kepler_drift` step meets its bound, but the signed return step with -dt gives `Err(NoValue)` instead of a state (E10). The f64 rows have no failure. The ignored test `fresh_kepler_drift_has_no_library_errors` reproduces it. Not fixed in this row (src/ is out of scope).

## Commands and independent evidence

- E1: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed, 2 ignored; 0.01-0.02 s after the two failing probes were given finding-specific ignore reasons. The original six-test baseline also passed. The empty-energy assertion now requires InvalidInput rather than accepting either outcome.
- E2: `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored`: both probes fail, listing the F3/F4 gaps above. Each completes in less than 0.1 s. These are acknowledged failures, not a green check.
- E3: `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-nbody-capi --test replay_later`: 3 passed, 0 failed, 0 ignored (15.78 s). Tests are replay_later_functions_f64, replay_later_functions_f32 and explicit_errors_both_types.
- E4: the gate runs `CGO_ENABLED=1 go test -race -count=1 ./...` in go/, including TestLaterFunctionsAgreeWithPureGo and TestLaterFunctionErrorKinds in go/cgo/nbodycgo_data_test.go. Later parity uses numeric tolerances, not bit equality.
- E5: `python3 -I -c 'import mpmath, numpy, scipy'` fails with ModuleNotFoundError for mpmath. Retried with the supplied isolated oracle interpreter: versions 1.4.1, 2.5.5, 1.18.1; all ten tools/oracle/*.py modules import via runpy without running their main functions. No download or source-document access was attempted.
- E6: run tools/sverif/fresh_points.py via runpy under that interpreter with Path.write_text intercepted in memory. Output: `wrote 274 rows`; all lines after the header equal the checked-in TSV. Regenerated header reports mpmath 1.4.1. Computation still uses Decimal at 60 digits; the checked-in header's old missing-mpmath note describes its original environment. Neither generator nor generated TSV was changed.
- E7: at mp.dps=60, parse each fresh row's binary type-rounded inputs; call the same-named tools/oracle/formulas.py function with MP and its s_ counterpart; flatten the returned components using the TSV index. Compare the unrounded values with the Decimal evaluator in fresh_points.py within 1e-30*scale, and the stored oracle within 16*eps*scale. All 274 components pass; maximum O/S difference / scale = 3.4902244e-61; maximum stored-oracle error / (eps*scale) = 0.47266081. Call x_accelerations, x_energy and x_vector for momentum/angular_momentum/center_of_mass: all 244 supported NumPy components also pass 16*eps*scale. The other 30 rows have no X check in this command. No crate or binding is called by these oracle checks.
- E8: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh` exits 1 at the final XLL Wine harness. A second full run additionally sets `XDG_RUNTIME_DIR="$PWD/target/sverif-runtime"` (private mode 700), with the same result. Terminal diagnostic, runtime path elided: `wineserver: mkdir …: Read-only file system`. The repository Wine launcher itself supplies a short private runtime directory, but Wine still attempts the read-only inherited server location. Workspace/no_std tests, 42 core doctests, fixture integrity, lint, C, Go, wasm, ctypes (264 tests), Perl (150 tests), Octave (8,265 rows, zero differences), Excel (17 tests) and XLL cross-build/static checks pass before that point. XLL execution and final GATE GREEN remain SKIPPED because this checkout cannot write the required runtime location. No gate or launcher code was changed, and no green result is claimed.

- E9: `cargo test --offline --locked --test sverif`: 21 passed, 0 failed, 1 ignored, 0.25 s. The probes of F3 and F4 have no ignore attribute any more and pass.
- E10: `cargo test --offline --locked --test sverif -- --ignored`: `fresh_kepler_drift_has_no_library_errors` fails in 0.02 s with the single entry `kepler_drift f32 gm 0.8999999761581421 dt 4 back` (F5).
- E11: `python3 -I -c 'import mpmath'` now succeeds. `python3 -I tools/sverif/fresh_points.py` prints `wrote 2504 rows`; afterwards `git status --short` is empty, so the regenerated TSV is identical to the checked-in file. It holds 35 function names in both types.
- E12: `bash tools/gate.sh` exits 0 with last line `GATE GREEN`; XLL harness: 0 failures, 43 UDFs checked.

- E13 (R3-2): `cargo test --offline --locked --test sverif boundary_matrix`: `d3_nonfinite_and_length_matrix_f64`, `d3_nonfinite_and_length_matrix_f32`, `d3_boundary_matrix_both_types` and `d3_endpoints_both_types` pass in 0.11 s. Boundary matrix outcome counts per type (Ok / InvalidInput / NoValue): 3498 / 352 / 203. The F6 and F7 cases are separated by the `finding` filter and are not counted as passes.
- E14 (R3-2): `cargo test --offline --locked --test sverif -- --ignored`: `f6_…`, `f7_…`, `f8_…` and `fresh_kepler_drift_has_no_library_errors` fail (4 failed, 0.20 s). These are acknowledged implementation failures, not a green check.

Recheck 1 fresh component counts per precision (now superseded by E11): accelerations 57, energy 5, momentum 15, angular_momentum 15, center_of_mass 30, min_free_fall_time 5, min_crossing_time 5, hill_radius 5 (137 per type).

## Statements

`SKIPPED` means the full statement is still unproved; partial evidence and the remaining gap are explicit. Every previously listed statement is retained below. F3 owns these coverage gaps unless F4 is named.

| Id | Result | Recheck evidence and remaining gap |
|---|---|---|
| D1.1 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.2 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.3 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.4 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.5 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.6 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.7 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.8 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.9 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.10 | yes | Workspace replay tests instantiate the spec functions in f64 and f32; check_specs reports 15 specs, 35 functions, 35 implemented. E8. |
| D1.11 | yes | Workspace core unit tests cover Float conversions/constants, Error, VERSION, vector helpers and stages; sealed Float implementation inventory restricts the types. E8. |
| D1.12 | yes | F4 closed: root_exports_every_spec_function passes without ignore (E9). |
| D1.13 | yes | check_specs: 15 specs, 35 functions, 35 implemented; workspace numerical replay passes (E8). No stub failure was observed. |
| D1.14 | yes | PLAN exclusions retain seven-stage Yoshida, IAS15, hybrid switching, ephemerides/catalogs, tree/GPU forces and units. Newer specs implement Kepler/Wisdom-Holman, collision/merger and compensation; the old later-work sentences are scope-document discrepancies, not absent implementations. |
| D1.15 | SKIPPED | Pinned upstream texts/source inventories remain unavailable in the checkout. Package imports (E5) provide numerical tools, not the paper/document inventories. Network access is outside this row; no upstream-completeness claim is made. |
| D1.16 | yes | Cargo.toml: MIT OR Apache-2.0, publish=false, libm only, no dev-dependency; core forbids unsafe and uses caller memory; no_std host and microcontroller builds in E8. |
| D2.1 | yes | E1/E6/E7: fresh softened and exact-field acceleration and energy values pass in both types, including independent MP O/S and NumPy X. |
| D2.2 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.3 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.4 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.5 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.6 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.7 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.8 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.9 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.10 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.11 | no | F5: the forward fresh rows pass in both types, but the signed return step of one f32 row gives NoValue (E10). |
| D2.12 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.13 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.14 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.15 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.16 | yes | vector_and_stage_order_probes_f64 and vector_and_stage_order_probes_f32 pass for all eight helpers (E9). |
| D2.17 | SKIPPED | E7 proves O/S agreement for the eight recheck-1 families. For the 27 families added by R2-2/R2-3, no independent O/S comparison was run in this row; regeneration only reproduces the stored values (E11). |
| D3.1 | SKIPPED | E1 rejects nonfinite momentum inputs; existing generated error rows pass (E8). No exhaustive matrix replaces every argument/component independently with all three nonfinite values across all functions. |
| D3.2 | SKIPPED | Existing float boundary and numerical error tests pass (E8); an all-functions signed-zero/subnormal/largest-finite domain matrix with O/NoValue outcomes is not established. |
| D3.3 | SKIPPED | Existing short-workspace, Jacobi length, empty-energy and momentum mismatch tests pass (E1/E8). All n-1/n+1/output/scratch combinations across every function are not established. |
| D3.4 | SKIPPED | Existing Jacobi singleton/test-particle, invariant zero-mass and inertia zero-center tests pass (E8). The complete applicable-function matrix is not demonstrated. |
| D3.5 | yes | gravity fixture replay passes in f64/f32, including singular and softened inputs; gravity unit tests reject underflowed softened distance. E1 also checks coincident energy NoValue; E8. |
| D3.6 | SKIPPED | Existing far/chain/overflow fixture and Jacobi arithmetic-overflow tests pass (E8); paired fresh f32-failure/f64-success proof for all applicable functions is absent. |
| D3.7 | SKIPPED | Leapfrog, Jacobi, timescale, Kepler and compensation validation-order tests pass (E8). Every checked call and paired invalid argument ordering is not established. |
| D3.8 | SKIPPED | invariants::zero_mass_has_no_center_and_leaves_state_unchanged passes (E8); complete arithmetic-failure output guarantees across the other routines are not audited. |
| D3.9 | SKIPPED | Leapfrog, composition, Suzuki, compensation, Kepler and Wisdom-Holman zero-step tests pass (E8). Complete both-type zero-dt/zero-steps/initial-force and scratch matrix is not established. |
| D3.10 | SKIPPED | Jacobi zero-first-mass, singleton and round-trip tests pass (E8); these property tests use f64. All stated central-mass/domain cases in both types are not separately established. |
| D3.11 | SKIPPED | Encounter tie/near-miss tests and negative-zero mutant tests pass (E8); a complete both-type clamp/tie/dt boundary inventory is not demonstrated. |
| D3.12 | SKIPPED | Both-type timescale boundary tests and massless/stationary-pair mutant tests pass (E8); complete fresh qualifying/no-eligible-pair and virial matrix remains unproved. |
| D3.13 | SKIPPED | Hill error probes (E1), both-type timescale boundaries (E8), and near-e-endpoint fresh rows (E7) pass. All axis/mass/e endpoints with exact error names remain unproved. |
| D3.14 | SKIPPED | changeover generated_rows_f64_and_f32 and endpoint properties pass (E8); both-type adjacent-representable continuity proof is not separately established. |
| D3.15 | SKIPPED | Collision data replay in both types and tangency/zero-duration mutant tests pass (E3/E8). Full both-type closed-interval, stationary/receding/just-missing boundary matrix is not established. |
| D3.16 | SKIPPED | E3 checks both-type invalid merger input and zero-total NoValue; f64 exchange/momentum property passes. Full one-zero-mass and all nonfinite/negative domain matrix remains unproved. |
| D3.17 | SKIPPED | Fresh regime rows pass forward in both types (E9), but the signed f32 return step fails with NoValue (F5, E10). Complete fresh regime/signed-step proof waits for F5. |
| D3.18 | SKIPPED | Kepler nonfinite-anomaly/radius/convergence mutant tests and Wisdom-Holman replay pass (E8). A separate measured iteration-bound and inner-failure propagation proof has not been established. |
| D3.19 | SKIPPED | Compensation corrections_persist_across_calls and validation_precedes_mutation_and_checks_compensation_in_order pass (E8); complete both-type invalid-content/length matrix is not established. |
| D3.20 | SKIPPED | Pair-elements generated_rows and parabolic/underflow mutant tests pass (E8). Fresh near-zero-energy transition coverage remains absent (E2). |
| D3.21 | yes | Core error::tests::errors_display and checks pass; public energy/hill/momentum calls reach InvalidInput and NoValue (E1/E8). |
| D4.1 | SKIPPED | gravity::third_law, translation_and_mass_scaling and softening_circular_energy_and_f32 pass (E8). The properties primarily use f64; full independent-scale both-type assertions remain unproved.  R2-4 adds tests/sverif.rs::both_types::gravity_third_law_scaling_translation_both_types (f64 and f32; third law, factor-2 mass scaling, translation; 16*eps*scale bounds). Gap kept: softening and non-power-of-two scaling. |
| D4.2 | SKIPPED | gravity::third_law, translation_and_mass_scaling and softening_circular_energy_and_f32 pass (E8). The properties primarily use f64; full independent-scale both-type assertions remain unproved.  R2-4 adds tests/sverif.rs::both_types::gravity_third_law_scaling_translation_both_types (f64 and f32; third law, factor-2 mass scaling, translation; 16*eps*scale bounds). Gap kept: softening and non-power-of-two scaling. |
| D4.3 | SKIPPED | gravity::third_law, translation_and_mass_scaling and softening_circular_energy_and_f32 pass (E8). The properties primarily use f64; full independent-scale both-type assertions remain unproved.  R2-4 adds tests/sverif.rs::both_types::gravity_third_law_scaling_translation_both_types (f64 and f32; third law, factor-2 mass scaling, translation; 16*eps*scale bounds). Gap kept: softening and non-power-of-two scaling. |
| D4.4 | SKIPPED | invariants frame and leapfrog momentum/angular-momentum conservation properties pass (E8). They do not establish every stated property and rounding bound for both precisions. |
| D4.5 | SKIPPED | invariants frame and leapfrog momentum/angular-momentum conservation properties pass (E8). They do not establish every stated property and rounding bound for both precisions. |
| D4.6 | SKIPPED | Leapfrog/composition/Suzuki reversal and convergence tests pass (E8). Full both-type reversible-method and precise ratio/weight coverage is not established by the f64 orbit properties. |
| D4.7 | SKIPPED | Leapfrog/composition/Suzuki reversal and convergence tests pass (E8). Full both-type reversible-method and precise ratio/weight coverage is not established by the f64 orbit properties. |
| D4.8 | SKIPPED | Leapfrog/composition/Suzuki reversal and convergence tests pass (E8). Full both-type reversible-method and precise ratio/weight coverage is not established by the f64 orbit properties. |
| D4.9 | SKIPPED | Leapfrog/composition/Suzuki reversal and convergence tests pass (E8). Full both-type reversible-method and precise ratio/weight coverage is not established by the f64 orbit properties. |
| D4.10 | SKIPPED | Jacobi round_trip, center_of_mass, two_body_difference_bits and reduced_mass_kinetic_energy pass (E8); these properties are f64, leaving the required f32 proof.  R2-4 adds both_types::jacobi_round_trip_both_types (f64 and f32, 64*eps*scale). Gap kept: center_of_mass and reduced-mass f32 properties. |
| D4.11 | SKIPPED | Encounter fixture_path_properties/translation/near_miss pass (E8); every exchange, translation and endpoint bound in both types is not established. |
| D4.12 | yes | tests/timescales.rs::route_p_scaling_and_circular_orbit explicitly invokes f64 and f32 scaling/circular-virial/Hill properties; passes in E8. |
| D4.13 | SKIPPED | changeover monotonicity/complement/endpoints run both types (E8), but derivative finite differences are guarded by MANTISSA_DIGITS > 24, excluding f32.  R2-4 adds both_types::changeover_derivative_both_types (f32 included, step 1/64, 5e-3 relative bound for truncation error). Gap kept: tighter f32 derivative bound. |
| D4.14 | SKIPPED | collision_and_merger_properties passes, including merger label exchange and momentum; it uses f64. Both-type collision-label/contact-distance proof remains absent.  R2-4 adds both_types::collision_and_merger_both_types (f64 and f32: closed-interval contact, receding, label exchange, momentum). Gap kept: tangency and one-zero-mass in f32. |
| D4.15 | SKIPPED | inertia_properties_and_validation_both_types and oracle replay pass (E8). The full tensor-symmetry/trace/nonnegativity plus translation property inventory is not established by the reviewed centered-scalar tests. |
| D4.16 | yes | tests/kepler_drift.rs::conserved_quantities_reversal_and_determinant calls properties for both types; energy, angular momentum, reversal and f/g determinant assertions pass (E8). |
| D4.17 | SKIPPED | Wisdom-Holman energy_error_below_leapfrog and generated two-body rows pass (E8); full both-type fresh two-body equivalence and stated hierarchical energy proof remain unestablished. |
| D4.18 | SKIPPED | Compensation persistence, circular f32 position improvement and long-run energy tests pass (E8). Complete both-type persistent-correction comparison with the exact stated improvement bound remains unestablished. |
| D4.19 | yes | tests/pair_elements.rs::generated_rows invokes properties in both types; circular a/e, dr*4/dv/2 scaling, period*8 and Kepler preservation use 256-eps bounds and pass (E8). |
| D4.20 | SKIPPED | Core vector/stage unit tests pass (E8); complete both-type antisymmetry/symmetry/norm and signed-stage round-trip properties are not established. |
| D5.1 | yes | Generated C header check passes; C replay, smoke test and wasm function-name inventory cover 43 numerical families with both types and metadata helpers (E8). |
| D5.2 | SKIPPED | C status/detail, overlap/null mutant, replay and concurrent_calls_match_serial tests pass (E3/E8). Exhaustive public-call pointer/order/status matrix is not established by the recheck. |
| D5.3 | SKIPPED | C status/detail, overlap/null mutant, replay and concurrent_calls_match_serial tests pass (E3/E8). Exhaustive public-call pointer/order/status matrix is not established by the recheck. |
| D5.4 | yes | Wasm unit tests cover function inventory, core bits, error detail and BadCall=100; generated module, JS type checks and Node replay exercise both type surfaces, metadata and statuses (E8). |
| D5.5 | yes | Wasm unit tests cover function inventory, core bits, error detail and BadCall=100; generated module, JS type checks and Node replay exercise both type surfaces, metadata and statuses (E8). |
| D5.6 | yes | Wasm unit tests cover function inventory, core bits, error detail and BadCall=100; generated module, JS type checks and Node replay exercise both type surfaces, metadata and statuses (E8). |
| D5.7 | yes | Pure Go build/vet and race-enabled tests compile the generic API and verify typed errors; generated replay covers both precisions (E8). |
| D5.8 | yes | Pure Go build/vet and race-enabled tests compile the generic API and verify typed errors; generated replay covers both precisions (E8). |
| D5.9 | yes | F1 closed: E1 checks formerly missing f64/F32 declarations, E4 compiles/calls them along with the original surface. |
| D5.10 | yes | Gate Python ctypes test suite imports/calls both-type wrappers and verifies exceptions, shapes, loading and thread behavior (E8). |
| D5.11 | yes | Gate Python ctypes test suite imports/calls both-type wrappers and verifies exceptions, shapes, loading and thread behavior (E8). |
| D5.12 | SKIPPED | F2 closed for absent later C/cgo data replay (E3/E4). Fresh points are not replayed through every binding. Later cgo parity uses tolerances rather than a complete promised-bit proof. The native wasm fixture-results command also reports 136 non-called rows whose argument lists cannot be expressed; 8,265 callable rows pass Node bit replay. |
| D5.13 | yes | Checkout binding inventory has ctypes, not pyo3. A pyo3 API is deferred rather than charged as absent implementation; no upstream binding completeness is claimed. |
| D5.14 | SKIPPED | Wasm compilation/JS type checks and Go build/tests pass (E8); exhaustive public supporting-item declaration-to-probe mapping remains unestablished. |
| D6.1 | SKIPPED | Public rustdoc section checker passes (E8), but headings do not prove units/domain/citation/f32/error/mutation completeness across every Rust and binding item. A full item-level documentation audit remains needed. |
| D6.2 | SKIPPED | Core lib.rs documents L, t, mu and G-scaled invariants; guide examples with units pass (E8). All binding output documentation has not been mapped to the required units. |
| D6.3 | SKIPPED | Public rustdoc section checker passes (E8), but headings do not prove units/domain/citation/f32/error/mutation completeness across every Rust and binding item. A full item-level documentation audit remains needed. |
| D6.4 | SKIPPED | All 42 core doctests and 11 docs example/link tests pass (E8), as do gate binding examples. Per-item examples for every public type/constant/binding declaration are not established. |
| D6.5 | SKIPPED | Public rustdoc section checker passes (E8), but headings do not prove units/domain/citation/f32/error/mutation completeness across every Rust and binding item. A full item-level documentation audit remains needed. |
| D6.6 | SKIPPED | PROVENANCE and sampled specs retain read:none/missing rather than invented locators; permitted oracle packages were called only (E5/E7). Truthful citation status for every cited public item is not independently established from missing texts. |
| D6.7 | yes | D1.14 classifies the old PLAN later-work sentences against newer implemented specs. Kepler/Wisdom-Holman, collision/merger and compensation are present; absent pyo3 is deferred (D5.13). |
| D7.1 | yes | Reviewed fresh generator uses independent Decimal formulas. tools/oracle modules use mpmath/NumPy/SciPy; E5-E7 call no crate/binding. Existing fixture MANIFEST check passes in E8. |
| D7.2 | SKIPPED | E1 retains 16*eps*scale and E7 independently verifies stored rounding. Shared original replay enforces fixture bounds; a complete per-spec bound/index/zero-scale audit of every later/core/binding assertion remains needed. |
| D7.3 | SKIPPED | Fresh generator rounds f32 before Decimal evaluation; E7 uses those exact binary inputs. All O/S/float-model tolerance-selection paths across every generator were imported, but not fully audited. |
| D7.4 | SKIPPED | Both-type core replay, properties and mutation guards pass (E8). E2 exposes fresh gaps; f32 property exclusions and per-spec X applicability still need a complete coverage map.  R2-4 adds the four both_types tests close the listed f32 exclusions for gravity, Jacobi, changeover derivative and collision/merger; per-spec X applicability remains unmapped. |
| D7.5 | yes | Four SVERIF ignore attributes remain; each names one implementation failure (F5, F6, F7, F8), and E10/E14 run them and record the failures. |
| D7.6 | yes | E9 suite takes 0.25 s; E10 probe takes 0.02 s. Each test meets the one-minute standing rule and the five-second task limit. |
| D7.7 | yes | E12: `bash tools/gate.sh` at this row exits 0; the XLL harness reports 0 failures with 43 UDFs checked, and the last line is `GATE GREEN`. The Wine runtime failure of E8 did not recur. |
| D7.8 | yes | `git rev-list -1 HEAD -- docs/sverif/dod.md` identifies 72bcefa09ed6f12fac44f3ceb66dc0e57c559691; `git diff-tree --no-commit-id --name-only -r` for that commit lists only dod.md and its required worker notes. dod.md has 114 lines and 104 numbered statements. |
| D7.9 | yes | Changes against the base of this row are limited to docs/sverif/report.md, docs/sverif/followups.md and the required worker-notes file. No line of src/, capi/, wasm/, go/, python/, spec/, tests/fixtures/, tests/common/, tools/oracle/, README.md, PLAN.md or Cargo.toml changed. |

Recheck 1 result (superseded): grade B on 2026-12-06 at ba03c371e68c8b99bc4f9bb05563c423989416bb.

## R3-2 D3 boundary and error matrix (tests only; supersedes the D3 rows above where listed)

All tests are in `tests/sverif.rs::boundary_matrix` and run in f64 and f32. The table `cases` has one row for each of the 35 spec functions; each argument is a slot (scalar, 3-vector, per-body list, per-body triples, or output/scratch triples).

| Id | Result | Test and what it proves | Gap kept |
|---|---|---|---|
| D3.1 | yes (checked calls) | `d3_nonfinite_and_length_matrix_f64`/`_f32`: each component of each input slot set to NaN, +inf, -inf gives `InvalidInput` with that argument name, and no slot changes. | Unchecked vector/stage helpers: nonfinite propagation is not probed (their arithmetic order is, in `vector_and_stage_order_probes_*`). Statement stays SKIPPED for the helpers. |
| D3.2 | no | `d3_boundary_matrix_both_types`: each input component set to +0, -0, -1, +-smallest subnormal, +-largest finite. Ok must be finite; InvalidInput writes nothing. | F6 (Ok with infinity at MAX). Comparison of Ok values against O is not made in the matrix. |
| D3.3 | yes | `d3_nonfinite_and_length_matrix_*`: each list slot (input, output, scratch) at n-1 and n+1, and the whole system empty, give `InvalidInput` before any write. A wrong length of the first list (`mu`, or `pos` for `min_crossing_time`) is named on the next list, which is the checked order. `closest_pair` with one body gives `InvalidInput("pos")` (`d3_endpoints_both_types`). | — |
| D3.4 | SKIPPED | `d3_endpoints_both_types`: all-zero-mass free-fall/virial give NoValue, a mixed test-particle system gives a finite free-fall time, one-zero-mass merge keeps the other body. | Singleton/all-zero-mass for every applicable function is not enumerated. |
| D3.6 | no | `d3_boundary_matrix_both_types` at the largest finite value of each type. | F6, F7. Paired f32-fails/f64-succeeds fresh stress cases are not added. |
| D3.7 | SKIPPED | `linear_closest_approach` dt after vectors; `leapfrog_kdk_compensated` pos_c before vel_c, both NaN and wrong length (`d3_endpoints_both_types`). | Pairwise competing faults for every function. |
| D3.8 | SKIPPED | `d3_boundary_matrix_both_types`: `to_center_of_mass_frame` NoValue and every InvalidInput write nothing. | F7 shows integrators write before an error; their documented failure state is not audited. |
| D3.9 | SKIPPED | none new. | Zero-dt/zero-step matrix. |
| D3.10 | yes | `d3_endpoints_both_types`: two and three equal minima, reordered input; exact indices and distance. | — |
| D3.11 | yes | `d3_endpoints_both_types`: root before 0, at 0, inside, at dt, beyond dt; zero relative velocity; dt = 0; negative dt is `InvalidInput("dt")`. | — |
| D3.12 | yes | `d3_endpoints_both_types`: zero combined mass, zero relative speed, zero potential and coincidence give NoValue; massless pairs are skipped. | — |
| D3.13 | yes | `d3_endpoints_both_types`: e = 0, e = 0.5, mu_body = 0, e = 1 - eps accepted; e = 1, e = -eps, a = 0, mu_body < 0, mu_central = 0 named. | — |
| D3.14 | yes | `d3_endpoints_both_types`: r = 0, r > r_crit, both sides of 0.1 r_crit and r_crit (weight and slope continuous within a few eps); r < 0, r_crit = 0 and -0 rejected; mutual Hill a1, a2, mu1, mu_central rejected, zero masses accepted. | — |
| D3.15 | no | `d3_endpoints_both_types`: overlap, contact at dt, zero radius, stationary, receding, just missing, invalid radius_sum and dt pass. | F8 (tangent contact gives None). |
| D3.16 | yes | `d3_endpoints_both_types`: both zero-mass permutations return the other body bit for bit; zero total and MAX+MAX give NoValue; negative and NaN masses named. | — |
| D3.18 | SKIPPED | `d3_endpoints_both_types`: near-radial and huge-dt Kepler solves end with a finite state or NoValue in under 5 s; zero gm and zero radius named; Wisdom-Holman with a coincident inner body returns an error. | The 50-update limit is not measured; no source read. |
| D3.19 | yes | `d3_endpoints_both_types`: pos_c before vel_c for NaN and wrong length, nothing written; persistence across calls in `fresh_integrators_*`. | — |
| D3.20 | SKIPPED | `d3_endpoints_both_types`: bound a = 1, hyperbolic a = -4, parabolic NoValue, radial e = 1, no bound pair NoValue, bound pair positive period. | Multiple candidates and type-dependent rounding across the boundary. |

## R2-5 binding evidence (tests only)

| Requirement | Executable evidence | Unresolved case |
|---|---|---|
| D5.3 / D5.12 error kinds | go/cgo/nbodycgo_data_test.go::TestLaterFunctionErrorKinds (16 families, f64 and f32: InvalidInput and not NoValue; zero-mass merge is NoValue) | Not run on this machine: no Go toolchain here. |
| D5.14 wasm shapes | wasm/tests/replay.mjs: wrong argument count gives NbodyError BAD_CALL; negative mass gives NbodyError with status, code and input field; both f64 and f32 | Not run here: the wasm module is built by tools/gate.sh only. |
| D5.2 C pointer matrix | capi/tests/replay_later.rs and tests/sverif.rs (R2-4) | Exhaustive per-function null/overlap/status enumeration remains unresolved. |
| D5.12 fresh-point replay per binding | Existing fixture replay (C, cgo, wasm); pure Go keeps its tolerance bounds (1e-12 f64, 1e-5 f32) | Fresh generated points through ctypes and every binding remain unreplayed. |
| D5.14 supporting items | none new | Declaration-to-probe mapping for every public supporting item remains unresolved. |

## Documentation and source-evidence audit (R2-6: F3, D1.15, D6.1-D6.6, D7.1-D7.4)

Method: `cargo test --offline --locked --test sverif -- --nocapture documentation_audit_core_items_are_inventoried` scans `src/*.rs` for `pub fn` items and reads the `///` block above each one. It inventories 43 public core functions. It prints gaps; it asserts nothing about numerical results and turns on no ignored test. A passing doctest proves only its own example, not the other fields of an undocumented item.

Core item map (measured):

- Usage section: 43 of 43. Examples section: 43 of 43. See-also section: 43 of 43.
- Errors section: 35 of 43. Missing: `kick`, `drift`, `add`, `sub`, `scale`, `dot`, `cross`, `norm` (the stage and vector helpers). Whether they can fail, and what they leave in the output slice on a failure, is not stated in their own docs.
- Item-level f32 rule (the word `f32` in the item block): 1 of 43 (`norm` has it; the 42 others do not). The f32 rule is stated only at crate level in `src/lib.rs` (functions generic over `Float`, `f32` and `f64`). Exact missing field: a per-item f32 note for 42 items.
- Units and domain: the unit rule (L, t, mu in L^3/t^2, G-scaled invariants) is stated at crate level only. This audit checks the `# Usage` heading exists per item, not that units are named inside it; a per-item units/domain text check is unresolved (follow-up FU-DOC-1).
- Citation: the composition module header (`src/composition.rs`) names the method of Yoshida and the Suzuki fractal composition by author only, with no year, page or equation locator; PROVENANCE.md lists Yoshida 1990 as `read: none`. No `pub fn` doc block cites a source, and no locator was invented. Exact missing field for the 43 items: a citation, or a statement that none applies.
- Bindings (C, cgo, wasm, ctypes, Go): only the cgo function inventory (`cgo_binding_has_every_function`) is enumerated by a test. Per-declaration unit/domain/error documentation of the bindings is NOT mapped here; D6.2 and D6.4 stay SKIPPED for the bindings.

Citation and source status (D6.6, D1.15): `provenance_marks_cited_papers_not_read` checks that the Yoshida and IAS15 rows say not read / `read: none` and that the denylist text is present. No text of any paper was read in this audit, no locator is written, and the upstream completeness inventories named by D1.15 are unavailable in the checkout, so D1.15 stays SKIPPED.

Example and doctest results (D6.4): the existing recheck evidence E8 records 42 core doctests and 11 docs example/link tests passing. This audit adds no run of them: the full gate cannot reach `GATE GREEN` in this environment (E8, Wine harness). Passing examples are not counted as proof for items whose docs lack the fields above.

Generator routes (D7.1-D7.4), reproducible commands:

- Route O/S independence: E7 (isolated oracle interpreter, `tools/oracle/formulas.py` against `tools/sverif/fresh_points.py`). Reproducible; interpreter path is environment-specific.
- Fresh-point regeneration equals the checked-in TSV: E6. Reproducible.
- Tolerance claims (`16*eps*scale`, constant `K` in `tests/sverif.rs`): reproduced for the eight fresh families only (E1, E7). For the other 27 spec functions no fresh rows exist, so their independent/tolerance claims are UNRESOLVED. D7.2, D7.3 and D7.4 stay SKIPPED.
- Route X (numpy/scipy) applicability per spec and f32 property exclusions: no command maps them yet; unresolved (follow-up FU-DOC-3).

Statement results are unchanged by this audit: D6.1-D6.6, D1.15 and D7.2-D7.4 remain SKIPPED, with the gaps above now named.

SVERIF: C 2026-12-07 d6165e12c919dd49b271041ec74aea127f756de0
