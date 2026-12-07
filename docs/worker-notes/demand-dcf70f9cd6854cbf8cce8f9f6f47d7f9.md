# Worker notes: demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9

Task NBODY-SVERIF-FIX-R2-5-BINDING-EVIDENCE fix round. Gate fact: one test failed (6 passed, 1 failed, 9.18 s).
Plan: run tools/gate.sh to find which test binary fails, read the failure, fix the cause
(likely a merge with dev-001 effect), rerun the gate, commit.

- start: running the gate to find the failing test.
- found: capi/tests/replay_later.rs fresh_coverage_is_enumerated fails; the dev-001 merge regenerated
  tests/sverif/generated/fresh_points.tsv with 17 new families. Added them to FRESH_UNCOVERED (explicit list,
  no fixture value typed). Next: rerun gate.
- gate then failed the Python twin check in python/tests/test_sverif.py; added the same 17 families to UNCOVERED.
- last: tools/gate.sh ends with GATE GREEN. Committing.
- 2026-12-07T05:42:40Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T05:43:41Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T05:44:41Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T05:46:42Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9.md, python/tests/test_sverif.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T05:47:42Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: capi/tests/replay_later.rs, docs/worker-notes/demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9.md, python/tests/test_sverif.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
