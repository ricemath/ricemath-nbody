Check existing C number forms against the task and central index.
Add missing generated forms, focused tests, and cross-language exclusions if needed.
Run focused checks only; full gate belongs to factory merge tests.
Existing f32 exports found; ratio/i64 generator absent. Implement fixed-size conversions and document unbounded-array exclusions.
- 2026-12-31T23:17:43Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: capi/tests/number_forms.rs, docs/worker-notes/demand-a8f2e7cf4d6247fda38931439fc1e6ef.md, tests/api_names.rs.
Generator now writes explicit exports and main-header ratio declarations. First compile exposed fixed-array output pointer shapes; fixing casts and generating example tests.
Generated bounded exports, central-example tests, C pages, and language exclusions. Checking coverage, compiler diagnostics, and strict lint now.
Header generation and fixed-output casts corrected. Central examples now compile; strict Python lint reduced to eight findings.
45 focused tests passed before broadening invalid-input checks to every new export. Added C# reader exclusions; running API, page, fixture, and lint checks.
Python lint is clean. Generated edge checks reject precision loss and zero denominators across all 22 new exports. Final focused checks and release ABI build are running.
Kotlin coverage passed; C clippy clean and 62 focused tests passed before adding signed-ratio and pointer-validation edge tests. Final lint and ABI checks next.
Swift and Kotlin coverage pass. C# coverage found the Henon plain name lives in the extension header; fixed its base-name lookup across all headers. PHP page needs the explicit local-library override.
Final fixes: extension-header base lookup in documentation tests, and exact bit construction for 2^63 test input. Re-running workspace lint, no_std lint, and focused suites.
Final language checks passed: Swift coverage, Kotlin coverage, C# suite, PHP coverage/page, and all header-reading generators. The optional no-default-features all-targets check exposes an existing missing Vec import in CAPI unit tests; verifying the no_std library separately without changing that unrelated test.
All implementation and tests written. Full gate intentionally deferred to factory under session rules; final focused verification recorded in the response.
Finished: generated exports, docs, and cross-language exclusions complete; workspace/default-feature lint, no_std library lint, generators, and focused tests verified. Full gate is reserved for factory merge tests.
