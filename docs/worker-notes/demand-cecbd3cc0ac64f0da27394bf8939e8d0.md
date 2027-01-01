Read PLAN.md and AGENTS.md before changing the retained implementation.
Resolve the reported unused import in tools/sverif/split_routes.py.
Run focused checks for the changed generator; leave the full gate to factory validation.
Preserve the existing finding repairs and task acceptance criteria.
Reproduced Vulture's unused _matrix import; postponed annotations now expose its uses. mw-test failed because it passed pytest's --collect-only to cargo; running the focused Rust integration target directly, plus pyright, Ruff and independent O/S comparison.
