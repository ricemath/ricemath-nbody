Read PLAN.md and AGENTS.md before changing the retained implementation.
Resolve the reported unused import in tools/sverif/split_routes.py.
Run focused checks for the changed generator; leave the full gate to factory validation.
Preserve the existing finding repairs and task acceptance criteria.
Reproduced Vulture's unused _matrix import; postponed annotations now expose its uses. mw-test failed because it passed pytest's --collect-only to cargo; running the focused Rust integration target directly, plus pyright, Ruff and independent O/S comparison.
Focused SVERIF passed 76 tests with one retained ignored order-ratio probe; O/S comparison passed all 35 families. Ruff initially required unquoting Scalar returns after postponing annotations; corrected those annotations and reran Ruff and pyright. No numerical operations changed.
Finished the retained unused-import repair and documented before/after evidence in followups.md and a dedicated changelog part. Pyright, Ruff, lint-policy and focused SVERIF checks passed; full gate remains for the factory. No other retained finding is claimed newly closed.
