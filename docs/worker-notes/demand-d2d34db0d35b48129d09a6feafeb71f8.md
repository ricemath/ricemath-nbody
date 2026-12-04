# NBODY-MATLAB-3-ERROR-FORMS-AND-FIXTURE-REPLAY

Intent: two-output MATLAB error form (`[r, err]`) and Octave replay of fixture rows with the same bits, codes, and detail fields as the Rust core.

Plan: read AGENTS.md, PLAN.md, the call helper, replay/error tests, and the fixture result format. Then finish `ricemath_nbody_call.m`, `test_errors.m`, and `test_replay.m` so gate stays green. Owner hint allows gen_mex, generated wrappers, and mex_core if the two-output form needs them.

Next: inspect the branch state and the named MATLAB files.
