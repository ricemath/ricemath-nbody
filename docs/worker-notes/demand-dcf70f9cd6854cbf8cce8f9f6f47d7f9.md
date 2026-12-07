# Worker notes: demand-dcf70f9cd6854cbf8cce8f9f6f47d7f9

Task NBODY-SVERIF-FIX-R2-5-BINDING-EVIDENCE fix round. Gate fact: one test failed (6 passed, 1 failed, 9.18 s).
Plan: run tools/gate.sh to find which test binary fails, read the failure, fix the cause
(likely a merge with dev-001 effect), rerun the gate, commit.

- start: running the gate to find the failing test.
- found: capi/tests/replay_later.rs fresh_coverage_is_enumerated fails; the dev-001 merge regenerated
  tests/sverif/generated/fresh_points.tsv with 17 new families. Added them to FRESH_UNCOVERED (explicit list,
  no fixture value typed). Next: rerun gate.
