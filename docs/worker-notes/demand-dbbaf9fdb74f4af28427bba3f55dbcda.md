Read the repository plan and source rules before changing the compatibility checks.
Inspect existing plain API coverage and add source-derived signature and result pins.
Document scalar uncertainty scope and benchmark plain calls without changing library code.
Run focused checks and the declared project gate, recording concrete evidence.
The API has five scalar-only numeric functions; array-taking diagnostics and public Float helpers also need inventory coverage. Existing batch benchmarks provide the three timing candidates. Add read-only Rust snapshot emission with a separate generator, then exercise failure cases before recording the baseline.
- 2026-12-23T09:57:44Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-dbbaf9fdb74f4af28427bba3f55dbcda.md.
Added the read-only snapshot test and explicit generator. The source inventory includes Float helpers, root exports and C declarations; the generator derives the scope table and evaluates the four changeover seam limits at 50 digits. Focused baseline test is running before generation.
Focused compatibility tests pass; clippy required splitting the snapshot evaluator into smaller functions. Recorded release timings for the three existing batch candidates (both float types), including warm-up, sample count and black-box method. Fixing generator formatting before the full gate.
The focused tests pass in std and no_std modes, and the page and lint checks are clean. The full gate has passed prerequisite, package, page, fixture, spec and rustdoc checks and is now building the complete target set. No existing fixture, library implementation or workflow was changed.
Review found tiny finite-difference residuals in the seam slopes despite exact zero limits. Replaced numerical differentiation with analytic polynomial derivatives evaluated by mpmath at 50 digits and regenerated the report. The gate has passed both benchmark harnesses and reached SIMD parity checks.
