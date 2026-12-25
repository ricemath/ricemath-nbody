# Method notes: measured values (src/uncertain.rs)

A `Measured<T>` holds a value and a standard deviation, both in the unit of the value.

## Measured::new
Definition: builds a measured value. Steps: the value must be finite and the standard deviation finite and at least 0 (`UncertainError`); no other check.

## Measured::exact
Definition: a value with standard deviation 0. No check, no error.

## Measured::value
Definition: returns the stored value.

## Measured::std_dev
Definition: returns the stored standard deviation.
