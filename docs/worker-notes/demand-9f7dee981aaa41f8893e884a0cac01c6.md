# NBODY-PERL-TARBALL-TESTS-PASS-WITHOUT-LIBRARY

Goal: make a git-archive of perl/ pass Makefile.PL, distcheck, dist, and make test with library-dependent tests skipping, while tools/gate.sh still runs those tests against the built C library and exits 0. Also fix the timescales field check.

Plan: read the current perl tests, Guard, gate.sh Perl steps, and the timescales mismatch; fix the retained review findings (gate exit 1, perlcritic, pod); prove both criteria with a focused run.

