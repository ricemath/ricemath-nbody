//! Analytic checks of independent vector uncertainties and nominal bits.
use ricemath_nbody::uncertain::{Measured, Uncertain};
use ricemath_nbody::vector;

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}
fn near(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1e-15),
        "{got} != {want}"
    );
}
fn check<const N: usize>(got: [Uncertain<f64>; N], value: [f64; N], sd: [f64; N]) {
    for ((g, v), s) in got.into_iter().zip(value).zip(sd) {
        assert_eq!(g.value.to_bits(), v.to_bits());
        near(g.std_dev, s);
        assert!(g.warning.is_none());
    }
}
#[test]
fn add_and_sub_match_independent_unit_derivatives() {
    let a = [m(2.0, 0.1), m(-3.0, 0.2), m(4.0, 0.3)];
    let b = [m(5.0, 0.4), m(6.0, 0.5), m(-7.0, 0.6)];
    let sd = [
        libm::hypot(0.1, 0.4),
        libm::hypot(0.2, 0.5),
        libm::hypot(0.3, 0.6),
    ];
    check(
        vector::add_u(a, b).unwrap(),
        vector::add(a.map(|v| v.value()), b.map(|v| v.value())),
        sd,
    );
    check(
        vector::sub_u(a, b).unwrap(),
        vector::sub(a.map(|v| v.value()), b.map(|v| v.value())),
        sd,
    );
}
#[test]
fn dot_and_cross_match_product_derivatives() {
    let av = [2.0, -3.0, 4.0];
    let bv = [5.0, 6.0, -7.0];
    // Exercise each independent partial separately, including components with a zero derivative.
    let cross_gradients = [
        [0.0, -7.0, -6.0],
        [7.0, 0.0, 5.0],
        [6.0, -5.0, 0.0],
        [0.0, 4.0, 3.0],
        [-4.0, 0.0, 2.0],
        [-3.0, -2.0, 0.0],
    ];
    for i in 0..6 {
        let a = core::array::from_fn(|j| m(av[j], if j == i { 0.01 } else { 0.0 }));
        let b = core::array::from_fn(|j| m(bv[j], if j + 3 == i { 0.01 } else { 0.0 }));
        let derivative = if i < 3 { bv[i] } else { av[i - 3] };
        check(
            [vector::dot_u(a, b).unwrap()],
            [vector::dot(av, bv)],
            [0.01 * derivative.abs()],
        );
        // Rows above are gradients by output; select the input column.
        let d = if i < 3 {
            [
                cross_gradients[0][i],
                cross_gradients[1][i],
                cross_gradients[2][i],
            ]
        } else {
            [
                cross_gradients[3][i - 3],
                cross_gradients[4][i - 3],
                cross_gradients[5][i - 3],
            ]
        };
        check(
            vector::cross_u(a, b).unwrap(),
            vector::cross(av, bv),
            d.map(|v| 0.01 * f64::abs(v)),
        );
    }
    let a = av.map(|v| m(v, 0.01));
    let b = bv.map(|v| m(v, 0.02));
    let variance: f64 = bv.into_iter().map(|v| (v * 0.01).powi(2)).sum::<f64>()
        + av.into_iter().map(|v| (v * 0.02).powi(2)).sum::<f64>();
    check(
        [vector::dot_u(a, b).unwrap()],
        [vector::dot(av, bv)],
        [variance.sqrt()],
    );
}
#[test]
fn norm_matches_direction_cosines_and_rejects_the_origin_corner() {
    let a = [m(3.0, 0.1), m(4.0, 0.2), m(0.0, 0.3)];
    check(
        [vector::norm_u(a).unwrap()],
        [vector::norm([3.0, 4.0, 0.0])],
        [libm::hypot(0.06, 0.16)],
    );
    assert!(vector::norm_u([m(0.0, 0.1); 3]).is_err());
    check(
        [vector::norm_u([Measured::exact(0.0); 3]).unwrap()],
        [0.0],
        [0.0],
    );
}
#[test]
fn exact_inputs_nonfinite_values_and_f32_are_checked() {
    let a = [Measured::exact(-0.0_f64); 3];
    let b = [Measured::exact(2.0_f64); 3];
    check(
        vector::add_u(a, b).unwrap(),
        vector::add(a.map(|v| v.value()), [2.0; 3]),
        [0.0; 3],
    );
    check(
        vector::sub_u(a, b).unwrap(),
        vector::sub(a.map(|v| v.value()), [2.0; 3]),
        [0.0; 3],
    );
    check(
        vector::cross_u(a, b).unwrap(),
        vector::cross(a.map(|v| v.value()), [2.0; 3]),
        [0.0; 3],
    );
    check(
        [vector::dot_u(a, b).unwrap()],
        [vector::dot(a.map(|v| v.value()), [2.0; 3])],
        [0.0],
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let x = [Measured::exact(bad); 3];
        assert!(vector::add_u(x, b).is_err());
        assert!(vector::sub_u(x, b).is_err());
        assert!(vector::cross_u(x, b).is_err());
        assert!(vector::dot_u(x, b).is_err());
        assert!(vector::norm_u(x).is_err());
    }
    let x = [Measured::new(3.0_f32, 0.01).unwrap(); 3];
    let y = [Measured::new(4.0_f32, 0.02).unwrap(); 3];
    for (g, v) in vector::add_u(x, y)
        .unwrap()
        .into_iter()
        .zip(vector::add([3.0_f32; 3], [4.0; 3]))
    {
        assert_eq!(g.value.to_bits(), v.to_bits());
    }
    for (g, v) in vector::sub_u(x, y)
        .unwrap()
        .into_iter()
        .zip(vector::sub([3.0_f32; 3], [4.0; 3]))
    {
        assert_eq!(g.value.to_bits(), v.to_bits());
    }
    for (g, v) in vector::cross_u(x, y)
        .unwrap()
        .into_iter()
        .zip(vector::cross([3.0_f32; 3], [4.0; 3]))
    {
        assert_eq!(g.value.to_bits(), v.to_bits());
    }
    assert_eq!(
        vector::dot_u(x, y).unwrap().value.to_bits(),
        vector::dot([3.0_f32; 3], [4.0; 3]).to_bits()
    );
    assert_eq!(
        vector::norm_u(x).unwrap().value.to_bits(),
        vector::norm([3.0_f32; 3]).to_bits()
    );
    assert!(
        vector::add_u(
            [Measured::exact(f32::MAX); 3],
            [Measured::exact(f32::MAX); 3]
        )
        .is_err()
    );
}
