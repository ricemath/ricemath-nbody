# SVERIF recheck 1: release 0.1 against docs/sverif/dod.md

Grade: B, the lowest grade of the remaining open findings F3 and F4.
Rechecked on 2026-12-06 against base ba03c371e68c8b99bc4f9bb05563c423989416bb.
This is a verification report; implementation changes belong to follow-up rows.
A passing existing fixture test is evidence for that test, not a substitute for a fresh-point or exhaustive-coverage requirement.

## Findings

- F1 (was C, D5.9): **closed**. `cgo_binding_has_every_function` is enabled and passes. It now checks both the f64 declaration and F32 counterpart for all 16 formerly missing functions. The compiled cgo replay and error tests provide call evidence (E4).
- F2 (was B, missing later-function replay in D5.12): **closed**. `capi/tests/replay_later.rs` replays all 16 later families in both precisions, asserts value/error coverage, and explicitly checks collision/merger errors. E3 passes. The cgo tests replay the later data against pure Go (E4). D5.12 as a whole remains incomplete under F3: fresh binding replay and promised bit equality are separate obligations.
- F3 (B): **open**, verification coverage. The fixed generator and replay cover eight of 35 spec functions, not all functions. The remaining 27 lack fresh rows in both precisions; `fresh_points_cover_every_spec_function` fails with 54 missing function/type pairs. Oracle packages are available now, so missing mpmath is no longer the reason. Remaining SKIPPED statements below identify the narrower numerical, boundary, binding, documentation or source proof still needed. Existing fixtures and successful calls alone do not close them.
- F4 (B, D1.12): **open**. `src/lib.rs` exports 19 numerical spec functions plus Float and Error, not all 35 numerical functions. `root_exports_every_spec_function` fails with 16 missing names: changeover_weight, changeover_weight_derivative, mutual_hill_radius, linear_collision_time, merge_pair, moment_of_inertia, moment_of_inertia_rate, inertia_tensor, pair_semi_major_axis, pair_eccentricity, min_pair_period, kepler_drift, wisdom_holman, leapfrog_kdk_compensated, suzuki4, suzuki6. No implementation was changed.

## Commands and independent evidence

- E1: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed, 2 ignored; 0.01 s after the two failing probes were given finding-specific ignore reasons. The original six-test baseline also passed. The empty-energy assertion now requires InvalidInput rather than accepting either outcome.
- E2: `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored`: both probes fail, listing the F3/F4 gaps above. Each completes in less than 0.1 s. These are acknowledged failures, not a green check.
- E3: `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-nbody-capi --test replay_later`: 3 passed, 0 failed, 0 ignored (15.78 s). Tests are replay_later_functions_f64, replay_later_functions_f32 and explicit_errors_both_types.
- E4: the gate runs `CGO_ENABLED=1 go test -race -count=1 ./...` in go/, including TestLaterFunctionsAgreeWithPureGo and TestLaterFunctionErrorKinds in go/cgo/nbodycgo_data_test.go. Later parity uses numeric tolerances, not bit equality.
- E5: `python3 -I -c 'import mpmath, numpy, scipy'` fails with ModuleNotFoundError for mpmath. Retried with the supplied isolated oracle interpreter: versions 1.4.1, 2.5.5, 1.18.1; all ten tools/oracle/*.py modules import via runpy without running their main functions. No download or source-document access was attempted.
- E6: run tools/sverif/fresh_points.py via runpy under that interpreter with Path.write_text intercepted in memory. Output: `wrote 274 rows`; all lines after the header equal the checked-in TSV. Regenerated header reports mpmath 1.4.1. Computation still uses Decimal at 60 digits; the checked-in header's old missing-mpmath note describes its original environment. Neither generator nor generated TSV was changed.
- E7: at mp.dps=60, parse each fresh row's binary type-rounded inputs; call the same-named tools/oracle/formulas.py function with MP and its s_ counterpart; flatten the returned components using the TSV index. Compare the unrounded values with the Decimal evaluator in fresh_points.py within 1e-30*scale, and the stored oracle within 16*eps*scale. All 274 components pass; maximum O/S difference / scale = 3.4902244e-61; maximum stored-oracle error / (eps*scale) = 0.47266081. Call x_accelerations, x_energy and x_vector for momentum/angular_momentum/center_of_mass: all 244 supported NumPy components also pass 16*eps*scale. The other 30 rows have no X check in this command. No crate or binding is called by these oracle checks.
- E8: final run-local gate result is recorded below after completion. Its workspace tests, no_std tests, doctests, binding tests, lint and fixture-integrity checks are supporting evidence; they do not establish untested exhaustive requirements.

Fresh component counts per precision: accelerations 57, energy 5, momentum 15, angular_momentum 15, center_of_mass 30, min_free_fall_time 5, min_crossing_time 5, hill_radius 5 (137 per type).

## Statements

`SKIPPED` means the full statement is still unproved; partial evidence and the remaining gap are explicit. Every previously listed statement is retained below. F3 owns these coverage gaps unless F4 is named.

| Id | Result | Recheck evidence and remaining gap |
|---|---|---|
