# ricemath-nbody for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

COBOL programs call the C library with `CALL STATIC`. The copybooks `copy/RMCONST.cpy` and `copy/RMDETAIL.cpy` hold the status constants and the error detail.

Plain calls are `rm_nbody_hill_radius` and the other functions of the C library. See `tests/byvalue.cob`.

## Functions checked against reference data

COBOL has no wrapper layer: each C function is called with `CALL STATIC`, so the C name (`rm_nbody_` and the name) is the COBOL name. `tests/replaydata64.cob` calls these functions on the rows of `tests/data/` and `tests/fixtures/systems.tsv`, with the tolerance `k * eps * scale` of each row, and checks the error kind of the error rows: `suzuki4`, `suzuki6`, `kepler_drift`, `leapfrog_kdk_compensated`, `pair_semi_major_axis`, `pair_eccentricity`, `min_pair_period`, `moment_of_inertia`, `moment_of_inertia_rate`, `inertia_tensor`, `linear_collision_time` (the result is the flag `present` and the time), `merge_pair` and `wisdom_holman`. `cobol/tools/make_data_replay.py` turns the files into the binary file `target/cobol/data64.dat`; it types no value.

A call with several results writes them to one array or to several fields, as in `tests/replaydata64.cob`: `kepler_drift` gives 6 values (position, then velocity), `inertia_tensor` 9 values and `merge_pair` 7 values (mu, position, velocity). Status 0 is success; any other status is `kind + 256 * (k + 1)`.

Not yet in COBOL (open): `dot`, `sub`, `norm`, `kick`, `drift`, `accelerations_tiled_nhp07`, `accelerations_tree_bh86`, `hybrid_c99`, `hybrid_dll98`, `to_physical`, `from_physical`, `to_henon_hm86`, and the `_f32` forms of all functions.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is optional. Plain calls do not change.

The copybook `copy/RMUNCERT.cpy` has one group of entries with names that end in `-U` for each function: `RM-HILL-RADIUS-U`, `RM-CHANGEOVER-WEIGHT-U`, `RM-CHANGEOVER-WEIGHT-DERIVATIVE-U`, `RM-MUTUAL-HILL-RADIUS-U` and `RM-HENON-UNITS-HM86-U`. Fill one value and one std_dev for each input, in the order of the plain function (a std_dev of 0 is an exact input), then call the C function with the ending `_propagate`: COBOL passes the arrays by reference. The example program is `tests/uncertain.cob`, with the plain call first and the uncertain call after it.

### How to read the note

The note field (for example `RM-HILL-RADIUS-NOTE-U`) is 0 when there is nothing to report. A note is not a failure: the status is 0 and the result is complete. The kind is `MOD (note, 256)` (`RM-NOTE-NEAR-LIMIT` is 1: an input is within 2 standard deviations of its limit) and the input is `note / 256`, counted from 1. The call `rm_nbody_note_text` gives the text. A std_dev that is negative, infinite or NaN gives status 6 (`RM-BAD-STD-DEV`). Read the note after every call.
