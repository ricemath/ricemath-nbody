//! Small helpers for 3-vectors `[T; 3]`, with a fixed operation order (no fused multiply-add),
//! so that results are the same bits on every platform (design point N6 of `PLAN.md`).

use crate::float::Float;

/// `a + b`, each part.
///
/// # Usage
///
/// Use this to combine displacements or other 3-vectors in the same units;
/// use [`sub`] for a difference. Both inputs are `[T; 3]`, with no checked range.
/// The result keeps the input units. Mixing positions and velocities is a unit error.
/// Nonfinite inputs and overflow follow floating-point arithmetic without validation.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::vector::add;
///
/// let position = add([1.0_f64, 2.0, 3.0], [-2.0, 0.5, 4.0]);
/// assert_eq!(position, [-1.0, 2.5, 7.0]);
/// ```
///
/// # See also
///
/// [`sub`] forms a difference; [`scale`] multiplies by a scalar.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: on a nonfinite
/// input or an overflow, the affected parts of the returned vector are infinite or NaN, with no
/// report.
///
/// # Units
///
/// The inputs share one unit; the result keeps it.
///
/// # Domain
///
/// Any `[T; 3]`; no range is checked.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/vector.md#add`
/// - No outside source is named; the method file holds the derivation.
#[must_use]
pub fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a0 + b0, a1 + b1, a2 + b2]
}

/// `a - b`, each part.
///
/// # Usage
///
/// Use this to form a relative position or velocity; use [`add`] to combine vectors.
/// Both inputs are `[T; 3]` in the same units, which the result retains; no range is checked.
/// Argument order matters: `sub(a, b)` points from `b` to `a` for position vectors.
/// Nonfinite inputs and overflow follow floating-point arithmetic without validation.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::vector::sub;
///
/// let displacement = sub([1.0_f64, 2.0, 3.0], [-2.0, 0.5, 4.0]);
/// assert_eq!(displacement, [3.0, 1.5, -1.0]);
/// ```
///
/// # See also
///
/// [`add`] combines vectors; [`norm`] measures the resulting separation.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: on a nonfinite
/// input or an overflow, the affected parts of the returned vector are infinite or NaN, with no
/// report.
///
/// # Units
///
/// The inputs share one unit; the result keeps it.
///
/// # Domain
///
/// Any `[T; 3]`; no range is checked.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/vector.md#sub`
/// - No outside source is named; the method file holds the derivation.
#[must_use]
pub fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a0 - b0, a1 - b1, a2 - b2]
}

/// `s a`, each part.
///
/// # Usage
///
/// Use this to multiply a 3-vector by a scalar; use [`dot`] to contract two vectors.
/// `s` and the components of `a` have no checked range. Result units are the product
/// of the scalar and vector units: a time times a velocity gives a displacement.
/// This does not normalize a vector. Nonfinite inputs and overflow are not rejected.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::vector::scale;
///
/// let displacement = scale(2.0, [1.0_f64, 2.0, 3.0]);
/// assert_eq!(displacement, [2.0, 4.0, 6.0]);
/// ```
///
/// # See also
///
/// [`add`] combines vectors; [`norm`] measures vector length.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: on a nonfinite
/// input or an overflow, the affected parts of the returned vector are infinite or NaN, with no
/// report.
///
/// # Units
///
/// The result unit is the product of the units of `s` and `a`.
///
/// # Domain
///
/// Any `s` and `[T; 3]`; no range is checked.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/vector.md#scale`
/// - No outside source is named; the method file holds the derivation.
#[must_use]
pub fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3] {
    let [a0, a1, a2] = a;
    [s * a0, s * a1, s * a2]
}

/// The dot product `(a0 b0 + a1 b1) + a2 b2`.
///
/// # Usage
///
/// Use this for a scalar projection numerator or squared length; use [`cross`]
/// for a perpendicular vector and [`norm`] for length. Inputs have no checked range.
/// Result units are the product of the input units; `dot(a, a)` has squared units.
/// A projection onto a nonunit vector still needs normalization. Products can overflow,
/// and nonfinite inputs propagate through ordinary floating-point arithmetic.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::vector::dot;
///
/// let squared_distance = dot([3.0_f64, 4.0, 0.0], [3.0, 4.0, 0.0]);
/// assert_eq!(squared_distance.to_bits(), 25.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`norm`] takes the square root of a self dot product; [`cross`] returns a vector product.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: on a nonfinite
/// input or an overflow, the returned value is infinite or NaN, with no report.
///
/// # Units
///
/// The result unit is the product of the input units.
///
/// # Domain
///
/// Any `[T; 3]`; no range is checked.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/vector.md#dot`
/// - No outside source is named; the method file holds the derivation.
#[must_use]
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    a0 * b0 + a1 * b1 + a2 * b2
}

