# NBODY-MATLAB-3-ERROR-FORMS-AND-FIXTURE-REPLAY

Intent: two-output MATLAB error form (`[r, err]`) and Octave replay of fixture rows with the same bits, codes, and detail fields as the Rust core.

Plan: read AGENTS.md, PLAN.md, the call helper, replay/error tests, and the fixture result format. Then finish `ricemath_nbody_call.m`, `test_errors.m`, and `test_replay.m` so gate stays green. Owner hint allows gen_mex, generated wrappers, and mex_core if the two-output form needs them.

Next: inspect the branch state and the named MATLAB files.
Tried: prior attempt only added test_errors.m and stopped; wrappers are one-output and the MEX throws on every C status. Owner rule R5 allows gen_mex.py, a regenerate of matlab/generated, and mex_core.c so `[out, err]` can return the detail.
Next: change the call helper, the MEX, the generator, then write test_replay.m and run the Octave tests.
- 2026-12-04T18:56:52Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T18:57:55Z launcher: no commit for 61 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T18:58:57Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:00:00Z launcher: no commit for 60 s; 279 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:01:02Z launcher: no commit for 60 s; 341 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:02:03Z launcher: no commit for 60 s; 402 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:03:04Z launcher: no commit for 60 s; 464 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:04:05Z launcher: no commit for 60 s; 524 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:05:05Z launcher: no commit for 60 s; 585 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:06:06Z launcher: no commit for 60 s; 645 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:07:07Z launcher: no commit for 60 s; 707 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:08:09Z launcher: no commit for 60 s; 768 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
- 2026-12-04T19:10:10Z launcher: no commit for 60 s; 890 s elapsed. Files changed so far: docs/worker-notes/demand-d2d34db0d35b48129d09a6feafeb71f8.md.
