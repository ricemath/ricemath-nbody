# Changelog

## Unreleased

<!-- parts -->
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links to them.
- SIMD: the x86-64 AVX2 batch kernels are one `#[target_feature]` loop each, read the slices directly and are now faster than the scalar batch (18 of 18 rows in `docs/benchmarks.md`). Result bits are unchanged.

- C library: the shared library names itself (SONAME on Linux, install name `@rpath/` on macOS), so a program linked with it finds the library where it is installed, not in the build folder. Test: `capi/tests/soname_linux.rs`. No change in `src/`.
- Perl: `perl/LICENSE` has the full text of the Apache License 2.0 (LICENSE-APACHE, unchanged) beside the MIT text, in place of the pointer to the web address; `perl/t/21-dist.t` checks both texts in the distribution LICENSE. No change in `src/`.

- Wheels: `tools/python/stage_licences.sh` copies LICENSE-MIT, LICENSE-APACHE and NOTICE into python/licenses/ before each `maturin build` of `.github/workflows/wheels.yml` (Linux image, macOS, Windows, free-threaded). `tools/python/check_wheel_licences.py FOLDER` checks each wheel's `*.dist-info/licenses/` copies against the root files before the upload; the gate runs both. Test: `tests/repo_wheel_licences.rs`. No change in `src/`.

- Source package: `tools/python/build_sdist.sh OUT_FOLDER` builds the Python source package with `maturin sdist`; it moves the licence copies (LICENSE-MIT, LICENSE-APACHE, NOTICE) out of python/ while maturin runs and puts them back on exit. The gate and the sdist job of `.github/workflows/wheels.yml` both call it, and no workflow job runs `maturin sdist` directly. Test: `tests/repo_sdist_licences.rs`. No change in `src/`.

- Licence: NOTICE ends with the licence texts of the crates that compiled packages contain (`tools/third_party_notices.py`, checked by a gate step); libm is listed as MIT only. The wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE (`license-files`), and the npm package and the C archive carry NOTICE. Test: `tests/third_party_notices.rs`. No change in `src/`.
- CI: the "Test in Alpine" job passes `--config patch.crates-io.ricemath-core.path="vendor/generated/num-core"` with double quotes inside its single-quoted `sh -c` script, because the outer shell removed the single quotes and cargo failed with a TOML parse error. The gate test `tests/release_ci_alpine_config.rs` finds no single quote in that script and runs each `--config` word through `sh`. No change in `src/`; the other jobs are unchanged.
- CI: the platform jobs (native, Alpine and emulated) find the one unpacked crate folder first, check that there is exactly one, and copy `vendor/generated/num-core` into it. Before, `mkdir -p "$LIB_CRATE"-*` created a folder whose name held a star. The gate test `tests/release_ci_crate_folder.rs` runs these lines with `sh`. No change in `src/`.
- CI and gate: the core crate is tested from the unpacked crate package (no python3, node or git); tests of the repository itself (documents, lint, generators, workflows, C header) stay out of the package and run in `tools/gate.sh`. No change in `src/`.
- Rust API change (for release 0.2.0; the package version is unchanged): `uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value goes between the ricemath libraries with no conversion. `uncertain::Fraction` is exported, so `Measured::from_fraction` works. `Measured::new` returns the shared error, which turns into `UncertainError` with `?`; texts and results are the same. `WarningKind` has one more variant (`OutsideCalibration`) and stays non-exhaustive. The `Float` trait has `MeasuredFloat` as a supertrait.
- Tests: touching paths with a non-representable start distance, and near misses, in Rust, Go and Ada (finding F3, D4.14); no reference file or result changed.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` and on tags and pull requests, not on each `task/...` branch push; runs of the same ref cancel each other except for tags and release branches.

