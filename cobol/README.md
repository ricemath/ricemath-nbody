# ricemath-nbody for COBOL

COBOL programs call the C library with `CALL STATIC`. The copybooks `copy/RMCONST.cpy` and `copy/RMDETAIL.cpy` hold the status constants and the error detail.

Plain calls are `rm_nbody_hill_radius` and the other functions of the C library. See `tests/byvalue.cob`.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is optional. Plain calls do not change.

The copybook `copy/RMUNCERT.cpy` has one group of entries with names that end in `-U` for each function: `RM-HILL-RADIUS-U`, `RM-CHANGEOVER-WEIGHT-U`, `RM-CHANGEOVER-WEIGHT-DERIVATIVE-U`, `RM-MUTUAL-HILL-RADIUS-U` and `RM-HENON-UNITS-HM86-U`. Fill one value and one std_dev for each input, in the order of the plain function (a std_dev of 0 is an exact input), then call the C function with the ending `_propagate`: COBOL passes the arrays by reference. The example program is `tests/uncertain.cob`, with the plain call first and the uncertain call after it.

### How to read the note

The note field (for example `RM-HILL-RADIUS-NOTE-U`) is 0 when there is nothing to report. A note is not a failure: the status is 0 and the result is complete. The kind is `MOD (note, 256)` (`RM-NOTE-NEAR-LIMIT` is 1: an input is within 2 standard deviations of its limit) and the input is `note / 256`, counted from 1. The call `rm_nbody_note_text` gives the text. A std_dev that is negative, infinite or NaN gives status 6 (`RM-BAD-STD-DEV`). Read the note after every call.
