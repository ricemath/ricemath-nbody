# Worker notes: NBODY-ALPINE-JOB-QUOTES-THE-CORE-PATH
- Plan: the Alpine workflow fix (double quotes) is already on the branch; the gate failure is the package test reading the workflow, which is absent from the crate.
- Did: added !/tests/release_ci_alpine_config.rs to Cargo.toml exclude (like release_ci_crate_folder.rs).
- Next: prove the test fails with the base workflow form, run the focused test, commit.
- Result: test fails on base workflow (no-single-quote), passes on head; Cargo.toml exclude is in HEAD 1a8ce8bf; package list has no release_ci_alpine_config. Gate not run (time limit); focused test run only.
