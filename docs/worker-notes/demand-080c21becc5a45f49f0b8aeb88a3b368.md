Plan: read PLAN.md and the existing doc example checks, then build examples from code/spec-backed APIs.
I will add the page and README link within the assigned paths, following the repository's parts workflow if required.
I will run the focused page check and related Rust checks, avoiding the long full gate per the session instructions.
- 2026-12-31T07:18:11Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-080c21becc5a45f49f0b8aeb88a3b368.md.
Added three examples across gravity, integration and encounter checks, with Python mirrors and page output checks.
The README now links to the page; next I will run the focused Rust example tests and correct any observed output.
- 2026-12-31T07:20:41Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: CHANGELOG.d/worked_examples.md, README.md, docs/pages/examples.md, docs/worker-notes/demand-080c21becc5a45f49f0b8aeb88a3b368.md, tests/doc_examples.rs.
Focused Rust example tests, fmt, clippy, page validation, parts validation and diff whitespace checks passed.
The full doc_examples target has an existing link-resolution failure that persists without the new README line; the full gate was intentionally not run per session limits. Final state is ready for the factory gate.
