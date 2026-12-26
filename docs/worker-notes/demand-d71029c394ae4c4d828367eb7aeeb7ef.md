Plan: fix the two Alpine job scripts in .github/workflows/release-ci.yml so --config values use double quotes, not single quotes; add a test under tests/ that reads the job script, rejects single quotes, and runs each --config value through sh; add CHANGELOG entry. Why: shell strips single quotes so cargo gets a bare path.
- 15:37 tests pass for alpine config; next: CHANGELOG entry, commit
- 15:37 committed 623941dc; lint_standard and focused tests run; stopping.
