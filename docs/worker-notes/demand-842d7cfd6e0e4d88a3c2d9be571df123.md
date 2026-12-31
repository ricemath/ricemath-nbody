I will add the exact-number checker, its in-memory cases, the passing Rust scope, and the gate step.
I will preserve library source, fixtures, tests, and lint settings.
I will validate the checker with its self-test, scoped run, and the existing Ruff configuration.
The full gate is reserved for the factory, as required by this session.
The initial rounded-third test failed against a stub as required; the lexical checker and required memory cases are now written, and focused validation has started.
Focused self-tests and Ruff pass. The scope matches the required baseline: 22 passing files, with 49/10/1/2 refused literals in composition/encounter_u/jacobi/uncertain. Gate integration and documentation are written; next I will verify CLI errors and changed paths.
