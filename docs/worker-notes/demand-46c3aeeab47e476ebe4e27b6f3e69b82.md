Improve the Python user page from the existing documentation and public type stubs.
Keep package behavior, versions, and build settings unchanged.
Add executable documentation checks and verify the page examples against real outputs.
Run the focused checks and the declared project gate before handing in the change.
Read the shared wording, all Python signatures, existing page checks, and gate; added reference and example checks before changing the page.
- 2026-12-13T23:43:17Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-46c3aeeab47e476ebe4e27b6f3e69b82.md, python/tests/test_readme.py.
- 2026-12-13T23:44:18Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/worker-notes/demand-46c3aeeab47e476ebe4e27b6f3e69b82.md, python/tests/test_readme.py.
Built the C library offline; generated page outputs by executing each program. Initial focused checks exposed eight helpers absent from the shared page; added their Python sections without changing shared files.
All 43 function families now have sections and executable examples; page checker passes. Tightening the signature/plain-word test and reviewing exception claims against implementation while the full gate runs.
Focused page and existing PyPI documentation checks pass (66 tests); all 46 example programs have captured output. Corrected overflow and zero-total-mass descriptions during the API review; checking stage length behavior next.
Confirmed both Python implementations reject mismatched stage lengths with plain ValueError; corrected those sections and clarified formulas and inertia fields. Focused checks remain green (66 tests).
Finished the error reference with per-function causes and corrective actions; page tests and the shared checker pass. The full gate is still building/running the existing Rust test suite.
The gate passed page checks, lints, and the default Rust/C tests so far; it continues through the remaining build modes and language bindings. All requested edits are written.
- 2026-12-13T23:50:05Z launcher: no commit for 60 s; 621 s elapsed. Files changed so far: docs/worker-notes/demand-46c3aeeab47e476ebe4e27b6f3e69b82.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
Waiting for the existing no_std test build in the full gate; no additional edits are needed after the focused checks.
Full gate passed no_std tests, documentation, embedded builds and C smoke checks; it has reached Go validation.
Gate stopped at staticcheck because its default cache is read-only. Rerun the unchanged gate with XDG_CACHE_HOME and lint caches inside target/.
The cache-adjusted rerun hit a transient repository-copy race: a codegraph shared-memory file disappeared during the lint self-test. Retrying the unchanged gate; no protected files changed.
The retry passed the lint self-test and default tests; the transient codegraph-copy issue did not recur. Gate continues with writable tool caches.
Writable cache paths resolved staticcheck; Go staticcheck and golangci-lint report zero issues. Gate is running Go race tests and benchmarks next.
Go race tests and benchmarks passed; platform cross-builds are in progress. The completed documentation remains unchanged during validation.
The rerun passed Go cross-builds but stopped at the standalone Go-module tar copy with an invalid-archive error. Inspecting that gate command to identify an environment-only fix.
The git shim truncated the archive to 12 KiB. Checking the system git archive directly; the gate can use the real read-only archive command without any repository edits.
System git produced the complete 552,960-byte archive successfully. Restarted the unchanged gate with system git selected for its read-only git calls and caches under target/.
The system-git gate run passed the page/lint checks again and is progressing through cached tests; no product failures have appeared.
Standalone Go-module checks passed with system git. The full gate is now building WebAssembly before the Python wheel checks.
Gate found README fenced-code formatting differences in the Python formatting step. Applied Ruff to the allowed README, then reran Python lint/format, page checks and the 66 focused tests.
Python lint and formatting are clean after formatting the page; all 66 focused tests and the shared page checker passed. The final gate rerun is progressing through existing tests.
Gate passed WebAssembly replay and Python-wide lint/format checks. It is building the Python extension and wheel before running package tests.
Python extension clippy and debug builds passed. Maturin is building the release wheel offline; no code changes were needed.
The release wheel built successfully and all 359 Python package tests passed, including the new README tests. Fresh-wheel validation is next.
Gate passed fresh-wheel and Perl checks and reached MATLAB/Octave checks. Also ran the README test file directly against the installed wheel to verify its displayed outputs on that backend.
All 51 README checks passed against the fresh installed wheel as well as the source package. MATLAB package-install checks passed; waiting for the remaining gate steps.
The gate is still running MATLAB/Octave numerical replay after its package tests passed. No new edits are pending.
MATLAB/Octave replay completed and Excel tests passed; gate is building the Excel add-in and will finish the remaining native Excel checks.
Excel add-in build and XLL cross-build passed. The gate is running the final XLL lint and harness checks.
Final XLL harness was blocked by Wine trying to create runtime sockets in read-only /run/user/1000. All earlier checks passed. Rerunning with XDG_RUNTIME_DIR in target/ as well as writable caches and system git.
- 2026-12-14T00:09:26Z launcher: no commit for 60 s; 1781 s elapsed. Files changed so far: docs/worker-notes/demand-46c3aeeab47e476ebe4e27b6f3e69b82.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
A focused Wine harness retry still used /run/user/1000 despite XDG_RUNTIME_DIR. Inspecting its launcher to find why the environment setting did not take effect while the gate continues.
The existing launcher already sets a short /tmp runtime directory, but installed Wine still attempts /run/user/1000. This is the only remaining gate blocker; checking installed executable selection without changing project files.
Installed Wine reports version 10.0; its required /run/user/1000 server directory is outside writable paths. Leaving protected paths and the gate unchanged while the final rerun confirms the boundary.
Final rerun again passed Python lint/format, wheel build, and all 359 package tests. Only the environment-blocked Wine harness remains to be confirmed at the end of the gate.
- 2026-12-14T00:12:38Z launcher: no commit for 60 s; 1974 s elapsed. Files changed so far: docs/worker-notes/demand-46c3aeeab47e476ebe4e27b6f3e69b82.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
Waiting for the final MATLAB/Excel steps to finish in the confirming gate run. The Python task is fully written and tested; no protected environment or gate files were changed.
About five minutes remain in the session. Final MATLAB replay passed all 8,265 lines with zero differences; waiting for Excel and the known Wine environment boundary.
Final Excel tests/build and XLL cross-build passed again. Waiting only for XLL lint and Wine, whose runtime directory is outside this sandbox's writable paths.
Finished: documented all 43 function families with 46 measured examples, updated only allowed metadata and README tests, and passed 359 Python tests plus 51 README tests against the installed wheel. Final full gate passed every preceding step but could not run the XLL Wine harness: wineserver cannot create /run/user/1000/wine/server-fc02-147b3934 on the read-only filesystem. GATE GREEN was not reached; no gate or protected-path changes were made.
