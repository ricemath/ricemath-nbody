# C library

The C ABI uses caller-owned arrays and optional error details. See the
[full C page](../docs/c-api.md) for all calls.

## Number types

The catalog is [C number forms](../docs/c-number-forms.md), generated from
`docs/number-forms.tsv`. A dash in that list creates no new form. Native `_f32`
calls take and return `float`. For example,
`rm_nbody_changeover_weight_f32(1.0f, 1.0f, &out, NULL)` writes `1.0f`.

`rm_ratio` holds `int64_t num` and `int64_t den`. `_ratio` takes this type for
real scalar inputs and pointers to three ratios for fixed input vectors.
The present catalog labels these forms rounded: a fraction is rounded once to
`double`, and the result stays `double`, as in the plain call. For example,
`rm_nbody_changeover_weight_ratio((rm_ratio){1, 2}, (rm_ratio){1, 1}, &out, NULL)`
writes the same double as `rm_nbody_changeover_weight(0.5, 1.0, &out, NULL)`.
There is no exact-result formula in the present catalog; such a formula requires
an `rm_ratio` result and a checked error when that result does not fit.

`_i64` takes `int64_t` for each real input, and returns what `_ratio` returns.
For example, `rm_nbody_changeover_weight_i64(1, 1, &out, NULL)` writes `1.0`.
An `int32_t` enters this form without loss. These names matter because C silently
converts an `int64_t` passed to the plain call into `double`, including above
2^53. Both new forms reject an integer such as 2^53 + 1 that double cannot hold,
even when written as a ratio with denominator 1. Fractions with a zero
denominator also fail. Output is unchanged on these errors, and optional error
details identify the input. A finite result outside the range of float is an
error in the native scalar `_f32` calls.

Fixed vectors convert on the stack. Calls with body arrays keep their native
float forms: converting unbounded arrays needs workspace absent from the
present binding. The catalog names every omitted form and its reason, including
functions with no plain C binding. Other languages add their forms in their own
tasks.
