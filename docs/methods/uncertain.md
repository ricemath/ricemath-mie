# Methods: uncertain

Symbols: `v` a value; `s` its standard deviation, in the unit of `v`; `0` means exact.

## `Measured::new`

What: make a measured number from a value and a standard deviation.

Steps: reject `s` that is not finite or is below 0 with `UncertainError::BadStdDev` (the input name is
empty; the caller functions fill it in); else store `v` and `s`. The value `v` is not checked here.

Source: definition.

## `Measured::exact`

What: make a measured number with no uncertainty.

Steps: store `v` and `s = 0`. No check.

Source: definition.

## `Measured::*`

The plain accessors `value` and `std_dev`: each returns the stored number, `v` or `s`, unchanged. No check, no error.

Source: definition.
