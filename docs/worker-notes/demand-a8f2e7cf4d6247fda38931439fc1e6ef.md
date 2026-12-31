I will resolve the author post-check finding in the C number-forms generator.
I will verify that REASON is unused before removing it.
I will run generator freshness and focused lint checks, without running the whole gate.
Removed the unused REASON constant; generator freshness passes. Vulture also reports header_section, which is a separate cross-file-use check; focused C tests are running.
The initial mw-test selection collected zero tests; rerunning with --full and the C package passed 38 focused tests. Generator checks, Ruff, rustfmt, C-package Clippy, and lint-standard checks pass.
Completed the unused-constant correction. All 47 focused C tests pass, including both fixture replay targets; generated outputs remain unchanged and focused lint checks pass. The full gate remains for factory execution as instructed.
