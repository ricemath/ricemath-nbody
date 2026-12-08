# SVERIF recheck 2: release 0.1 against docs/sverif/dod.md

Grade: C, the lowest grade of the open findings F3 (B), F6 (C), F7 (C) and F8 (C). F5 is closed as a documented limit.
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
- F5 (C, D2.11, D3.17): **closed as a documented limit**, found by the fresh rows. For one fresh f32 row (gm 0.8999999761581421, dt 4) the forward `kepler_drift` step meets its bound, but the signed return step with -dt gives `Err(NoValue)` instead of a state (E10). The f64 rows have no failure. Resolution (owner decision 2026-12-07, Option 2): the solver is kept. This return step is a **documented limit**, a float-model nonconvergence: in f32 the Newton iteration of `universal_anomaly` (src/jacobi.rs) moves between two nearby chi values and does not converge within its iteration bound, so it gives NoValue. The oracle generator (tools/oracle/gen_kepler_drift.py, 50-step loop at line 66, NoValue at line 76) applies the same rule and its fixtures expect NoValue for this kind of nonconvergence, so the library agrees with the oracle. `fresh_kepler_drift_has_no_library_errors` is enabled (E13): it counts every forward-step error and every return-step error other than NoValue as a failure.

## Commands and independent evidence

- E1: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed, 2 ignored; 0.01-0.02 s after the two failing probes were given finding-specific ignore reasons. The original six-test baseline also passed. The empty-energy assertion now requires InvalidInput rather than accepting either outcome.
- E2: `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored`: both probes fail, listing the F3/F4 gaps above. Each completes in less than 0.1 s. These are acknowledged failures, not a green check.
- E3: `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-nbody-capi --test replay_later`: 3 passed, 0 failed, 0 ignored (15.78 s). Tests are replay_later_functions_f64, replay_later_functions_f32 and explicit_errors_both_types.
- E4: the gate runs `CGO_ENABLED=1 go test -race -count=1 ./...` in go/, including TestLaterFunctionsAgreeWithPureGo and TestLaterFunctionErrorKinds in go/cgo/nbodycgo_data_test.go. Later parity uses numeric tolerances, not bit equality.
- E5: `python3 -I -c 'import mpmath, numpy, scipy'` fails with ModuleNotFoundError for mpmath. Retried with the supplied isolated oracle interpreter: versions 1.4.1, 2.5.5, 1.18.1; all ten tools/oracle/*.py modules import via runpy without running their main functions. No download or source-document access was attempted.
- E6: run tools/sverif/fresh_points.py via runpy under that interpreter with Path.write_text intercepted in memory. Output: `wrote 274 rows`; all lines after the header equal the checked-in TSV. Regenerated header reports mpmath 1.4.1. Computation still uses Decimal at 60 digits; the checked-in header's old missing-mpmath note describes its original environment. Neither generator nor generated TSV was changed.
- E7: at mp.dps=60, parse each fresh row's binary type-rounded inputs; call the same-named tools/oracle/formulas.py function with MP and its s_ counterpart; flatten the returned components using the TSV index. Compare the unrounded values with the Decimal evaluator in fresh_points.py within 1e-30*scale, and the stored oracle within 16*eps*scale. All 274 components pass; maximum O/S difference / scale = 3.4902244e-61; maximum stored-oracle error / (eps*scale) = 0.47266081. Call x_accelerations, x_energy and x_vector for momentum/angular_momentum/center_of_mass: all 244 supported NumPy components also pass 16*eps*scale. The other 30 rows have no X check in this command. No crate or binding is called by these oracle checks.
- E8: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh` exits 1 at the final XLL Wine harness. A second full run additionally sets `XDG_RUNTIME_DIR="$PWD/target/sverif-runtime"` (private mode 700), with the same result. Terminal diagnostic, runtime path elided: `wineserver: mkdir …: Read-only file system`. The repository Wine launcher itself supplies a short private runtime directory, but Wine still attempts the read-only inherited server location. Workspace/no_std tests, 42 core doctests, fixture integrity, lint, C, Go, wasm, ctypes (264 tests), Perl (150 tests), Octave (8,265 rows, zero differences), Excel (17 tests) and XLL cross-build/static checks pass before that point. XLL execution and final GATE GREEN remain SKIPPED because this checkout cannot write the required runtime location. No gate or launcher code was changed, and no green result is claimed.

- E10 (R3-3): `cargo test --offline --test sverif r3`: 15 passed, 0 failed, 2 ignored, under 0.2 s. With `-- --ignored` the two finding-specific tests fail as stated: F3-D4.8-tj8-f32 (`r3::f3_d4_8_triple_jump8_f32_order_ratio`, ratio 64) and F3-D4.14-tangency (`r3::f3_d4_14_tangent_contact_with_rounded_distance`, None for a tangent contact). D4 gaps still open after R3-3: D4.6 (compensated reversal), D4.8 (F3-D4.8-tj8-f32), D4.9 (energy window), D4.14 (F3-D4.14-tangency), D4.17 (whole-run 64 eps, f32 hierarchical energy).
- E9: `cargo test --offline --locked --test sverif`: 21 passed, 0 failed, 1 ignored, 0.25 s. The probes of F3 and F4 have no ignore attribute any more and pass.
- E10: `cargo test --offline --locked --test sverif -- --ignored`: `fresh_kepler_drift_has_no_library_errors` fails in 0.02 s with the single entry `kepler_drift f32 gm 0.8999999761581421 dt 4 back` (F5).
- E11: `python3 -I -c 'import mpmath'` now succeeds. `python3 -I tools/sverif/fresh_points.py` prints `wrote 2504 rows`; afterwards `git status --short` is empty, so the regenerated TSV is identical to the checked-in file. It holds 35 function names in both types.
- E12: `bash tools/gate.sh` exits 0 with last line `GATE GREEN`; XLL harness: 0 failures, 43 UDFs checked.
- E13: `cargo test --offline --locked --test sverif`: 22 passed, 0 failed, 0 ignored, 0.10 s. `fresh_kepler_drift_has_no_library_errors` has no ignore attribute and passes; the f32 return step of F5 is skipped as the documented NoValue limit.

- E15 (R3-2): `cargo test --offline --locked --test sverif boundary_matrix`: `d3_nonfinite_and_length_matrix_f64`, `d3_nonfinite_and_length_matrix_f32`, `d3_boundary_matrix_both_types` and `d3_endpoints_both_types` pass in 0.11 s. Boundary matrix outcome counts per type (Ok / InvalidInput / NoValue): 3498 / 352 / 203. The F6 and F7 cases are separated by the `finding` filter and are not counted as passes.
- E14 (R3-2): `cargo test --offline --locked --test sverif -- --ignored`: `f6_…`, `f7_…`, `f8_…`, `f3_d4_8_…` and `f3_d4_14_…` fail (5 failed, 0.12 s, after the merge of dev-001). `fresh_kepler_drift_has_no_library_errors` is no longer ignored (E13, F5 closed). The normal run gives 41 passed, 0 failed, 5 ignored, 0.27 s. These are acknowledged implementation failures, not a green check.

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
| D2.11 | yes | F5: the forward fresh rows pass in both types (E13). The signed return step of one f32 row gives NoValue (E10); this is the documented float-model nonconvergence limit of F5, which the oracle also gives. |
| D2.12 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.13 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.14 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.15 | yes | R2-2/R2-3 fresh rows for these functions replay in both types within the spec bounds: fresh_points_f64/f32 and fresh_integrators_f64/f32 pass (E9); coverage probe passes; TSV regenerates identically (E11). |
| D2.16 | yes | vector_and_stage_order_probes_f64 and vector_and_stage_order_probes_f32 pass for all eight helpers (E9). |
| D2.17 | SKIPPED | E7 proves O/S agreement for the eight recheck-1 families. For the 27 families added by R2-2/R2-3, no independent O/S comparison was run in this row; regeneration only reproduces the stored values (E11). |
| D3.1 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.2 | SKIPPED | Existing float boundary and numerical error tests pass (E8); an all-functions signed-zero/subnormal/largest-finite domain matrix with O/NoValue outcomes is not established. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.3 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.4 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.5 | yes | gravity fixture replay passes in f64/f32, including singular and softened inputs; gravity unit tests reject underflowed softened distance. E1 also checks coincident energy NoValue; E8. |
| D3.6 | SKIPPED | Existing far/chain/overflow fixture and Jacobi arithmetic-overflow tests pass (E8); paired fresh f32-failure/f64-success proof for all applicable functions is absent. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.7 | SKIPPED | Leapfrog, Jacobi, timescale, Kepler and compensation validation-order tests pass (E8). Every checked call and paired invalid argument ordering is not established. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.8 | SKIPPED | invariants::zero_mass_has_no_center_and_leaves_state_unchanged passes (E8); complete arithmetic-failure output guarantees across the other routines are not audited. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.9 | SKIPPED | Leapfrog, composition, Suzuki, compensation, Kepler and Wisdom-Holman zero-step tests pass (E8). Complete both-type zero-dt/zero-steps/initial-force and scratch matrix is not established. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.10 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.11 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.12 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.13 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.14 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.15 | SKIPPED | Collision data replay in both types and tangency/zero-duration mutant tests pass (E3/E8). Full both-type closed-interval, stationary/receding/just-missing boundary matrix is not established. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.16 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.17 | SKIPPED | Fresh regime rows pass forward in both types (E9), but the signed f32 return step of one row gives NoValue (F5, E10), a documented float-model nonconvergence limit. Complete fresh regime/signed-step proof for that row is not possible in f32. R3-2 adds evidence; see "R3-2 D3 boundary and error matrix" below. |
| D3.18 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.19 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.20 | yes | R3-2: the row in "R3-2 D3 boundary and error matrix" below names the tests. |
| D3.21 | yes | Core error::tests::errors_display and checks pass; public energy/hill/momentum calls reach InvalidInput and NoValue (E1/E8). |
| D4.1 | yes | R3-3: tests/sverif.rs::both_types::gravity_third_law_scaling_translation_both_types (third law, 16*eps*scale of the mass-weighted sum scale) and tests/sverif.rs::r3::d4_1_3_softening_scaling_circular_both_types run f64 and f32 and pass (E10). |
| D4.2 | yes | R3-3: tests/sverif.rs::r3::d4_1_3_softening_scaling_circular_both_types: mass scaling by 4 gives bit-equal accelerations (power of two, exact in binary); scaling by 3 (not a power of two) within 16*eps*3*max|a|. Translation by 4: both_types::gravity_third_law_scaling_translation_both_types (16*eps*64*max|a|). f64 and f32 pass (E10). |
| D4.3 | yes | R3-3: tests/sverif.rs::r3::d4_1_3_softening_scaling_circular_both_types: for softening 0, 1/8, 0.3, 1/2, 1, 2 at unit separation the force strictly decreases, the potential ratio is 1/sqrt(1+s^2) and the force ratio its cube (16 eps each); circular two-body orbit energy is U/2 (virial, 16 eps). f64 and f32 pass (E10). |
| D4.4 | yes | R3-3: tests/sverif.rs::r3::d4_4_center_frame_both_types: center position, center velocity and momentum are zero within 16*eps*scale after the move, and a second move changes the state by at most 16*eps*scale. f64 and f32 pass (E10). |
| D4.5 | yes | R3-3: tests/sverif.rs::r3::d4_5_integrators_conserve_momenta_both_types: all seven fixed-step integrators, 200 steps of a three-body system with unequal non-power-of-two masses; momentum and angular momentum change by at most 16*eps*scale*steps (rounding only, no truncation term). f64 and f32 pass (E10). |
| D4.6 | SKIPPED | R3-3: tests/sverif.rs::r3::d4_6_signed_reversal_both_types: seven integrators 20 steps forward and back return within 50*eps*scale per step; Wisdom-Holman (hierarchical three-body) within 1000*eps*scale as the spec states. f64 and f32 pass (E10). Remaining gap: compensated KDK reversal with explicit correction state is not tested. |
| D4.7 | yes | R3-3: tests/sverif.rs::r3::d4_7_9_order_ratios_both_types: leapfrog KDK and DKD circular-orbit position-error ratio in [2, 8] at n = 16 to 32 steps over time 4 (observed 3.9 to 4.0); energy error ratio at least 2 (observed about 16, faster than second order on this circular orbit) and energy error below h^2. f64 and f32 pass (E10). |
| D4.8 | SKIPPED | R3-3: tests/sverif.rs::r3::d4_7_9_order_ratios_both_types: position-error ratios yoshida4 in [8, 32] (f64, f32), triple_jump6 in [32, 128] (f64 n = 32, f32 n = 16), triple_jump8 in [128, 512] (f64 n = 32); tests/sverif.rs::r3::d4_8_9_weight_sums_both_types: one free-particle step moves by the weight sum, equal to 1 within 4 eps for every composition, f64 and f32. Pass (E10). Remaining gap, finding F3-D4.8-tj8-f32: tests/sverif.rs::r3::f3_d4_8_triple_jump8_f32_order_ratio (ignored) fails, f32 triple_jump8 ratio 64 at n = 16 and 73 at n = 8: rounding dominates before the eighth-order range on this orbit. |
| D4.9 | SKIPPED | R3-3: tests/sverif.rs::r3::d4_8_9_weight_sums_both_types (suzuki4, suzuki6 weight sums within 4 eps) and tests/sverif.rs::r3::d4_7_9_order_ratios_both_types (suzuki4 position ratio in [8, 32] at n = 8; suzuki6 in [32, 128] at n = 4 f64, n = 2 f32; energy ratio at least 2^p when above 1000 eps). f64 and f32 pass (E10). Remaining gap: the energy ratio is not within the factor-two allowance from above (suzuki4 energy ratio about 250 on the circular orbit), so the energy-convergence window of the statement is replaced by a position-error window. |
| D4.10 | yes | R2-4 both_types::jacobi_round_trip_both_types (64*eps*scale) and R3-3 tests/sverif.rs::r3::d4_10_jacobi_center_two_body_reduced_mass_both_types: rho_0 and its velocity equal center_of_mass within 16*eps*scale, two-body rho_1 equals the difference (16 eps), the kinetic sum equals M V^2 plus the reduced-mass Jacobi terms within 64 eps (unequal masses and a test particle). f64 and f32 pass (E10). |
| D4.11 | yes | R3-3: tests/sverif.rs::r3::d4_11_closest_approach_exchange_translation_endpoints_both_types: three paths; exchange of the bodies and a common translation keep time and distance within 64*eps*4, the minimum is no greater than either endpoint distance and the time lies in [0, tmax]. f64 and f32 pass (E10). |
| D4.12 | yes | tests/timescales.rs::route_p_scaling_and_circular_orbit explicitly invokes f64 and f32 scaling/circular-virial/Hill properties; passes in E8. |
| D4.13 | SKIPPED | changeover monotonicity/complement/endpoints run both types (E8), but derivative finite differences are guarded by MANTISSA_DIGITS > 24, excluding f32.  R2-4 adds both_types::changeover_derivative_both_types (f32 included, step 1/64, 5e-3 relative bound for truncation error). R3-3 closes the gap: tests/sverif.rs::r3::d4_13_changeover_derivative_tight_both_types uses Richardson extrapolation of central differences (h = 1/32 and 1/64), so the h^2 term cancels; the bound is 1e-4 (O(h^4) truncation) plus 64 eps/h (rounding), about 2.4e-4 in f32 instead of 5e-3. f64 and f32 pass (E10). |
| D4.14 | SKIPPED | collision_and_merger_properties passes, including merger label exchange and momentum; it uses f64. Both-type collision-label/contact-distance proof remains absent.  R2-4 adds both_types::collision_and_merger_both_types (f64 and f32: closed-interval contact, receding, label exchange, momentum). R3-3: tests/sverif.rs::r3::d4_14_tangency_and_zero_mass_merger_both_types: a tangent path with representable |dr| = 5 gives contact at t = 4 within 8 eps and the same bits after label exchange; a merger with one zero-mass body keeps mu bits and the massive body's state within 4 eps, both label orders. f64 and f32 pass (E10). Remaining gap, finding F3-D4.14-tangency: tests/sverif.rs::r3::f3_d4_14_tangent_contact_with_rounded_distance (ignored) fails in f64: with |dr| = sqrt(10), radius_sum 1 and minimum distance exactly 1, src/encounter.rs forms c = (d - R)(d + R) from the rounded d, the discriminant goes below 0 and the contact is returned as None. Not fixed here (tests only). |
| D4.15 | yes | R3-3: tests/sverif.rs::r3::d4_15_inertia_symmetry_trace_rate_translation_both_types: the tensor is bit-symmetric with nonnegative diagonal, trace equals 2 I within 32 eps, I >= 0, I' matches the central difference of I along straight lines (I is quadratic in time, so only rounding, 64 eps I/h), and a translation by 2 keeps I and the tensor within 32*eps*(I+8). f64 and f32 pass (E10). |
| D4.16 | yes | tests/kepler_drift.rs::conserved_quantities_reversal_and_determinant calls properties for both types; energy, angular momentum, reversal and f/g determinant assertions pass (E8). |
| D4.17 | SKIPPED | Wisdom-Holman energy_error_below_leapfrog and generated two-body rows pass (E8); full both-type fresh two-body equivalence and stated hierarchical energy proof remain unestablished. R3-3: tests/sverif.rs::r3::d4_17_wisdom_holman_two_body_kepler_both_types: an eccentric pair, 10 Wisdom-Holman steps, equals one kepler_drift of the relative coordinate within 64 eps of scale per step. f64 and f32 pass (E10). Remaining gap: the 64 eps of the spec is applied per step, not to the whole run, and the 1000-step hierarchical energy (below 1e-6 and below leapfrog) has no f32 test. |
| D4.18 | yes | R3-3: tests/sverif.rs::r3::d4_18_compensated_split_calls_both_types: 37 + 63 steps give bit-equal state and corrections to 100 steps, f64 and f32; tests/sverif.rs::r3::d4_18_compensated_f32_improvement: 10000 steps (dt 0.01) of the circular orbit, the f32 compensated position error against f64 KDK is at most one quarter of the f32 plain KDK error, as the spec states for f32. Pass (E10). |
| D4.19 | yes | tests/pair_elements.rs::generated_rows invokes properties in both types; circular a/e, dr*4/dv/2 scaling, period*8 and Kepler preservation use 256-eps bounds and pass (E8). |
| D4.20 | yes | R3-3: tests/sverif.rs::r3::d4_20_vector_and_stage_symmetry_both_types: with non-representable inputs, cross(a, b) is bit-equal to -cross(b, a) and dot is bit-symmetric (products commute, fixed sum order), norm^2 agrees with dot within 4 eps, and kick and drift by h then -h return within 4*eps*3. tests/sverif.rs::vector_and_stage_order_probes_f64/f32 add exact-value probes. f64 and f32 pass (E10). |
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
| D7.5 | yes | Five SVERIF ignore attributes remain; each names one finding (F6, F7, F8 and two F3 parts, D4.8 and D4.14), and E14 runs them and records the failures. The F5 ignore attribute is removed (E13). |
| D7.6 | yes | E9 suite takes 0.25 s; E10 probe takes 0.02 s. Each test meets the one-minute standing rule and the five-second task limit. |
| D7.7 | yes | E12: `bash tools/gate.sh` at this row exits 0; the XLL harness reports 0 failures with 43 UDFs checked, and the last line is `GATE GREEN`. The Wine runtime failure of E8 did not recur. |
| D7.8 | yes | `git rev-list -1 HEAD -- docs/sverif/dod.md` identifies 72bcefa09ed6f12fac44f3ceb66dc0e57c559691; `git diff-tree --no-commit-id --name-only -r` for that commit lists only dod.md and its required worker notes. dod.md has 114 lines and 104 numbered statements. |
| D7.9 | yes | Changes against the base of this row are limited to docs/sverif/report.md, docs/sverif/followups.md and the required worker-notes file. No line of src/, capi/, wasm/, go/, python/, spec/, tests/fixtures/, tests/common/, tools/oracle/, README.md, PLAN.md or Cargo.toml changed. |

Recheck 1 result (superseded): grade B on 2026-12-06 at ba03c371e68c8b99bc4f9bb05563c423989416bb.

## R3-2 D3 boundary and error matrix (tests only; supersedes the D3 rows above where listed)

All tests are in `tests/sverif.rs::boundary_matrix` and run in f64 and f32. The table `cases` has one row for each of the 35 spec functions; each argument is a slot (scalar, 3-vector, per-body list, per-body triples, or output/scratch triples).

| Id | Result | Test and what it proves | Gap kept |
|---|---|---|---|
| D3.1 | yes | `tests/sverif.rs::boundary_matrix::d3_nonfinite_and_length_matrix_f64`/`_f32`: each component of each input slot set to NaN, +inf, -inf gives `InvalidInput` with that argument name, and no slot changes. `tests/sverif.rs::boundary_matrix::d3_1_unchecked_helpers_both_types`: add, sub, scale, dot, cross, norm, kick and drift pass a nonfinite input on to the result. | — |
| D3.2 | no | `d3_boundary_matrix_both_types`: each input component set to +0, -0, -1, +-smallest subnormal, +-largest finite. Ok must be finite; InvalidInput writes nothing. | F6 (Ok with infinity at MAX). Comparison of Ok values against O is not made in the matrix. |
| D3.3 | yes | `d3_nonfinite_and_length_matrix_*`: each list slot (input, output, scratch) at n-1 and n+1, and the whole system empty, give `InvalidInput` before any write. A wrong length of the first list (`mu`, or `pos` for `min_crossing_time`) is named on the next list, which is the checked order. `closest_pair` with one body gives `InvalidInput("pos")` (`d3_endpoints_both_types`). | — |
| D3.4 | yes | `tests/sverif.rs::boundary_matrix::d3_4_singleton_and_massless_both_types`: exact outcome of each system function with one body and with all masses zero (center and inertia operations NoValue, Jacobi and Wisdom-Holman `InvalidInput("mu")`). `tests/sverif.rs::boundary_matrix::d3_endpoints_both_types`: mixed test-particle system and one-zero-mass merger. | — |
| D3.6 | no | `d3_boundary_matrix_both_types` at the largest finite value of each type. | F6, F7. Paired f32-fails/f64-succeeds fresh stress cases are not added. |
| D3.7 | SKIPPED | `tests/sverif.rs::boundary_matrix::d3_7_competing_faults_both_types`: each pair of input arguments of each function made NaN together names the one checked first, with no write; the compensation buffers come after the KDK inputs. `tests/sverif.rs::boundary_matrix::d3_endpoints_both_types`: wrong-length `pos_c` before `vel_c`. | Pairs that mix a length or domain fault with a nonfinite fault are not enumerated. |
| D3.8 | SKIPPED | `d3_boundary_matrix_both_types`: `to_center_of_mass_frame` NoValue and every InvalidInput write nothing. | F7 shows integrators write before an error; their documented failure state is not audited. |
| D3.9 | SKIPPED | `tests/sverif.rs::boundary_matrix::d3_9_zero_step_both_types`: dt = +0 and -0 keep position and velocity bits for the seven fixed-step integrators, the compensated one and Wisdom-Holman, and a NaN position is still rejected; steps = 0 for the plain integrators and Wisdom-Holman; u32::MAX with dt = 0 for the compositions, Suzuki and Wisdom-Holman. | u32::MAX with dt = 0 is not run for the three leapfrog functions: they have no early return (src/leapfrog.rs loops over `steps`), so the call does not fit the 1 minute test limit. Steps = 0 is not run for the compensated function. |
| D3.10 | yes | `d3_endpoints_both_types`: two and three equal minima, reordered input; exact indices and distance. | — |
| D3.11 | yes | `d3_endpoints_both_types`: root before 0, at 0, inside, at dt, beyond dt; zero relative velocity; dt = 0; negative dt is `InvalidInput("dt")`. | — |
| D3.12 | yes | `d3_endpoints_both_types`: zero combined mass, zero relative speed, zero potential and coincidence give NoValue; massless pairs are skipped. | — |
| D3.13 | yes | `d3_endpoints_both_types`: e = 0, e = 0.5, mu_body = 0, e = 1 - eps accepted; e = 1, e = -eps, a = 0, mu_body < 0, mu_central = 0 named. | — |
| D3.14 | yes | `d3_endpoints_both_types`: r = 0, r > r_crit, both sides of 0.1 r_crit and r_crit (weight and slope continuous within a few eps); r < 0, r_crit = 0 and -0 rejected; mutual Hill a1, a2, mu1, mu_central rejected, zero masses accepted. | — |
| D3.15 | no | `d3_endpoints_both_types`: overlap, contact at dt, zero radius, stationary, receding, just missing, invalid radius_sum and dt pass. | F8 (tangent contact gives None). |
| D3.16 | yes | `d3_endpoints_both_types`: both zero-mass permutations return the other body bit for bit; zero total and MAX+MAX give NoValue; negative and NaN masses named. | — |
| D3.18 | yes | `tests/sverif.rs::boundary_matrix::d3_endpoints_both_types`: hard solves end with a finite state or NoValue in under 5 s. `tests/sverif.rs::boundary_matrix::d3_18_kepler_failure_is_no_value_both_types`: arithmetic overflow gives `NoValue` from `kepler_drift` and through `wisdom_holman`. Loop limit by source read: `universal_anomaly` in src/jacobi.rs runs `for _ in 0..50` and then returns NoValue. | — |
| D3.19 | yes | `d3_endpoints_both_types`: pos_c before vel_c for NaN and wrong length, nothing written; persistence across calls in `fresh_integrators_*`. | — |
| D3.20 | yes | `tests/sverif.rs::boundary_matrix::d3_endpoints_both_types`: bound, hyperbolic, parabolic, radial and no-bound-pair cases. `tests/sverif.rs::boundary_matrix::d3_20_energy_sign_and_candidates_both_types`: the neighbouring speeds on each side of zero energy, a speed that is parabolic only in f32, and the least period of three bound pairs in three orders. | — |

## R2-5 binding evidence (tests only)

| Requirement | Executable evidence | Unresolved case |
|---|---|---|
| D5.3 / D5.12 error kinds | go/cgo/nbodycgo_data_test.go::TestLaterFunctionErrorKinds (16 families, f64 and f32: InvalidInput and not NoValue; zero-mass merge is NoValue) | Not run on this machine: no Go toolchain here. |
| D5.14 wasm shapes | wasm/tests/replay.mjs: wrong argument count gives NbodyError BAD_CALL; negative mass gives NbodyError with status, code and input field; both f64 and f32 | Not run here: the wasm module is built by tools/gate.sh only. |
| D5.2 C pointer matrix | capi/tests/replay_later.rs and tests/sverif.rs (R2-4) | Exhaustive per-function null/overlap/status enumeration remains unresolved. |
| D5.12 fresh-point replay per binding | Existing fixture replay (C, cgo, wasm); pure Go keeps its tolerance bounds (1e-12 f64, 1e-5 f32) | Fresh generated points through ctypes and every binding remain unreplayed. |
| D5.14 supporting items | none new | Declaration-to-probe mapping for every public supporting item remains unresolved. |

## R3-4 binding fresh replay (tests only; F3, D5.2, D5.3, D5.12, D5.14)

| Requirement | Executable probe | State |
|---|---|---|
| D5.12 wasm fresh replay | wasm/tests/replay.mjs, fresh section: all 35 families of tests/sverif/generated/fresh_points.tsv, f64 and f32, bound k eps scale (k = 16 closed forms, row k for stepped families, as tests/sverif.rs); a family without a replay or a table without 35 families fails | Run here: 2504 values in bound, 35 families, 0 kepler_drift library errors. |
| D5.12 wasm bit equality | wasm/tests/replay.mjs fixture section: every function of the module gives the native bits of target/wasm/fixture_results.tsv | Run here: 8265 rows equal, 43 of 43 functions. |
| D5.12 ctypes fresh replay | python/tests/test_sverif.py::test_given_fresh_table_when_every_family_replayed_then_within_bound (f64, f32) and ::test_given_fresh_table_when_mapped_then_every_family_has_a_ctypes_call | Written for all 35 families; runs in tools/gate.sh (Python step). |
| D5.12 C fresh replay | capi/tests/replay_later.rs::fresh_points_replay_through_c_f64 / _f32 | Unresolved: covers momentum, energy, hill_radius only; the other 32 families are listed in FRESH_UNCOVERED. The ctypes probe above calls the same C symbols for all 35 families. |
| D5.12 cgo fresh replay | go/cgo/nbodycgo_data_test.go | Unresolved: no fresh replay written in this task. |
| D5.2 C null/overlap/status per function | capi/tests/replay_later.rs::c_error_contracts_both_types (hill_radius null out) | Unresolved: per-function null and overlap enumeration is not written. |
| D5.14 public supporting items | wasm: functionNames, call, f64/f32 members, STATUS and NbodyError probed by wasm/tests/replay.mjs | Unresolved for C, cgo and ctypes supporting items. |

No library defect was found by the replays that ran.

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

## Documentation fields follow-up (R3-5: F3, D6.1-D6.5, FU-DOC-1, FU-DOC-2, FU-DOC-4)

Method: `cargo test --offline --locked --test sverif -- --nocapture documentation_audit` runs `documentation_audit_core_items_are_inventoried` and `documentation_audit_binding_declarations_are_mapped`. Only `///` doc comments in `src/*.rs` were changed; no code line was changed.

Core items (asserted, not only printed): all 43 public core functions now have the sections `# Units`, `# Domain`, `# Float types` (which names `f32` and `f64`) and `# Errors`. The test fails if the count is not 43 or if any item lacks one of these fields (FU-DOC-1, FU-DOC-2 closed for the core items).

- The eight stage and vector helpers (`kick`, `drift`, `add`, `sub`, `scale`, `dot`, `cross`, `norm`) now have an `# Errors` section that says the function cannot fail (no `Result`, no panic) and, under `Output:`, what it leaves in its output on a nonfinite input or an overflow. `kick` and `drift` also say that entries past the shorter slice stay unchanged. The test asserts both statements for each of the eight.
- The `# Float types` text gives the rounding scale (`T::EPSILON`) and the `f32` range limit; for functions that return `Result`, it points to the `# Errors` section for the nonfinite results that are reported. It states no new tolerance.

Binding declarations (measured and printed per item, FU-DOC-4; not asserted complete):

- C header `capi/include/ricemath_nbody.h`: 87 `rm_nbody_` declarations, each with a comment above it (0 without). The comments are function-name labels only: 87 do not contain the word `unit` and 86 do not contain `error`. Per-declaration units, domain and errors are not documented in the C header.
- Go `go/vector.go` and `go/stages.go` (the eight helpers): 8 of 8 have a comment that states it is unchecked with no errors. `Kick` and `Drift` give units as `L`, `L/t`, `t` symbols (the test looks for the word `unit`, so it lists them).
- Python `__init__.pyi` uses docstrings below each `def`, and wasm uses one dispatch entry point (`call`); neither is mapped by this test. The other Go files are not mapped by this test.

Citation (D6.6, D1.15): no text was read in this follow-up and no citation locator was written; D6.6 and D1.15 stay SKIPPED while the texts are unavailable.

Statement results: D6.1, D6.3 and D6.5 have their core-item part proved by the asserting test above; they stay SKIPPED because the binding declarations (C header, Python, wasm) lack per-item units, domain and errors, and citation status is open. D6.2 and D6.4 stay SKIPPED for the bindings.

## R3-6 O/S agreement, tolerance map and route X map (F3, D2.17, D7.2-D7.4)

O/S command: `python3 -I tools/sverif/fresh_points.py --compare-os` (needs mpmath, numpy, scipy; reads the checked-in TSV, writes nothing, exits 1 when a family exceeds 1e-30 scale). Route O is the mpmath function of tools/oracle (formulas.py; gen_inertia.stated; pair elements of the formulas; gen_kepler_drift.universal; run_integrator at 60 digits). Route S is the Decimal evaluator of fresh_points.py, s_run_integrator (integrators, now both types, not only f64) and gen_kepler_drift.classical. For changeover_weight, changeover_weight_derivative, mutual_hill_radius, merge_pair and linear_collision_time tools/oracle has no callable function, so `--compare-os` holds a separate mpmath route O written in a different algebraic form (expanded polynomial, cbrt, barycentric sum, smaller quadratic root). Both-NaN outputs count as equal; a scale-zero output must be exactly equal.

Measured (this row): 34 of 35 families compared, all within bound; overall max |O-S| / (1e-30 scale) = 1.939e-29 (linear_collision_time), so |O-S| <= 2e-59 scale. Per family max ratio: accelerations 7.3e-30, energy 5.6e-30, virial_ratio 8.0e-30, mutual_hill_radius 1.0e-29, hill_radius 5.9e-30, all others below 6.1e-30; integrators and kepler_drift below 1.1e-30. Not compared: wisdom_holman, which has no route S in tools/oracle (route O only, X by gen_wisdom_holman.independent with scipy); this is the single remaining D2.17 gap.

Findings fixed in the generator during the comparison: virial_ratio S formed mu_i*mu_j as a float product before Decimal (relative error 1e-17); it now multiplies in Decimal. Regeneration leaves the 17-digit TSV values unchanged. Regeneration on this machine changes only the last digits of the scipy X column of the integrator rows (solver noise, within the 0.05 scale X bound), so the TSV is kept as checked in.

Tolerance map (tests/sverif.rs):

| Constant | Spec bound | Index | Scale-zero handling |
|---|---|---|---|
| `K = 16.0` in `within` | O bound 16 eps scale of every closed-form spec (the k of formulas route O) | TSV `index` column; per family the layout of the S evaluator (pos then vel, 3 i + c; tensor 3 a + b) | NaN want requires NaN; scale 0 gives tolerance 0, so the value must be exact (centre of mass of a zero row, clamped changeover derivative, overlap collision time) |
| row `k` in `check_outputs` | k eps scale, k = smallest power of two >= 16 and >= 4 times the float-model error (k_for) | TSV index over flat_state (pos then vel) | scale is max(|r|, |v|) or max(1, ...) for kepler_drift and wisdom_holman, never zero |
| `0.05 * s` in `check_outputs` | route X trajectory check (scipy solve_ivp) | same index | X absent (`-`) skips; scale never zero |
| `1e4 * eps * max(gm, 1)` (kepler_drift return step) | signed reversal of D3.17 | whole state | max(.,1) removes scale zero |
| `5e-3` relative (changeover derivative, both_types) | finite-difference truncation of D4.13 | single value | max(|d|, 1) removes scale zero |

Route X map per spec: gravity (accelerations, energy): X applied, x_accelerations/x_energy, 16 eps scale (E7). invariants (momentum, angular_momentum, center_of_mass): X applied, x_vector, 16 eps scale (E7). Integrators (leapfrog_kdk, leapfrog_dkd, yoshida4, triple_jump6, triple_jump8, leapfrog_kdk_compensated, suzuki4, suzuki6): X applied, x_flow trajectory, 0.05 scale. wisdom_holman: X applied in its generator (independent, scipy), not in the fresh TSV. kepler_drift: not applicable, closed-form universal-variable map has no float64 library counterpart; route S (classical) used instead. timescales, hill, jacobi, encounter, collision/merger, changeover, inertia, pair_elements, frame: not applicable in the fresh table, their X column is `-`; gen_inertia.vector_form and gen_pair_elements.numpy_value give X for fixtures only, and the other closed forms have no NumPy/SciPy routine beyond the same arithmetic as route O.

SVERIF: C 2026-12-07 d6165e12c919dd49b271041ec74aea127f756de0
