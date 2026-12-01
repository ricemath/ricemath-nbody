Implement the authorized universal-variable Kepler drift in jacobi with independent generated reference data.
Read the repository plan and contracts, then establish a failing focused Rust test before implementation.
Generate the new data only through the new oracle script; preserve protected shared files.
Run focused tests and the project gate, addressing numerical and lint failures within the task file set.
Established the required red test: cargo test --test kepler_drift fails with unresolved kepler_drift import. Existing checker accepts ../data fixtures; implementing without shared-file edits.
Implemented universal-variable drift and drafted independent O/S/X generator and spec. The packet's absolute oracle Python path is absent; checking available Python packages before generating data.
Found an existing offline oracle environment at /tmp/oracle-venv (mpmath 1.3.0, numpy 2.5.5, scipy 1.18.1); generator records actual versions. Added replay and both-precision property/edge-case tests.
The prescribed 50-update float model does not converge for some long high-eccentricity cases; generator emits NoValue rows for those cases, retaining the fixed method. Running generated replay and lint checks next.
Focused Rust suite passes all five tests in 0.01 seconds, including f32/f64 generated replay and properties. Python lint passes. Proceeding to the complete project gate and final scope review.
Gate has passed fixture integrity, specs, clippy, Python lint and all default-feature tests. Final coverage review found rounded sqrt(2) was only near-parabolic; regenerating e=1 with gm=2 and speed=2 for exact parabolic energy in both types.
Full gate reached GATE GREEN. Exact-parabola regeneration caught a route-X omission of gm in the new generator; corrected the independent ODE and rerunning generation before final gate. Added exact row counts and f32 signed-zero bit check.
Exact-parabola regeneration succeeds, with all O/S/X checks and focused tests passing. Replay covers 228 value/13 error rows in f64 and 234 value/12 error rows in f32. Bound route-X callback parameter for Python lint; final gate follows.
Completed: final tools/gate.sh ends GATE GREEN, including full std/no_std suites, lint, unchanged validation report, documentation and microcontroller build. All requested implementation, generated data, spec and tests are present; the fixed 50-step method's nonconvergence cases are explicit NoValue rows.
