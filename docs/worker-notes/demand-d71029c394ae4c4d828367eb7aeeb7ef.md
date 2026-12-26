# Worker notes: NBODY-ALPINE-JOB-QUOTES-THE-CORE-PATH
- Plan: check the Alpine job script in release-ci.yml for single quotes, run tests/release_ci_alpine_config.rs, fix the rustfmt diff.
- Lint finding: cargo fmt wants the find(...) chain in tests/release_ci_alpine_config.rs split over lines; the test file is the only thing to change.
- Gate: run only the focused test and fmt check, not tools/gate.sh (time limit).
- fmt fixed; old-form run checked; restored workflow
- focused test 2/2 pass after fmt; clippy checked; committing
