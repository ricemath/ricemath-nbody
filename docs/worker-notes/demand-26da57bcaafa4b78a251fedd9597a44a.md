# Worker notes, demand-26da57bcaafa4b78a251fedd9597a44a

- Gate failure: "the unpacked package fails its own tests". The packaged test tests/release_ci_crate_folder.rs reads .github/workflows/release-ci.yml and docs/sources/ci-template/release-ci.yml, which the crate does not ship (NotFound).
- Plan: exclude that one test from the crate in Cargo.toml include list (same pattern as the repo_*.rs exclusions). It still runs in the repo gate. No test, job or value is changed.
- Next: edit Cargo.toml, run tests/release_ci_crate_folder.rs in the repo, then commit.
- Done: Cargo.toml excludes tests/release_ci_crate_folder.rs from the crate; the test passes in the repo (2 passed). Gate step not run in full (time limit); the unpacked-package step needs the factory run.
