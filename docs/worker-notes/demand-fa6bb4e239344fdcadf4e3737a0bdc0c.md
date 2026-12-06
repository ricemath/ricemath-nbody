Inspect the existing XLL documentation change and its C line budget.
Reduce duplication within the authorized files while preserving document and example checks.
Run focused checks and the declared gate; record results and any host limitations.
Found an inline copy of replay.c in harness.c; restored the existing include to remove 153 duplicate lines without changing replay logic.
Gate reached lint standard v1: restoring replay.c exposed the one-exception baseline; checking whether docs.c needs a separate suppression. Focused link needs Rust native-static-libs rather than the fallback libraries; Wine also hits a read-only runtime path.
Kept the inline replay to honor the fixed exception baseline; reused invoke_SHAPE helpers in docs.c and reflowed prose to cut the total line budget. Corrected a truncated git-shim read using the system git binary.
Reduced the complete task diff to 381 added lines including notes (229 C lines); GCC -Werror build passes. The gate is running; checking XLL lint and the Wine runner next.
GCC, clang-tidy, cppcheck and both Wine runner regression tests pass. README differs by exactly one bullet; documentation reflow preserves all words. Actual Wine harness is blocked by the read-only /run/user/1000/wine directory.
Full gate passed Rust checks and C smoke tests, then stopped at staticcheck writing its read-only home cache. Rerunning with XDG_CACHE_HOME under target to keep generated caches in the checkout.
The rerun passes lint standard v1 with its unchanged one-exception baseline. The actual Wine runner still cannot create /run/user/1000/wine even with a workspace cache; no protected paths changed.
- 2026-12-06T16:52:45Z launcher: no commit for 60 s; 399 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-fa6bb4e239344fdcadf4e3737a0bdc0c.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Workspace cache resolved staticcheck; gate now passes Go lint and has reached Go race tests. Rust standard and no_std tests, doctests and C checks passed again.
Go race tests and benchmarks passed; gate is building the Go platform matrix with the workspace cache. XLL focused checks remain green apart from the blocked Wine execution.
- 2026-12-06T16:55:25Z launcher: no commit for 60 s; 559 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-fa6bb4e239344fdcadf4e3737a0bdc0c.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Go platform builds and WebAssembly replay passed (8265 rows); Python binding tests passed (264 tests). Gate has reached Perl lint and formatting.
- 2026-12-06T16:57:01Z launcher: no commit for 60 s; 656 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-fa6bb4e239344fdcadf4e3737a0bdc0c.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Perl tests passed (150 tests); MATLAB generation and lint checks passed, and Octave package checks reached their passing result. Waiting for the remaining gate steps.
Octave fixture replay passed: 8265 lines, zero differences, all three replay tests passed.
Excel lint, build and all 17 Node tests passed; gate XLL cross-build and DLL import checks passed. Gate is running XLL clang-tidy/cppcheck before the blocked Wine step.
Finished: budget fix complete, 395 total added lines including this record and 229 C lines. Full gate passed through XLL build/import/lint and runner tests, then exited 1 because Wine cannot write /run/user/1000/wine; GATE GREEN was not reached. No git writes or protected-path changes made.
