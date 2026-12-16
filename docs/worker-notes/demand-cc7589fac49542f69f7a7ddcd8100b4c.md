Run demand-cc7589: fix review finding, gate fails on capi/tests/smoke.c:161-162 (clang-tidy, multiple declarations).
Cause: `HYBRID(double, )` expands to several declarations per statement. Will split them and run tools/gate.sh.
- min 1: reading smoke.c lines 135-170.
- 2026-12-16T06:24:16Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:25:17Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:26:17Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:27:18Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:28:19Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:29:19Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:30:20Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:31:21Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:32:21Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:33:22Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:34:22Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:35:23Z launcher: no commit for 60 s; 757 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:36:25Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:37:25Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:38:26Z launcher: no commit for 60 s; 940 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:39:28Z launcher: no commit for 60 s; 1001 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
- 2026-12-16T06:40:28Z launcher: no commit for 60 s; 1062 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-cc7589fac49542f69f7a7ddcd8100b4c.md.
