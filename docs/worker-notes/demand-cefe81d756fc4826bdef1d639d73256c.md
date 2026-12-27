# Worker notes
- Plan: add tools/python/build_sdist.sh (move 3 licence copies out of python/, run maturin sdist, restore in EXIT trap).
- Switch the workflow sdist job to call it; add a test that checks the 3 copies case and a test that fails on direct maturin sdist.
