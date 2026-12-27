# Worker notes
- Plan: add tools/python/build_sdist.sh (move 3 licence copies out of python/, run maturin sdist, restore in EXIT trap).
- Switch the workflow sdist job to call it; add a test that checks the 3 copies case and a test that fails on direct maturin sdist.
- 01:29 wrote build_sdist.sh, gate+wheels.yml call it, CHANGELOG, tests/release_ci_sdist_licences.rs; running focused test
- 01:29 focused tests pass (2/2); committing
