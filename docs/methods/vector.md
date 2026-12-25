# Method notes: vector helpers (src/vector.rs)

Each helper works on `[T; 3]` and does the plain operation part by part, with no loop, no branch and no check. Starting equation for all: the standard definitions of vector sum, scalar product and cross product in three dimensions. These are definitions, so nothing is derived. Valid range: any input; a nonfinite input or an overflow gives a nonfinite part, with no error.

## add
Calculates `a + b`. Equation: `c_i = a_i + b_i`, same unit for all. Steps: three additions.

## sub
Calculates `a - b`. Equation: `c_i = a_i - b_i`. Steps: three subtractions. The result points from `b` to `a`.

## scale
Calculates `s a`. Equation: `c_i = s a_i`. Steps: three products. `s` has any unit; the result has the unit of `s` times the unit of `a`.

## dot
Calculates the scalar product. Equation: `a . b = a_0 b_0 + a_1 b_1 + a_2 b_2`. Steps: three products, summed left to right (no fused multiply-add). Unit: unit of `a` times unit of `b`.

## cross
Calculates the cross product. Equation: `c_0 = a_1 b_2 - a_2 b_1`, `c_1 = a_2 b_0 - a_0 b_2`, `c_2 = a_0 b_1 - a_1 b_0`. Steps: six products and three differences. Unit: unit of `a` times unit of `b`.

## norm
Calculates the length of a vector. Equation: `|a| = sqrt(a . a)`. Steps: `dot(a, a)`, then one square root. The squared sum can overflow or underflow before the root, so very large or very small vectors lose range; there is no scaling step. Unit: unit of `a`.
