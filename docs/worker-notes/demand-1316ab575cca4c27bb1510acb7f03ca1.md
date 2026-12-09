# Version 0.1.1 in the whole tree
- Plan: replace the current-version 0.1.0 places with 0.1.1 (history kept), lock files own entries only,
  add a gate check python/pyproject.toml == Cargo.toml version with a self-test, update docs/python-release.md.
- t+1: found places with git grep; next: check version tests, then edit.
- t+4: edited versions, gate check, release doc, tests/version_tree.rs; next: metadata check and gate.
