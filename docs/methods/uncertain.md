# Method notes: measured values (src/uncertain.rs)

A `Measured<T>` holds a value and a standard deviation, both in the unit of the value.

## Measured::new
Definition: builds a measured value. Steps: the standard deviation must be finite and at least 0 (else `UncertainError::BadStdDev`); the value is not checked.

## Measured::exact
Definition: a value with standard deviation 0. No check, no error.

## Measured::value
Definition: returns the stored value.

## Measured::std_dev
Definition: returns the stored standard deviation.
