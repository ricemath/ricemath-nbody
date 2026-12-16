# Worker notes

- Plan: no hybrid integrator exists in src/ (only changeover weight, Kepler drift, Wisdom-Holman). Add src/hybrid.rs with two methods (c99 changeover split, dll98 recursive timesteps).
- No root re-export and no spec: that would force changes to bindings and user pages (out of scope). Tests: tests/hybrid.rs with mpmath references (tools/oracle/gen_hybrid.py).
- 1: writing module and generator; next tests.
- 2026-12-16T05:11:45Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/expansion/x12-hybrid-encounter-switching-i.md, docs/worker-notes/demand-bd36f7176cc645b3abf8407cf94dbfcf.md, src/hybrid.rs, src/lib.rs, tests/data/hybrid.tsv, tests/hybrid.rs, tools/oracle/gen_hybrid.py.
- 2026-12-16T05:12:47Z launcher: no commit for 61 s; 395 s elapsed. Files changed so far: docs/expansion/x12-hybrid-encounter-switching-i.md, docs/worker-notes/demand-bd36f7176cc645b3abf8407cf94dbfcf.md, src/hybrid.rs, src/lib.rs, tests/data/hybrid.tsv, tests/hybrid.rs, tools/oracle/gen_hybrid.py.
- 2026-12-16T05:13:48Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: docs/expansion/x12-hybrid-encounter-switching-i.md, docs/worker-notes/demand-bd36f7176cc645b3abf8407cf94dbfcf.md, src/hybrid.rs, src/lib.rs, tests/data/hybrid.tsv, tests/hybrid.rs, tools/oracle/gen_hybrid.py.
- 2026-12-16T05:14:49Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: docs/expansion/x12-hybrid-encounter-switching-i.md, docs/worker-notes/demand-bd36f7176cc645b3abf8407cf94dbfcf.md, src/hybrid.rs, src/lib.rs, tests/data/hybrid.tsv, tests/hybrid.rs, tools/oracle/gen_hybrid.py.
- 2026-12-16T05:16:51Z launcher: no commit for 60 s; 639 s elapsed. Files changed so far: docs/expansion/x12-hybrid-encounter-switching-i.md, docs/worker-notes/demand-bd36f7176cc645b3abf8407cf94dbfcf.md, src/hybrid.rs, src/lib.rs, tests/data/hybrid.tsv, tests/hybrid.rs, tests/sverif.rs, tools/oracle/gen_hybrid.py.
