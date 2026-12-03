I will fix the reported typing and function-count findings in the Python fixture replay test.
I will preserve the existing replay behavior and its exact bit and error-detail checks.
I will run the focused Python checks and the declared project gate, recording results here.
Reused test_part2._flat, removing the duplicate helper and its float(object) typing error; ruff check, format check, and pyright pass. Running the full Python test set and project gate next.
The Python suite ran in 1.66 seconds: 146 passed, 2 failed because 22 replay functions lack Python bindings in the checkout. The AST counted 13 functions after the first reuse; inlined the small error check to reach 12 while preserving all assertions. The gate is still running.
Kept checked_error as a helper to satisfy Ruff and Pyright; combined package-callable assertions into test_every_function_covered instead. Final replay function count is 12; Ruff and Pyright are clean. Missing Python bindings require clarification of the packet's tests-only scope; no package source changed.
Final focused suite: 145 passed, 2 failed in 1.25 seconds, both failures caused by the 22 missing Python bindings. Gate passed Rust/no_std/C checks but stopped at staticcheck's read-only global cache; rerunning with XDG_CACHE_HOME under target to avoid that environmental failure.
