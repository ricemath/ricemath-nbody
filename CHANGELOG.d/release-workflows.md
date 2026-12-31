# Release workflows run to their end

- cpan.yml installs cpanm and sets PERL5LIB and PATH; the tag check strips v from both sides and uses basename.
- maven.yml uses actions/setup-java (temurin 25) in each Java job; the named JDK search is gone.
- release.yml fetches the crates of each Cargo.lock folder.
- npm.yml, wheels.yml and nuget.yml were read; no further fault found.
- tests/release_workflows_run_to_end.rs checks the workflows (skips when .github/ is absent).
