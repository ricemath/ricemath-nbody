# Exact numbers in Rust source

An exact number contains no measurement: it is an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. Round it to the
float type only once. These are the owner rules enforced for new work:

 a. Write a fraction as two integers and one division in the float type, such as
    `1.0 / 3.0`, rather than rounded decimal text.
 b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single fraction
    `3/2`.
 c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`); otherwise
    multiply by one constant.
 d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt` for
    `1/3`. For another fixed `p/q`, use `pow` with one constant.
 e. Obtain a mathematical constant from `core::f64::consts` or `core::f32::consts`,
    or use one constant with 17 significant digits and its exact formula in a comment.
    A number defined by a standard retains all its digits.
 f. Write a power of ten as `1eN`, with a nonnegative exponent. For a negative power,
    divide instead: `x / 1e7`.
 g. A measured, fitted, or chosen number is not exact. Write it as its source prints
    it and mark it `cited` with the documentation's citation.

## Checker and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests,
then `python3 -I tools/check_exact_numbers.py` for the scope. The gate step
`tools/gate.d/15-exact-numbers.sh` runs both commands in that order.

The checker examines code before a line containing `#[cfg(test)]`. It ignores
comments (including nested block comments), strings, raw strings, and character
literals, while preserving lifetimes. Integers, base-prefixed integers, tuple
indices, ranges, and integer method calls are not decimal float literals.
Underscores and float suffixes do not affect a literal's value.

A decimal float literal passes without a mark when its exact decimal value is an
integer or its reduced denominator is a power of two. This test uses rational
integer arithmetic, not conversion to a binary float. Thus `0.125` passes and `0.1`
fails. A failure names the file, physical line number, and original literal.
A scope entry that is not a file also fails.

Only a real `//` comment that starts with a mark can exempt a decimal literal:

- `// cited: <source>` applies to literals on that line.
- `// cited-begin: <source>` through `// cited-end` marks measured, fitted, or
  chosen values with the citation of their documentation.
- `// exact-ok: <reason>` applies to a tolerance or algorithm limit on that line;
  it must never exempt a number in a formula.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` is only for a table of
  mathematical constants under rule e. Its reason gives the formula or generator.

A mark that requires text after its colon fails when that text is empty.
`// note: cited: source` is not a mark. Marks inside strings and block comments
have no effect. Mark purposes, factor simplification, and the choice of arithmetic
operations remain review requirements; this lexical check does not infer a
formula's mathematical intent.

## Initial scope and deferred literals

`tools/exact_scope.txt` contains **22** passing, hand-written Rust source files,
sorted by path. It excludes generated directories and files whose first comment
identifies them as tool-written. Existing source is unchanged: this task adds the
check without correcting a number or changing a public name or result bit.

The following hand-written source files remain outside the initial scope for a
later task. Counts include only refused decimal literals in code before the test
section, according to this checker.

| Source file | Refused literals |
|---|---:|
| `src/composition.rs` | 49 |
| `src/encounter_u.rs` | 10 |
| `src/jacobi.rs` | 1 |
| `src/uncertain.rs` | 2 |
| Total | 62 |

A task that adds a source file with new functions must add its path to the scope.
