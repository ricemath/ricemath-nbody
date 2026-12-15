I will read the project rules and existing release workflow patterns.
I will add a failing C archive workflow check before implementing the workflow.
I will document the archive contents and verification commands.
I will run focused tests and the project gate without network or publishing.
Read the gate and existing release workflows; the gate rejects retired macOS hosts, so use the existing native macOS 15 hosts.
- 2026-12-15T09:54:23Z launcher: no commit for 60 s; 188 s elapsed. Files changed so far: capi/tests/c_release_workflow.rs, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
Added the contract tests first; now implementing deterministic archives, native smoke checks and tag-only release upload.
Focused contract tests passed after their initial expected failures; clippy and the full offline gate are running.
Clippy found std::error instead of core::error in test signatures; corrected it. Added pinned Python setup for consistent tomllib and archive support on all runners.
Corrected the test lint issue. Parsed all bash blocks and exercised both tar.gz and zip packers twice; archive bytes remain equal after input timestamp changes.
Exercised the release validation script offline: both tag forms passed, five checksums verified, wrong versions and empty archives failed.
Archive and release-script checks passed. The second full gate run passed linting and is running the regression suite.
Reviewed the final file scope and whitespace checks. No workflow, source or fixture changes are needed while the gate continues.
The gate is still compiling the SIMD test build. All completed checks pass; waiting for the required regression results.
The SIMD build completed and its regression tests are passing, including the checked Rust examples. Waiting for the remaining gate stages.
SIMD regression tests and doctests passed. The gate reached ARM64 checks under QEMU; no further implementation edits are pending.
- 2026-12-15T09:59:38Z launcher: no commit for 60 s; 503 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
ARM64 clippy and QEMU parity tests passed. The gate is now building the workspace test suite, including the new C release workflow tests.
- 2026-12-15T10:01:24Z launcher: no commit for 60 s; 609 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
The workspace run passed all three new workflow tests and the C library unit tests. Existing C documentation example checks are running.
Workspace tests, C fixture replay, concurrent calls and all C documentation examples passed. The gate is running no_std checks before the language bindings.
no_std host tests, rustdoc, the microcontroller build and the C99 smoke test passed. The gate continues through C packaging and language bindings.
The gate stopped at staticcheck because its default cache is read-only. Rust and C checks passed. Rerunning with XDG and golangci-lint caches under target/.
Restarted the unchanged gate with writable cache environment variables. Workflow and lint checks passed again; the rerun is using the existing build outputs.
The cache-adjusted gate rerun passed the Rust and workflow regression checks again. It is finishing the C checks before Go static analysis.
Writable caches resolved the environment failure. Go staticcheck and golangci-lint passed with zero issues; the gate reached Go race tests and benchmarks.
- 2026-12-15T10:08:59Z launcher: no commit for 60 s; 1064 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
Go lint, race tests, benchmarks and cross builds passed. The gate then failed because git archive HEAD go produces an invalid tar stream in this environment; investigating that repository snapshot check.
The archive failure comes from the launcher git shim: its tar checksum is invalid. /usr/bin/git archive produces a valid go/ archive. Rerunning the gate with the system git for read-only operations and the writable caches.
- 2026-12-15T10:10:30Z launcher: no commit for 60 s; 1155 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
The environment-adjusted full gate run is in progress. Implementation files remain unchanged; prior failures were cache permissions and the launcher git archive shim.
The standalone Go module check passed with system git. The gate has reached the Ada and remaining binding checks.
- 2026-12-15T10:13:05Z launcher: no commit for 60 s; 1310 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
Ada proofs and AUnit tests passed, and WebAssembly replay matched native results. The gate is building and testing the Python package next.
Python package tests passed (315 tests), and the fresh wheel installation passed 123 tests. Perl syntax and lint checks are passing.
All 197 Perl tests passed. MATLAB/Octave documentation, error, first-part and package tests passed; fixture replay is running before Excel and XLL.
- 2026-12-15T10:16:38Z launcher: no commit for 60 s; 1523 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-37f42cfabedc4d7b8de4acdb2684d811.md.
MATLAB replay passed all 8265 lines with zero differences, and all 18 Excel tests passed. The gate is on the final XLL cross-build and lint checks.
XLL cross-build and lint passed. Wine failed because /run/user/1000 is read-only; preparing a writable XDG_RUNTIME_DIR for the final full gate run.
Completed the workflow, documentation and regression checks. Final focused tests and action-pin checks pass. Full gate passed all stages before the final Wine harness, which cannot create its server directory under read-only /run/user/1000 despite writable runtime overrides. No release, tag or push was performed.
