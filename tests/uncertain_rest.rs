//! Fixed-size uncertainty forms retain nominal bits and propagate independent errors.
use ricemath_nbody::uncertain::{Measured, Uncertain};
use ricemath_nbody::{encounter, jacobi, timescales, vector};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn exact(v: [f64; 3]) -> [Measured<f64>; 3] {
    v.map(Measured::exact)
}
fn near(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1e-12),
        "{got} != {want}"
    );
}
fn bits<const N: usize>(got: [Uncertain<f64>; N], want: [f64; N]) {
    for (g, w) in got.into_iter().zip(want) {
        assert_eq!(g.value.to_bits(), w.to_bits());
    }
}
#[test]
fn scale_matches_product_derivative() {
    let a = [m(2.0, 0.1), m(-3.0, 0.2), m(0.0, 0.3)];
    let got = vector::scale_u(m(4.0, 0.2), a).unwrap();
    bits(got, vector::scale(4.0, [2.0, -3.0, 0.0]));
    for (g, x) in got.into_iter().zip(a) {
        near(g.std_dev, libm::hypot(x.value() * 0.2, 4.0 * x.std_dev()));
    }
}
#[test]
fn closest_approach_matches_distance_derivative() {
    let r = exact([3.0, 2.0, 0.0]);
    let got = encounter::linear_closest_approach_u(
        exact([0.0; 3]),
        exact([0.0; 3]),
        [r[0], m(2.0, 0.01), r[2]],
        exact([-1.0, 0.0, 0.0]),
        Measured::exact(5.0),
    )
    .unwrap();
    bits(
        got,
        encounter::linear_closest_approach(
            [0.0; 3],
            [0.0; 3],
            [3.0, 2.0, 0.0],
            [-1.0, 0.0, 0.0],
            5.0,
        )
        .unwrap(),
    );
    near(got[1].std_dev, 0.01);
    assert!(got[0].std_dev < 1e-10);
}
#[test]
fn collision_matches_radius_derivative() {
    let got = encounter::linear_collision_time_u(
        exact([0.0; 3]),
        exact([0.0; 3]),
        exact([3.0, 0.0, 0.0]),
        exact([-1.0, 0.0, 0.0]),
        m(1.0, 0.01),
        Measured::exact(5.0),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        got.value.to_bits(),
        encounter::linear_collision_time(
            [0.0_f64; 3],
            [0.0; 3],
            [3.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
            5.0
        )
        .unwrap()
        .unwrap()
        .to_bits()
    );
    near(got.std_dev, 0.01);
}
#[test]
fn merger_matches_weighted_position_derivative() {
    let got = encounter::merge_pair_u(
        Measured::exact(1.0),
        [m(2.0, 0.03), m(0.0, 0.0), m(0.0, 0.0)],
        exact([0.0; 3]),
        Measured::exact(2.0),
        exact([5.0, 0.0, 0.0]),
        exact([0.0; 3]),
    )
    .unwrap();
    let (mu, r, v) = encounter::merge_pair(
        1.0,
        [2.0, 0.0, 0.0],
        [0.0; 3],
        2.0,
        [5.0, 0.0, 0.0],
        [0.0; 3],
    )
    .unwrap();
    bits(got, [mu, r[0], r[1], r[2], v[0], v[1], v[2]]);
    near(got[1].std_dev, 0.01);
}
#[test]
fn orbital_elements_match_mass_derivatives() {
    let r = [2.0, 0.0, 0.0];
    let v = [0.0, 0.5, 0.0];
    let a = timescales::pair_semi_major_axis_u(m(1.0, 0.001), exact(r), exact(v)).unwrap();
    let e = timescales::pair_eccentricity_u(m(1.0, 0.001), exact(r), exact(v)).unwrap();
    assert_eq!(
        a.value.to_bits(),
        timescales::pair_semi_major_axis(1.0, r, v)
            .unwrap()
            .to_bits()
    );
    assert_eq!(
        e.value.to_bits(),
        timescales::pair_eccentricity(1.0, r, v).unwrap().to_bits()
    );
    // a = mu/(2 mu/r-v²), e = 1-r v²/mu at this apoapsis.
    near(a.std_dev, 0.001 * 0.25 / (0.75 * 0.75));
    near(e.std_dev, 0.001 * 0.5);
}
#[test]
fn zero_time_kepler_drift_preserves_state_derivative() {
    let r = [m(2.0, 0.01), m(0.0, 0.0), m(0.0, 0.0)];
    let got = jacobi::kepler_drift_u(
        Measured::exact(1.0),
        r,
        exact([0.0, 0.5, 0.0]),
        Measured::exact(0.0),
    )
    .unwrap();
    let [p, v] = jacobi::kepler_drift(1.0, [2.0, 0.0, 0.0], [0.0, 0.5, 0.0], 0.0).unwrap();
    bits(got, [p[0], p[1], p[2], v[0], v[1], v[2]]);
    near(got[0].std_dev, 0.01);
}

#[test]
fn corners_errors_absent_contacts_and_near_limits_are_explicit() {
    use ricemath_nbody::uncertain::{UncertainError, WarningKind};
    let z = exact([0.0; 3]);
    // At a circular orbit the norm of the eccentricity vector has a corner.
    assert!(matches!(
        timescales::pair_eccentricity_u(
            m(1.0, 0.001),
            exact([1.0, 0.0, 0.0]),
            exact([0.0, 1.0, 0.0])
        ),
        Err(UncertainError::Unavailable(_))
    ));
    let exact_circle = timescales::pair_eccentricity_u(
        m(1.0, 0.0),
        exact([1.0, 0.0, 0.0]),
        exact([0.0, 1.0, 0.0]),
    )
    .unwrap();
    assert_eq!(exact_circle.std_dev.to_bits(), 0.0_f64.to_bits());
    // A zero miss distance is a norm corner in the perpendicular component.
    assert!(matches!(
        encounter::linear_closest_approach_u(
            z,
            z,
            [m(3.0, 0.0), m(0.0, 0.001), m(0.0, 0.0)],
            exact([-1.0, 0.0, 0.0]),
            m(5.0, 0.0)
        ),
        Err(UncertainError::Unavailable(_))
    ));
    // At the clamp transition t = dt, one side changes time and the other does not.
    assert!(matches!(
        encounter::linear_closest_approach_u(
            z,
            z,
            [m(3.0, 0.01), m(1.0, 0.0), m(0.0, 0.0)],
            exact([-1.0, 0.0, 0.0]),
            m(3.0, 0.0)
        ),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(
        encounter::linear_collision_time_u(
            z,
            z,
            exact([3.0, 0.0, 0.0]),
            exact([1.0, 0.0, 0.0]),
            m(1.0, 0.01),
            m(5.0, 0.0)
        )
        .unwrap()
        .is_none()
    );
    assert!(matches!(
        timescales::pair_semi_major_axis_u(m(-1.0, 0.0), exact([1.0, 0.0, 0.0]), z),
        Err(UncertainError::Plain(_))
    ));
    let near_limit = timescales::pair_semi_major_axis_u(
        m(1.0, 0.6),
        exact([2.0, 0.0, 0.0]),
        exact([0.0, 0.5, 0.0]),
    )
    .unwrap();
    assert!(
        matches!(near_limit.warning, Some(w) if w.kind == WarningKind::NearLimit && w.input == "mu_pair")
    );
    assert!(vector::scale_u(Measured::exact(f64::MAX), exact([2.0; 3])).is_err());
}

#[test]
fn f32_values_keep_plain_bits_with_uncertain_inputs() {
    let m = |v| Measured::new(v, 0.0001_f32).unwrap();
    let z = [Measured::exact(0.0_f32); 3];
    let r = [m(3.0), m(2.0), m(0.0)];
    let v = [m(-1.0), m(0.0), m(0.0)];
    let bits = |got: &[Uncertain<f32>], want: &[f32]| {
        for (g, w) in got.iter().zip(want) {
            assert_eq!(g.value.to_bits(), w.to_bits());
        }
    };
    bits(
        &vector::scale_u(m(2.0), r).unwrap(),
        &vector::scale(2.0, [3.0, 2.0, 0.0]),
    );
    bits(
        &encounter::linear_closest_approach_u(z, z, r, v, m(5.0)).unwrap(),
        &encounter::linear_closest_approach(
            [0.0; 3],
            [0.0; 3],
            [3.0, 2.0, 0.0],
            [-1.0, 0.0, 0.0],
            5.0,
        )
        .unwrap(),
    );
    let p = [m(2.0), m(0.0), m(0.0)];
    let w = [m(0.0), m(0.5), m(0.0)];
    let a = timescales::pair_semi_major_axis_u(m(1.0), p, w).unwrap();
    bits(
        &[a],
        &[timescales::pair_semi_major_axis(1.0, [2.0, 0.0, 0.0], [0.0, 0.5, 0.0]).unwrap()],
    );
    let e = timescales::pair_eccentricity_u(m(1.0), p, w).unwrap();
    bits(
        &[e],
        &[timescales::pair_eccentricity(1.0, [2.0, 0.0, 0.0], [0.0, 0.5, 0.0]).unwrap()],
    );
    let got = jacobi::kepler_drift_u(m(1.0), p, w, m(0.2)).unwrap();
    let [p, v] = jacobi::kepler_drift(1.0_f32, [2.0, 0.0, 0.0], [0.0, 0.5, 0.0], 0.2).unwrap();
    bits(&got, &[p[0], p[1], p[2], v[0], v[1], v[2]]);
    let r = [m(3.0), m(0.0), m(0.0)];
    let v = [m(-1.0), m(0.0), m(0.0)];
    let got = encounter::linear_collision_time_u(z, z, r, v, m(1.0), m(5.0))
        .unwrap()
        .unwrap();
    bits(
        &[got],
        &[encounter::linear_collision_time(
            [0.0_f32; 3],
            [0.0; 3],
            [3.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
            5.0,
        )
        .unwrap()
        .unwrap()],
    );
    let got = encounter::merge_pair_u(m(1.0), r, z, m(2.0), [m(2.0), m(0.0), m(0.0)], z).unwrap();
    let (mu, p, v) = encounter::merge_pair(
        1.0_f32,
        [3.0, 0.0, 0.0],
        [0.0; 3],
        2.0,
        [2.0, 0.0, 0.0],
        [0.0; 3],
    )
    .unwrap();
    bits(&got, &[mu, p[0], p[1], p[2], v[0], v[1], v[2]]);
}

#[test]
fn nonzero_kepler_time_matches_equations_of_motion() {
    // In a unit circular orbit dr/dt = v and dv/dt = -r at the propagated state.
    let t = 0.3_f64;
    let got = jacobi::kepler_drift_u(
        m(1.0, 0.0),
        exact([1.0, 0.0, 0.0]),
        exact([0.0, 1.0, 0.0]),
        m(t, 0.001),
    )
    .unwrap();
    let [p, v] = jacobi::kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], t).unwrap();
    bits(got, [p[0], p[1], p[2], v[0], v[1], v[2]]);
    for (g, d) in got.into_iter().zip([v[0], v[1], v[2], -p[0], -p[1], -p[2]]) {
        if d.abs() > 1e-12 {
            near(g.std_dev, 0.001 * d.abs());
        } else {
            assert!(g.std_dev < 1e-10);
        }
    }
}
