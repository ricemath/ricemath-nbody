Recheck the existing SVERIF findings against the merged fixes and record reproducible evidence.
Read the repository plan, provenance rules, verification criteria, and current report first.
Run the focused verification tests and retry skipped oracle checks without changing protected implementation paths.
Update only the permitted verification files and run the declared gate with local temporary/cache folders.
Initial inventory: cgo test enabled; fresh replay covers eight functions; root exports still omit later functions. System Python lacks mpmath; retrying the supplied oracle interpreter and starting the full gate.
Focused baseline passes 6/6 in 0.01 s; supplied isolated Python imports mpmath/numpy/scipy. Added failing inventory probes for F3 fresh coverage and F4 root exports; gate is running. An initial guessed oracle module import failed; retry uses actual repository module names.
Both new probes failed as expected: F3 lacks 27 functions in each precision; F4 lacks 16 root exports. Retained them with explicit ignore reasons. All oracle modules import and an in-memory regeneration reproduces 274 numerical rows; generated files remain untouched.
Focused suite now passes with the two documented ignored probes. Strengthened F1 inventory to require F32 counterparts and replaced an empty-energy tautology with an InvalidInput assertion. Applied rustfmt before final gate checks.
Retried the gate after expected red probes and formatting. C later-function replay includes coverage assertions for all 16 families and both precisions; cgo later-function tests compare with pure Go using numeric tolerances, so full D5.12 fresh-point/bit proof remains incomplete.
- 2026-12-07T01:59:40Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-af2a72d5cdd14750ba463e3bc5fcbb91.md, tests/sverif.rs.
Independent 60-digit calls verified all 274 fresh rows against Decimal, O and S: maximum O/S residual 3.4902244e-61 scale; 244 NumPy X rows also pass. C later replay passes 3/3. Report will retain grade B for F3 coverage and F4 root exports, closing F1/F2 only.
- 2026-12-07T02:01:12Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-af2a72d5cdd14750ba463e3bc5fcbb91.md, tests/sverif.rs.
Report now contains all 104 original statement IDs with renewed evidence or explicit unresolved proof. Wrote six bounded follow-up groups for root exports, fresh closed forms, fresh integrators, core coverage, binding evidence and documentation audit; no implementation fix is included.
