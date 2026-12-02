//! Center-of-mass inertia diagnostics and independent oracle checks.
use ricemath_nbody::invariants::{inertia_tensor, moment_of_inertia, moment_of_inertia_rate};

#[test]
fn inertia_single_body_is_zero() {
    let mu = [2.0_f64];
    let pos = [[3.0, -4.0, 5.0]];
    let vel = [[1.0, 2.0, 3.0]];
    assert_eq!(moment_of_inertia(&mu, &pos).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(moment_of_inertia_rate(&mu, &pos, &vel).unwrap().to_bits(), 0.0_f64.to_bits());
    assert!(inertia_tensor(&mu, &pos).unwrap().iter().flatten().all(|x| x.to_bits() == 0.0_f64.to_bits()));
}
