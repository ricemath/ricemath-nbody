I will repair the retained Python type-check findings in the independent verification helpers.
I will preserve the existing numerical methods and generated reference values.
I will run focused lint, generator checks and the relevant Rust tests; the factory runs the whole gate.
Reproduced all 23 reported pyright errors before editing. The first qualified annotations exposed mpmath export aliases; checking direct public type imports next.
Hybrid regeneration reproduced all 10 checked reference rows. The mw-test wrapper selected zero Rust tests and rejected that run; I am using the explicit cargo integration-test target instead. Scalar inputs are now normalized through mp.mpf and matrix operands keep concrete indexing types without lint suppressions.
Final repair uses a structural scalar protocol and type-only matrix declarations, preserving every numerical expression. Pyright and Ruff pass; 76 SVERIF tests and all 35 O/S families pass. Updating the repair ledger and running the final focused checks.
Completed: final pyright reports 0 errors and warnings; Ruff, lint-standard, bibliography and fixture integrity checks pass. SVERIF: 76 passed, 1 documented ignore; 35 independent O/S families and all 10 hybrid rows agree. No whole gate run; factory verification remains.
