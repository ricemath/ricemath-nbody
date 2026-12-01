//! Small helpers for 3-vectors `[T; 3]`, with a fixed operation order (no fused multiply-add),
//! so that results are the same bits on every platform (design point N6 of `PLAN.md`).

use crate::float::Float;

/// `a + b`, each part.
#[must_use]
pub fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a0 + b0, a1 + b1, a2 + b2]
}

/// `a - b`, each part.
#[must_use]
pub fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a0 - b0, a1 - b1, a2 - b2]
}

/// `s a`, each part.
#[must_use]
pub fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3] {
    let [a0, a1, a2] = a;
    [s * a0, s * a1, s * a2]
}

/// The dot product `(a0 b0 + a1 b1) + a2 b2`.
#[must_use]
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    a0 * b0 + a1 * b1 + a2 * b2
}

/// The cross product `a x b`; each part is one difference of two products
/// (`[a1 b2 - a2 b1, a2 b0 - a0 b2, a0 b1 - a1 b0]`).
#[must_use]
pub fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0]
}

/// The Euclidean length `sqrt(dot(a, a))` (it overflows when a part is above about the square
/// root of the largest value of the type).
#[must_use]
pub fn norm<T: Float>(a: [T; 3]) -> T {
    dot(a, a).sqrt()
}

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
