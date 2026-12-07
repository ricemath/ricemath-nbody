# Worker notes: demand-1fb12b6b7e2e44c6a71c4fdefbac44c1 (NBODY-SVERIF-FIX-R2-5-BINDING-EVIDENCE, fix round 2)

Plan: the gate reports 1 failing test in a 7-test binary (6 passed, 1 failed). The previous round failed on
`fresh_coverage_is_enumerated` in `capi/tests/replay_later.rs` after a dev-001 merge added fresh families.
I will run that test binary, find the failing test, and fix it the same way if the cause is the same
(new families from the merge), without typing fixture values. Then run tools/gate.sh.

- Started: running capi replay_later tests.
- Cause: fresh_coverage_is_enumerated failed; the dev-001 merge (fresh integrators) added 10 families to
  fresh_points.tsv (kepler_drift, leapfrog_dkd/kdk/kdk_compensated, suzuki4/6, triple_jump6/8, wisdom_holman, yoshida4).
- Fix: listed them in FRESH_UNCOVERED (capi/tests/replay_later.rs) and UNCOVERED (python/tests/test_sverif.py). Test passes; next: full gate.
