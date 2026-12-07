# Worker notes: NBODY-SVERIF-FIX-R3-3-CORE-PROPERTIES

Plan: add both-type (f32/f64) property tests for the listed D4 statements to tests/sverif.rs,
using scale-based bounds; mark failing ones as finding-specific #[ignore] tests; update the
evidence map in docs/sverif/report.md so each listed D4 statement names its test or gap.
Why: finding F3 says these D4 properties lack two-type evidence.

- start: reading AGENTS.md, report.md, tests/sverif.rs.
- read sverif.rs, dod.md D4 rows, API signatures; writing mod r3 in tests/sverif.rs
- 2026-12-07T08:54:56Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md.
- 2026-12-07T08:55:57Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md.
- R3 tests: 15 pass, 2 finding-specific ignored (tangency rounding, tj8 f32 ratio); next: report.md evidence map, fmt, clippy, gate
- report.md rows updated, fmt done; running tools/gate.sh
- 2026-12-07T09:00:28Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md, tests/sverif.rs.
- 2026-12-07T09:01:29Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md, tests/sverif.rs.
- 2026-12-07T09:02:29Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md, tests/sverif.rs.
- 2026-12-07T09:03:30Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md, tests/sverif.rs.
- 2026-12-07T09:04:30Z launcher: no commit for 60 s; 694 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-7ac2d8f977b641eeb7fbdd08383a5bd7.md, tests/sverif.rs.
- gate: GATE GREEN after clippy doc fixes. Done; open gaps listed in report E10 (D4.6, D4.8 tj8 f32, D4.9 energy window, D4.14 tangency, D4.17).
