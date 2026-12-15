I will resolve the retained Ada gravity and composition formatting findings.
I will preserve the existing implementation and acceptance criteria.
I will inspect the declared Ada checks, run focused verification, and run tools/gate.sh.
Only the affected Ada files and this required work note will change.
Reproduced both gnatformat failures, applied gnatformat to the two affected bodies, and started the focused Ada tests and format check.
Formatting passes. Focused AUnit replay exposed constrained Error assignment in input validation; changed the three validation chains to use mutable Result records and preserve check order.
Input errors now return values. Replay then exposed a route X test mismatch: aligned its bound with tests/common/mod.rs, including the independent route's oracle discrepancy; fixture bounds and values remain unchanged.
All 10 focused AUnit tests pass, including gravity/composition fixture replay in Float and Long_Float. Standalone gnatformat formatted the test body; full gate remains in progress.
Post-format library check and whitespace check pass. The full gate has completed lint checks and is compiling the Rust test targets.
Full gate Rust gravity/composition tests passed, including order, reversal, and both-precision fixture replay; C API replay also passed. Waiting for the remaining gate steps.
The full default-feature Rust suite, C threading replay, and documentation tests pass. The gate is building and testing no_std next.
The no_std tests, rustdoc checks, and microcontroller build passed. Full gate continues through the language binding checks.
Full gate stopped at staticcheck because its default cache is outside the writable sandbox. Rerunning with XDG_CACHE_HOME under target/; no gate or source change is needed for that environment issue.
- 2026-12-15T03:44:10Z launcher: no commit for 61 s; 460 s elapsed. Files changed so far: ada/src/ricemath_nbody-generic_real-composition.adb, ada/src/ricemath_nbody-generic_real-gravity.adb, ada/tests/gravity_checks.adb, docs/worker-notes/demand-44973aef5aa34cd19eb6eac05f083d74.md.
The cache-adjusted gate rerun passes Rust and C checks so far. Waiting for the Go static checker and the remaining binding checks.
The rerun completed Rust, no_std, C smoke, and microcontroller checks. Go lint is now running with the writable cache.
Writable cache resolved staticcheck: Go lint reports zero issues and race tests pass. Gate is running cross builds before its Ada checks.
Go cross builds passed. Gate stopped at its git archive/tar module-copy step with an invalid archive; investigating that environment failure without changing the gate or Go sources.
Confirmed the Git shim corrupts streamed archive bytes: archive-to-file and native Git streaming both produce 54 valid entries. Rerunning the unchanged gate with native Git only for its read-only archive call and the writable cache.
The gate rerun with both environment workarounds is progressing; Rust and C replay checks pass. No further source changes were required.
Native Git fixed the archive step. Ada build and formatting pass; GNATprove proved all 25 checks. Gate skips unavailable gnatcheck and is running AUnit.
Full gate confirms all 10 AUnit tests pass. WebAssembly replay and examples also pass; Python binding build is next.
Python binding lint and native build passed. The gate continues with wheel and package checks; no additional fixes are needed so far.
Python wheel built; 315 package tests and 123 installed-wheel tests passed. Full gate is checking Perl next.
All 197 Perl tests and MATLAB lint checks passed. Gate is running the compiled MATLAB/Octave gateway tests.
MATLAB/Octave documentation, error, basic API, and package-install checks passed. Waiting for its fixture replay and the final gate steps.
MATLAB/Octave replay passed 8,265 rows with zero differences and all shape tests passed. Excel type, formatting, and manifest checks pass; runtime tests are running.
All 18 Excel runtime tests and the add-in build passed. XLL cross-build passed; its lint and harness checks remain.
The gate reached its final Wine harness step, then failed because /run/user/1000 is read-only. Using a private XDG_RUNTIME_DIR in target/ and checking the harness before the final gate run.
Final: Ada formatting, warnings-as-errors build, all 10 AUnit tests, and all 25 GNATprove checks pass. gnatcheck is unavailable. The full unchanged gate passes through Excel and XLL build/lint, but its final Wine harness cannot run: wineserver always writes /run/user/1000/wine, which is read-only; runtime overrides did not resolve it. No test or gate was weakened. Source changes are complete; the remaining validation needs a writable Wine runtime on the gate host.
