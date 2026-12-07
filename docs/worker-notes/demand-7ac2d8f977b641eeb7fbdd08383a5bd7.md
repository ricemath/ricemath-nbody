# Worker notes: NBODY-SVERIF-FIX-R3-3-CORE-PROPERTIES

Plan: add both-type (f32/f64) property tests for the listed D4 statements to tests/sverif.rs,
using scale-based bounds; mark failing ones as finding-specific #[ignore] tests; update the
evidence map in docs/sverif/report.md so each listed D4 statement names its test or gap.
Why: finding F3 says these D4 properties lack two-type evidence.

- start: reading AGENTS.md, report.md, tests/sverif.rs.
- read sverif.rs, dod.md D4 rows, API signatures; writing mod r3 in tests/sverif.rs