- Fixed (findings F6, F7, F8 of `docs/sverif/report.md`; Rust, Go and Ada): `linear_collision_time` reports a path that only touches (smallest distance equals `radius_sum`) as a collision; `moment_of_inertia`, `inertia_tensor`, `moment_of_inertia_rate`, `angular_momentum`, `center_of_mass` and `to_center_of_mass_frame` give `NoValue` when the result is not finite; the fixed-step integrators and `leapfrog_kdk_compensated` give `NoValue` (not `InvalidInput`) on an overflow and leave `pos`, `vel` and `acc` unchanged on any error. Results that were correct keep their bits.

- Gate: when the "Ada: gnatcheck" step fails, it prints each finding (file, line, column and rule text) from `gnatcheck.out`, and it deletes an old `gnatcheck.out` before it runs. No rule, limit or exemption changes.

- Ada: `Hill_Radius` in `Timescales`, with an uncertain overload; the coverage test `tests/coverage_ada_wasm.rs` checks the C header against `ada/` and `wasm/`. The other listed Ada and JavaScript functions were already there (under other names in JavaScript); the pages now say so.
- Rust: `yoshida6`, the seven-stage sixth-order composition of Yoshida (1990), with 7 force calculations per step. Existing functions do not change.
- `yoshida6` in the C library (`rm_nbody_yoshida6`, `_f32`), C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL (replay) and the Excel XLL, with pages and tests against `tests/fixtures/yoshida6.tsv`.
- `yoshida6` in Ada (`Composition.Yoshida6`), WebAssembly and JavaScript (`yoshida6`) and the Excel add-in (`NBODY.YOSHIDA6`), with pages and replay tests against `tests/fixtures/yoshida6.tsv`. Go had it already.
- Python: `wheels.yml` builds a source package that needs no built C library and wheels for free-threaded Python 3.14t; both are artifacts named `extra-*` and are not published.
- Ada: new child package `Timescales` with `Min_Free_Fall_Time`, `Min_Crossing_Time`, `Virial_Ratio`, `Pair_Semi_Major_Axis`, `Pair_Eccentricity` and `Min_Pair_Period`, tested against `tests/fixtures/cases*.tsv` and `tests/data/pair_elements*.tsv`.
- COBOL: `cobol/tests/replaydata64.cob` replays the reference files of `tests/data/` for 13 more C functions (`suzuki4`, `suzuki6`, `kepler_drift`, `leapfrog_kdk_compensated`, `pair_semi_major_axis`, `pair_eccentricity`, `min_pair_period`, `moment_of_inertia`, `moment_of_inertia_rate`, `inertia_tensor`, `linear_collision_time`, `merge_pair`, `wisdom_holman`). The gate runs it. No result changes.
- Fortran: the module `ricemath_nbody` has the 29 procedures that it lacked (`rm_add`, `rm_dot`, `rm_norm`, `rm_kick`, `rm_drift`, the integrators `rm_suzuki4`, `rm_suzuki6`, `rm_wisdom_holman`, `rm_kepler_drift`, `rm_hybrid_c99` and the others), each tested against the reference data in `fortran/test/more.f90`.
- C: the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archives stay baseline.
- R: the package is renamed from `nbody` to `ricemathnbody`, because `nbody` belongs to another author on CRAN. Function names do not change, and no result changes.

- C# binding: `Measured`, `MeasuredResult` and overloads with the same name for `HillRadius`, `ChangeoverWeight`, `ChangeoverWeightDerivative` and `MutualHillRadius`, plus `...Propagate` methods with a correlation matrix. `ErrorKind` has the new kinds `BadStdDev`, `BadCorrelation` and `Unavailable`. Plain calls do not change.

