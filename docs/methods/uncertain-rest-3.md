# Analytic uncertainty of vector operations

The task supplies the independent first-order rule `s² = sum (df/dx_i s_i)²`.
No outside source text was read. Each nominal value comes from the plain function
in the caller's float type, preserving its bits. Derivatives and hypot accumulation
use f64; each output standard deviation rounds once to the caller's type.
All nominal inputs and results must be finite; nonfinite standard deviations are errors.
Measured inputs are independent, including separate arguments with equal values.
The returned deviations are marginal; output correlations are not represented.

## add_u

For component i, the only derivatives are 1 in a_i and 1 in b_i.
Thus its standard deviation is `hypot(s_a_i, s_b_i)` in the vector unit.

## sub_u

For component i, the only derivatives are 1 in a_i and -1 in b_i.
Thus its standard deviation is `hypot(s_a_i, s_b_i)` in the vector unit.

## dot_u

The derivative in a_i is b_i and in b_i is a_i. Accumulate all six
contributions by hypot. Both value and standard deviation have product units.
Passing the same measured vector twice still treats the arguments as independent;
for a self norm use norm_u instead.

## cross_u

For component i with cyclic indices (i,j,k), the value is a_j b_k - a_k b_j.
Its nonzero derivatives are b_k, -b_j, -a_k, a_j, in a_j, a_k, b_j, b_k
respectively. Accumulate those four contributions by hypot in product units.
A caller that needs joint output errors must retain the output covariances separately.

## norm_u

For nonzero vector a, the derivative in a_i is a_i / |a|. Compute the derivative's
length with scaled f64 hypot, then accumulate the three contributions by hypot.
Value and standard deviation have the vector unit. At the origin, any nonzero
input deviation gives an unavailable error because there is no single derivative.
An exact zero vector returns exact zero without requiring a derivative.

Precision: these are analytic first-order errors. Large input deviations can make
linear propagation inaccurate; caller Monte Carlo is then appropriate.

Tests: tests/uncertain_vector.rs checks individual analytic partials, independent
variance sums, exact inputs, native nominal bits in both float types, overflow,
nonfinite inputs and the origin corner. tests/uncertain_marks_3.rs checks all
18 selected number-form rows at runtime.
