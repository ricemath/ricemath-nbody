Read the plan, repository rules, README guide links, and validation evidence.
Add four to six task guides with public API examples and documented input limits.
Mirror every Rust block in tests/doc_examples.rs and run focused tests and the project gate.
Only guide pages, example tests, and this required work record will change.
Selected the first four README tasks; the new guide synchronization test fails because the pages do not exist yet. Checked domain errors, mutation behavior, and report interpretation before writing examples.
- 2026-12-01T17:41:26Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-2e41288ccd3d45cb9c5d9da5c6f4bb72.md, tests/doc_examples.rs.
Wrote four guides with units, domains, errors, report values, pitfalls, and related links. All seven focused example and synchronization tests pass; next check formatting, lint, links, and the full gate.
The first gate caught example-body formatting drift after rustfmt. Matched the published blocks to the formatted tests and normalized indentation in the comparison; rerunning focused tests and the gate.
All seven focused tests now pass with formatted blocks. Checked every guide link and corrected the README anchor; pages are 63–70 lines. The final full gate is in progress.
Complete: four guides and their executable examples are saved; all local links and diff whitespace checks pass. The full project gate passed, including standard and no_std tests, report comparison, rustdoc, and the microcontroller build, ending GATE GREEN.