- Guide page `docs/guide/numbers-with-an-uncertainty.md`: plain and uncertain calls side by side, warnings, corners, unavailable outputs and linked inputs; the Rust examples run in `tests/uncertain_guide.rs`. README.md and the language pages link to it. Plain calls do not change.
- Excel add-in and XLL: functions with `_U` at the end (`CHANGEOVER_WEIGHT_U`, `CHANGEOVER_WEIGHT_DERIVATIVE_U`, `MUTUAL_HILL_RADIUS_U`, `HILL_RADIUS_U`) take the inputs, then one standard deviation for each, and give a row: value, std_dev, note. Existing formulas do not change.
- C archives: each archive now includes `include/ricemath_nbody_uncertain.h` beside `include/ricemath_nbody.h`, and the release workflow checks for it.
- C#: the NuGet package `RiceMath.Nbody` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64; `.github/workflows/nuget.yml` builds and replays it and uploads the artifact `nuget-package`; it publishes nothing (`csharp/pack.sh` does the pack, the checks and the replay). The gate packs for this platform and replays against the local package.
- Python and R: the scalar functions in scope accept numbers with an uncertainty under the same name; plain calls do not change (`python/pyrmathnbody/_uncertain.py`, `r/R/nbody.R`).
- JavaScript, Perl and MATLAB: the five scalar functions accept `{ value, stdDev }` records (a struct with `value` and `std_dev` in MATLAB). Plain calls do not change.
- Java: methods with `Measured` arguments and the ending `Propagate` take and return numbers with an uncertainty (`Uncertain`, `UnitSystemUncertain`).

- Go: functions with the ending `U` and `Propagate` take and return numbers with an uncertainty (`go/uncertain.go`).

- Ada: `Measured` overloads of `Changeover_Weight`, `Changeover_Weight_Derivative`, `Mutual_Hill_Radius` and `Henon_Units_Hm86`, with a `Note` and `Image`. Fortran: `rm_hill_radius` also accepts `measured`. COBOL: copybook `RMUNCERT.cpy` with `-U` entries and an example program. Plain calls do not change.

- Pin existing plain Rust and C signatures and scalar result bits; document uncertainty scope and plain call timings.

- The optional `simd` feature selects AVX2 batch kernels at run time. Results keep scalar bits. ARM64 uses NEON kernels.

- Python package `pyrmathnbody`, JavaScript package `@ricemath/nbody`, a C library, and Go, Perl, MATLAB and Octave, and Excel bindings are in this repository.

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. They are in `docs/pages/` too.
- Rust crate: new module `batch` with `changeover_weight_batch`, `changeover_weight_derivative_batch` and `pair_semi_major_axis_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust crate: if a slice has the wrong length, a batch call gives `BatchError` and writes nothing. `batch::batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results.
- Python package `pyrmathnbody` 0.1.2: no change to its functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-24
- Go 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## 0.1.1 (2026-12-08)

- Rust crate `ricemath-nbody` on crates.io.
- Python package `pyrmathnbody` 0.1.1 (2026-12-11) and JavaScript package `@ricemath/nbody` 0.1.1 (2026-12-11) use this version of the library.
- Fixes to the package files and the documentation.

## 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-nbody` on crates.io.

- Direct-sum accelerations with Plummer softening and total energy: `accelerations`, `energy`.
- Invariants and center-of-mass frame: `momentum`, `angular_momentum`, `center_of_mass`,
  `to_center_of_mass_frame`.
- Second-order symplectic leapfrog: `leapfrog_kdk`, `leapfrog_dkd`.
- Symplectic compositions: `yoshida4`, `triple_jump6`, `triple_jump8` (orders 4, 6, 8).
- Jacobi coordinates and their inverse: `to_jacobi`, `from_jacobi`.
- Close-encounter detection: `closest_pair`, `linear_closest_approach`.
- Time and length scales: `min_free_fall_time`, `min_crossing_time`, `hill_radius`, `virial_ratio`.
- All functions work with `f32` and `f64`. The library needs no allocation and no unsafe code, works
  with `no_std`, and its only dependency is `libm`.
- Accuracy is checked against high-precision reference values. The README lists the measured errors.

- R, C#, Excel add-in and Excel XLL: add the tiled and tree accelerations, Henon and physical unit conversion, and the hybrid steps that were missing (R also `henon_units_hm86`).
