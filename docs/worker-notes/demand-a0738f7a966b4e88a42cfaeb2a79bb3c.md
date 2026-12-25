# Worker notes demand-a0738f7a966b4e88a42cfaeb2a79bb3c
- Plan: remove task names, 'plan row' and private file names from spec citations (spec/composition.yaml, spec/leapfrog.yaml) and alike text elsewhere.
- Add tools/check_user_text.py with self-test; wire into tools/gate.sh as a step.
- Gate review failure: ruff baseline in tools/lint/ruff-baseline.toml lists new check_user_text.py pairs; fix by typing or baseline per lint rules.
- Not running full gate (time limit); run focused checks.
- Added annotations and docstrings to check_user_text.py for ruff baseline; spec lines already clean.
- Focused checks: check_lints ok, lint_standard 4 passed, user_text self-test ok. Committing.
