I will add the exact-number checker, its in-memory cases, the passing Rust scope, and the gate step.
I will preserve library source, fixtures, tests, and lint settings.
I will validate the checker with its self-test, scoped run, and the existing Ruff configuration.
The full gate is reserved for the factory, as required by this session.
The initial rounded-third test failed against a stub as required; the lexical checker and required memory cases are now written, and focused validation has started.
Focused self-tests and Ruff pass. The scope matches the required baseline: 22 passing files, with 49/10/1/2 refused literals in composition/encounter_u/jacobi/uncertain. Gate integration and documentation are written; next I will verify CLI errors and changed paths.
The scoped checker, memory tests, Ruff, shell syntax, gate-step execution, and lint-standard checks pass. In-memory CLI runs verify exit 1 and the exact file/line/literal diagnostic, exit 0 for a fraction, and exit 1 for a missing scoped file without changing source.
Final verification passes: required and additional lexical cases, scoped checker, Ruff, gate-step execution, lint checks, exact 22-file scope audit, unchanged protected paths, and the two-line-only AGENTS.md change. All implementation is complete; the full gate remains for the factory under the session rule.
The full-text AGENTS.md audit encountered abbreviated git-show output; the corrected diff audit passes with exactly two appended lines and only the six authorized task files plus required notes changed. Final self-test, scoped check, Ruff, and whitespace checks pass. Implementation is complete; factory full-gate validation remains.
