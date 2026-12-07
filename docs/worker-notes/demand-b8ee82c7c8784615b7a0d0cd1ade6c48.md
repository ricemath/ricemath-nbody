I will inspect the existing C and cgo replays for the 16 later functions.
I will preserve the tests-only scope and leave root re-exports to their own row.
I will check retained review claims against the current tree and add missing coverage where needed.
I will run focused replay tests and the declared tools/gate.sh before handing in the change.

Existing C replay covers all families; focused test is compiling. I found missing route-X checks and a tally that conflates InvalidInput with NoValue; I will tighten those and add cgo error checks without changing product files.
Both original and tightened C replays pass (3 tests, about 12 seconds). Added cgo InvalidInput checks for all 16 functions and a massless-merge NoValue check in both precisions; release binding build is in progress.
The full gate has passed prerequisites, formatting, clippy, and lint checks and is building workspace tests. The focused cgo run is still compiling; gofumpt and goimports report no changes.
Focused cgo tests pass, including the new error-kind matrix (0.217 seconds). Diff inspection confirms only replay tests and this required work note differ from the declared base; the full gate is still running workspace builds/tests.
Workspace tests all pass, including the expanded C replay (12.19 seconds), and the validation report matches. The gate has moved to no_std checks; no implementation or fixture change is needed.
- 2026-12-07T01:22:58Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-b8ee82c7c8784615b7a0d0cd1ade6c48.md, go/cgo/nbodycgo_data_test.go.
The gate passed Rust/no_std/docs/C checks but staticcheck failed because its default cache is read-only. I will rerun the unchanged gate with XDG_CACHE_HOME and lint caches redirected to the writable target directory.
The gate rerun uses writable caches and has passed lint and reached the expanded C replay again. Focused tests remain green; remaining work is the unchanged gate's binding and cross-build checks.
Writable cache overrides resolved the environment failure: staticcheck and golangci-lint pass with zero issues. The full gate is now running Go race tests and benchmark smoke checks.
- 2026-12-07T01:26:00Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-b8ee82c7c8784615b7a0d0cd1ade6c48.md, go/cgo/nbodycgo_data_test.go.
Go race tests and benchmark smoke checks pass, including cgo (3.641 seconds under the race detector). Cross-platform Go builds are in progress; no code changes have been needed after the first focused checks.
Cross-platform Go builds pass. WebAssembly builds/types and 8,265 fixture-row bit comparisons pass across 43 functions; the gate is now checking the Python binding before the remaining language wrappers.
Python passes 264 tests and Perl passes 150 checks. MATLAB lint and gateway compilation pass; Octave has passed docs/errors/package checks and is running its replay.
- 2026-12-07T01:29:31Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-b8ee82c7c8784615b7a0d0cd1ade6c48.md, go/cgo/nbodycgo_data_test.go.
MATLAB completed: 8,265 replay lines, zero differences, no missing cases. Excel type/lint/build checks are now running; the task diff remains limited to tests and the required note.
Excel passes 17 tests and its add-in build. XLL cross-build/import/lint checks pass; the final Wine harness is running before the gate completion line.
The gate reached its final Wine harness but wineserver could not create its default runtime directory on a read-only filesystem. I will rerun with XDG_RUNTIME_DIR in target as well as the writable cache overrides; all preceding checks passed.
- 2026-12-07T01:32:02Z launcher: no commit for 60 s; 847 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-b8ee82c7c8784615b7a0d0cd1ade6c48.md, go/cgo/nbodycgo_data_test.go.
The final gate attempt uses writable cache and runtime directories. Rust/C replay/no_std and Go lint/race checks pass again; only validation is being repeated to obtain the required final gate line.
The last gate rerun again passes WebAssembly, Python (264 tests), and Perl (150 checks). MATLAB checks are in progress, followed by Excel and the runtime-corrected Wine harness.
MATLAB package checks pass again and its replay is still running. No new failure has appeared; I am preserving the completed tests-only diff while the full gate finishes.
- 2026-12-07T01:35:34Z launcher: no commit for 60 s; 1059 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-b8ee82c7c8784615b7a0d0cd1ade6c48.md, go/cgo/nbodycgo_data_test.go.
MATLAB again reports 8,265 lines with zero differences; Excel again passes all 17 tests and its build. XLL lint and the final Wine harness remain before the final gate result.
The final Wine harness still fails before execution: wineserver cannot mkdir /run/user/1000/wine/server-802-15a0875 (read-only filesystem), even with XDG_RUNTIME_DIR set. The runner already supplies a private /tmp runtime, so changing the replay tests cannot resolve this environment limitation.
Finished: C replay checks O/X tolerances in both precisions and separately requires InvalidInput/NoValue coverage; cgo checks InvalidInput for all 16 functions plus NoValue. Focused C and cgo tests, workspace/no_std/lint checks, and all gate stages preceding actual Wine execution pass. tools/gate.sh cannot reach GATE GREEN on this machine because the XLL Wine harness cannot start; product files, fixtures, and gate remain unchanged.
