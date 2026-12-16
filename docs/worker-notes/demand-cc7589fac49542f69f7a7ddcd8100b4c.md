Run demand-cc7589: fix review finding, gate fails on capi/tests/smoke.c:161-162 (clang-tidy, multiple declarations).
Cause: `HYBRID(double, )` expands to several declarations per statement. Will split them and run tools/gate.sh.
- min 1: reading smoke.c lines 135-170.
