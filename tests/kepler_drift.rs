use ricemath_nbody::jacobi::kepler_drift;

#[test]
fn zero_step_preserves_input_bits() {
    let p = [1.0_f64, -0.0, 0.0];
    let v = [0.0_f64, 1.0, -0.0];
    let [q, w] = kepler_drift(1.0, p, v, 0.0).unwrap();
    assert_eq!(q.map(f64::to_bits), p.map(f64::to_bits));
    assert_eq!(w.map(f64::to_bits), v.map(f64::to_bits));
}
