I will inventory the existing guides and README task groups, then add the missing pages and guide index.
I will preserve the existing guide structure and use only claims supported by repository specifications and validation.
I will pair each new Rust example with a public-API test and verify local Markdown links.
I will run the documentation tests and declared project gate before handing in the change.
The README names six guide groups; four pages already exist, so two new pages complete coverage.
CodeGraph status identifies this checkout but reports an empty index; I will not create an index.
- 2026-12-01T18:51:43Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-dfbc9519bcb84499aa5bc1917e49bb5a.md, tests/doc_examples.rs.
The new coverage and link tests fail on the missing index and guide targets, as expected.
I added both remaining pages and the question-to-function index, with measured errors copied from the validation report.
All 11 documentation tests pass, including both new executable examples, README group coverage, and local link resolution.
The first rerun exposed example formatting drift and an index self-link counted as a task group; both checks now pass after corrections.
I am running the declared full gate, including both feature modes, clippy, rustdoc, and fixture verification.
The gate found one clippy single-character-pattern lint in the new link check; I changed the string pattern to a character and reran the gate.
Completed: all six README task groups have indexed guides; no pages remain. All 11 documentation tests pass in both feature modes. The full declared gate finished with GATE GREEN, including clippy, rustdoc, fixture checks, and the microcontroller no_std build.
