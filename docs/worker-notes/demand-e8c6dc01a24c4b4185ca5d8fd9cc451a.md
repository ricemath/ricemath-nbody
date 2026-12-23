# Worker notes demand-e8c6dc01a24c4b4185ca5d8fd9cc451a
- Plan: speed up src/gravity.rs accelerations by computing 4 pairs at once, sums added in the same order, so bits do not change.
- Add a copy-of-old-code bit-equality test (f32/f64, special values) in tests/, time benchmark before/after, record in docs/benchmarks.md, update docs/pages/functions.md and CHANGELOG.md.
- Blocked 4-pair code in src/gravity.rs; bit tests pass (tests/gravity_four_pairs.rs). Next: timing, docs, gate.
- Blocked version measured slower (1.3-1.5x); reverted src/gravity.rs; documented in docs/benchmarks.md. Running gate next.
- 2026-12-23T10:16:50Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/benchmarks.md, docs/worker-notes/demand-e8c6dc01a24c4b4185ca5d8fd9cc451a.md, src/gravity.rs, tests/gravity_four_pairs.rs.
- 2026-12-23T10:17:51Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/benchmarks.md, docs/worker-notes/demand-e8c6dc01a24c4b4185ca5d8fd9cc451a.md, src/gravity.rs, tests/gravity_four_pairs.rs.
- 2026-12-23T10:18:51Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: docs/benchmarks.md, docs/worker-notes/demand-e8c6dc01a24c4b4185ca5d8fd9cc451a.md, src/gravity.rs, tests/gravity_four_pairs.rs.
- 2026-12-23T10:19:52Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: docs/benchmarks.md, docs/worker-notes/demand-e8c6dc01a24c4b4185ca5d8fd9cc451a.md, src/gravity.rs, tests/gravity_four_pairs.rs.
- 2026-12-23T10:20:53Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: docs/benchmarks.md, docs/worker-notes/demand-e8c6dc01a24c4b4185ca5d8fd9cc451a.md, src/gravity.rs, tests/gravity_four_pairs.rs.
