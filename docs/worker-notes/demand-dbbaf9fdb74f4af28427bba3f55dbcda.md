Fix the reported Python type errors in the plain API generator.
Preserve the existing API pins and generated documentation behavior.
Run the focused generator checks and the declared project gate.
Reproduced all three Pyright errors; replaced the precision decorator with a scoped context and made seam formatting explicitly return strings. Checking lint, regeneration, and API tests next.
Pyright reports zero errors; Ruff passes. Regeneration leaves both generated files unchanged. Four active API tests pass in 0.31 seconds, and check_pages passes. The full gate is running.
The gate has passed lint, fixture and page validation, SIMD parity including ARM64, and Rust API tests; C and language-binding checks remain in progress.
The gate reached Go lint after passing Rust, C, and Java checks, then Staticcheck could not write its default cache on the read-only filesystem. Rerunning with writable temporary lint caches; no repository gate changes.
The cache-adjusted gate rerun is passing its early checks. Generated data remains unchanged and the requested type fixes are the only code changes.
The second gate has reached Go lint using temporary caches; Rust, C, Java, documentation, no_std, and compatibility checks have passed again.
