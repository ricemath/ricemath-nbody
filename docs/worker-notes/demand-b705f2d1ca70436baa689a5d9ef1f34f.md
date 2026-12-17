Plan: build src/units.rs (UnitSystem, henon_units_hm86, to_henon_hm86, to_physical, from_physical) as the doc lists.
Fixture from new tools/oracle/gen_units.py (mpmath 60 digits) into tests/data/units.tsv; tests in tests/units.rs.
Then update docs/expansion/x13 (move units to Built; left-out reasons stay). Precedent: tree row did lib.rs edit + gen_tree.py.
