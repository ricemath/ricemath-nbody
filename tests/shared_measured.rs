//! The `Measured` type is the shared one of `ricemath-core`: it goes into a `_u` function with no
//! conversion, `Measured::new` errors turn into the local error with `?`, and `from_fraction`
//! gives an input with no uncertainty.

use num_core::measured::Measured;
use ricemath_nbody::timescales::hill_radius_u;
use ricemath_nbody::uncertain::UncertainError;

fn bad() -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0_f64, -1.0)?)
}

#[test]
fn shared_value_goes_into_u_function() {
    let a = Measured::new(1.0_f64, 0.01).unwrap();
    let e = Measured::new(0.1_f64, 0.001).unwrap();
    let mu = Measured::exact(1.0e-3_f64);
    let mc = Measured::exact(1.0_f64);
    let r = hill_radius_u(a, e, mu, mc).unwrap();
    assert!(r.value > 0.0 && r.std_dev > 0.0);
}

#[test]
fn shared_error_keeps_text_through_question_mark() {
    let err = bad().unwrap_err();
    assert_eq!(err, UncertainError::BadStdDev { input: "" });
    assert_eq!(err.to_string(), "std_dev is negative, infinite or NaN");
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let third = ricemath_nbody::uncertain::Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
    assert_eq!(m, Measured::<f64>::exact(m.value()));
}
