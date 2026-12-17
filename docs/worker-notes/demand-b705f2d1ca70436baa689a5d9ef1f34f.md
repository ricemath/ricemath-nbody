Plan: build src/units.rs (UnitSystem, henon_units_hm86, to_henon_hm86, to_physical, from_physical) as the doc lists.
Fixture from new tools/oracle/gen_units.py (mpmath 60 digits) into tests/data/units.tsv; tests in tests/units.rs.
Then update docs/expansion/x13 (move units to Built; left-out reasons stay). Precedent: tree row did lib.rs edit + gen_tree.py.
- 2026-12-17T15:03:18Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/expansion/x13-tree-gpu-force-methods-unit.md, docs/worker-notes/demand-b705f2d1ca70436baa689a5d9ef1f34f.md, src/lib.rs, src/units.rs, tests/data/units.tsv, tests/units.rs, tools/oracle/gen_units.py.
- 2026-12-17T15:05:19Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/expansion/x13-tree-gpu-force-methods-unit.md, docs/worker-notes/demand-b705f2d1ca70436baa689a5d9ef1f34f.md, src/lib.rs, src/units.rs, tests/data/units.tsv, tests/sverif.rs, tests/units.rs, tools/oracle/gen_units.py.
