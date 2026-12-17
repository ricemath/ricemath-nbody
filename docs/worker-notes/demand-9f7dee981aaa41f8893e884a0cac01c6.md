# NBODY-PERL-TARBALL-TESTS-PASS-WITHOUT-LIBRARY

Goal: make a git-archive of perl/ pass Makefile.PL, distcheck, dist, and make test with library-dependent tests skipping, while tools/gate.sh still runs those tests against the built C library and exits 0. Also fix the timescales field check.

Plan: read the current perl tests, Guard, gate.sh Perl steps, and the timescales mismatch; fix the retained review findings (gate exit 1, perlcritic, pod); prove both criteria with a focused run.

- 2026-12-17T10:17:02Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-9f7dee981aaa41f8893e884a0cac01c6.md.
- 2026-12-17T10:18:02Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-9f7dee981aaa41f8893e884a0cac01c6.md.
- 2026-12-17T10:19:05Z launcher: no commit for 61 s; 214 s elapsed. Files changed so far: docs/worker-notes/demand-9f7dee981aaa41f8893e884a0cac01c6.md.
- 2026-12-17T10:20:37Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: docs/worker-notes/demand-9f7dee981aaa41f8893e884a0cac01c6.md, perl/t/01-smoke.t, perl/t/02-part2.t, perl/t/03-part3.t, perl/t/04-hybrid.t, perl/t/10-replay.t, perl/t/20-docs.t, perl/t/22-pod.t, perl/t/lib/Guard.pm.