/// The cross product `a x b`; each part is one difference of two products
/// (`[a1 b2 - a2 b1, a2 b0 - a0 b2, a0 b1 - a1 b0]`).
///
/// # Usage
///
/// Use this for a right-handed perpendicular vector; use [`dot`] for a scalar product.
/// Inputs have no checked range; result units are the product of the input units.
/// Argument order sets the sign: swapping `a` and `b` reverses the result.
/// Parallel inputs give zero in exact arithmetic, not a unit normal. Nonfinite inputs
/// and overflow follow floating-point arithmetic without validation.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::vector::cross;
///
/// let normal = cross([1.0_f64, 2.0, 3.0], [-2.0, 0.5, 4.0]);
/// assert_eq!(normal, [6.5, -10.0, 4.5]);
/// ```
///
/// # See also
///
/// [`dot`] returns a scalar product; [`norm`] measures the product vector's magnitude.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: on a nonfinite
/// input or an overflow, the affected parts of the returned vector are infinite or NaN, with no
/// report.
///
/// # Units
///
/// The result unit is the product of the input units.
///
/// # Domain
///
/// Any `[T; 3]`; no range is checked.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/vector.md#cross`
/// - No outside source is named; the method file holds the derivation.
#[must_use]
pub fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0]
}

/// The Euclidean length `sqrt(dot(a, a))` (it overflows when a part is above about the square
/// root of the largest value of the type).
///
/// # Usage
///
/// Use this for a 3-vector length; use [`dot`] when you need its square instead.
/// Input components have no checked range; the result has the same units as `a`.
/// Squaring can overflow or underflow even when the true length is representable;
/// rescale extreme vectors before calling. Nonfinite inputs are not rejected.
/// This uses direct squares, not a scaled hypotenuse algorithm.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::vector::norm;
///
/// let distance = norm([3.0_f32, 4.0, 0.0]);
/// assert_eq!(distance.to_bits(), 5.0_f32.to_bits());
/// ```
///
/// # See also
///
/// [`dot`] gives squared length with equal arguments; [`scale`] rescales a vector.
///
/// # Errors
///
/// This function cannot fail: it returns no `Result` and does not panic. Output: on a nonfinite
/// input or an overflow of a square, the returned value is infinite or NaN, with no report; an
/// underflow of the squares can return zero for a nonzero vector.
///
/// # Units
///
/// The result has the unit of `a`.
///
/// # Domain
///
/// Any `[T; 3]`; no range is checked. Parts above about the square root of the largest value of `T`
/// overflow.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON` (about
/// 1.2e-7 for `f32`, 2.2e-16 for `f64`), and `f32` overflows above about 3.4e38, so large inputs
/// reach infinity sooner in `f32`; nothing is reported.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/vector.md#norm`
/// - No outside source is named; the method file holds the derivation.
#[must_use]
pub fn norm<T: Float>(a: [T; 3]) -> T {
    dot(a, a).sqrt()
}

#[rustfmt::skip]
#[path = "generated/vector.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{add, cross, dot, norm, scale, sub};

    #[test]
    fn helpers() {
        let a = [1.0_f64, 2.0, 3.0];
        let b = [-2.0_f64, 0.5, 4.0];
        assert_eq!(add(a, b), [-1.0, 2.5, 7.0]);
        assert_eq!(sub(a, b), [3.0, 1.5, -1.0]);
        assert_eq!(scale(2.0, a), [2.0, 4.0, 6.0]);
        assert_eq!(dot(a, b).to_bits(), 11.0_f64.to_bits());
        assert_eq!(cross(a, b), [6.5, -10.0, 4.5]);
        assert_eq!(norm([3.0_f32, 4.0, 0.0]).to_bits(), 5.0_f32.to_bits());
    }
}

include!("vector_u.rs");
