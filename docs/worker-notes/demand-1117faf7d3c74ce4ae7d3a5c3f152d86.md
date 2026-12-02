This attempt fixes the Wisdom-Holman generator post-check findings.
I will preserve the numerical method and generated data while correcting typing and simplification issues.
I will reduce added source lines through reuse, run the focused Rust tests, and finish with the project gate.
Reproduced all reported generator diagnostics. The existing implementation and datasets are present; reduction will preserve their behavior.
Focused Rust tests pass (5 tests, 0.23 seconds). Generator diagnostics reduced to numpy finfo typing; existing independent vector force is reusable.
Pyright is clean after callable type annotations and dtype-name finfo lookup. Refactoring duplicate property tests and reusing oracle force evaluation to meet the total line budget.
Property checks now reuse generated states: both precisions test Kepler equivalence and reversal; the energy test reuses the generated giants system. Focused tests pass.
Total task source reduced from 553 to below 400 lines, including Rust tests and spec. Generator rerun is in progress; both Rust property tests pass.
Generator rerun completed successfully for both precisions. All four reported Python tools pass; generated data remains reproducible. Running the full project gate.
Gate rejected compact YAML mappings because the project spec checker requires block entries. Restored the original spec layout; source remains within 400 lines.
Finished: all reported Python tools pass, regenerated data is unchanged, task source totals 400 lines excluding data and required worker notes, and the full gate ended GATE GREEN.
