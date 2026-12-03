//! Boundary regressions for encounter, Jacobi and time-scale mutations.

use ricemath_nbody::encounter::{
    changeover_weight, changeover_weight_derivative, linear_collision_time,
};
use ricemath_nbody::jacobi::{kepler_drift, wisdom_holman};
use ricemath_nbody::timescales::{min_pair_period, pair_semi_major_axis};
use ricemath_nbody::{Error, linear_closest_approach, min_crossing_time, min_free_fall_time};

/// Given a perpendicular path, when the minimum is at zero, then its signed time survives.
#[test]
fn closest_approach_preserves_negative_zero_at_both_limits() {
    for dt in [0.0_f64, 1.0] {
        let [t, d] =
            linear_closest_approach([0.0; 3], [0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], dt)
                .unwrap();
        assert_eq!(t.to_bits(), (-0.0_f64).to_bits());
        assert_eq!(d.to_bits(), 1.0_f64.to_bits());
    }
}

/// Given a finite time and overflowing distance, when screened, then no value is returned.
#[test]
fn closest_approach_rejects_nonfinite_distance() {
    assert!(matches!(
        linear_closest_approach(
            [0.0_f64; 3],
            [0.0; 3],
            [0.0, 1e200, 0.0],
            [1.0, 0.0, 0.0],
            1.0,
        ),
        Err(Error::NoValue { .. })
    ));
}

/// Given a tangent path, when its discriminant is zero, then contact is included.
#[test]
fn collision_includes_tangency_zero_radius_and_zero_duration() {
    assert_eq!(
        linear_collision_time(
            [0.0_f64; 3],
            [0.0; 3],
            [3.0, 4.0, 0.0],
            [-1.0, 0.0, 0.0],
            4.0,
            3.0,
        )
        .unwrap()
        .map(f64::to_bits),
        Some(3.0_f64.to_bits())
    );
    assert_eq!(
        linear_collision_time(
            [0.0_f64; 3],
            [0.0; 3],
            [2.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            0.0,
            2.0,
        )
        .unwrap()
        .map(f64::to_bits),
        Some(2.0_f64.to_bits())
    );
    assert_eq!(
        linear_collision_time(
            [0.0_f64; 3],
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
            0.0,
        )
        .unwrap()
        .map(f64::to_bits),
        Some(0.0_f64.to_bits())
    );
    assert!(
        linear_collision_time(
            [0.0_f64; 3],
            [0.0; 3],
            [2.0, 2.0, 0.0],
            [-1.0, 0.0, 0.0],
            1.0,
            4.0,
        )
        .unwrap()
        .is_none()
    );
    assert!(matches!(
        linear_collision_time(
            [0.0_f64; 3],
            [0.0; 3],
            [2.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            -1.0,
            4.0,
        ),
        Err(Error::InvalidInput {
            name: "radius_sum",
            ..
        })
    ));
    for radius in [0.0, 1.0] {
        assert!(matches!(
            linear_collision_time(
                [0.0_f64; 3],
                [0.0; 3],
                [2.0, 0.0, 0.0],
                [-1.0, 0.0, 0.0],
                radius,
                -1.0,
            ),
            Err(Error::InvalidInput { name: "dt", .. })
        ));
    }
}

/// Given zero radius, when evaluating either changeover function, then it is valid and zero.
#[test]
fn zero_changeover_radius_is_valid() {
    assert_eq!(
        changeover_weight(0.0_f64, 1.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        changeover_weight_derivative(0.0_f64, 1.0)
            .unwrap()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

/// Given coincident test particles, when a massive third body exists, then they are skipped.
#[test]
fn massless_pair_does_not_hide_a_finite_free_fall_time() {
    let p = [[0.0_f64; 3], [0.0; 3], [1.0, 0.0, 0.0]];
    assert_eq!(
        min_free_fall_time(&[0.0, 0.0, 1.0], &p).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

/// Given a stationary coincident pair, when a moving third body exists, then it sets the time.
#[test]
fn stationary_pair_does_not_hide_a_finite_crossing_time() {
    let p = [[0.0_f64; 3], [0.0; 3], [1.0, 0.0, 0.0]];
    let v = [[0.0; 3], [0.0; 3], [1.0, 0.0, 0.0]];
    assert_eq!(
        min_crossing_time(&p, &v).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

/// Given an unbound pair before a circular pair, when finding periods, then the bound pair wins.
#[test]
fn parabolic_pair_does_not_hide_a_bound_period() {
    let p = [[0.0_f64; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let v = [[0.0; 3], [0.0, 2.0, 0.0], [1.0, 0.0, 0.0]];
    let t = min_pair_period(&[1.0, 1.0, 0.0], &p, &v).unwrap();
    assert!((t - core::f64::consts::TAU).abs() <= 4.0 * f64::EPSILON * t);
}

/// Given a nonzero vector whose squared norm underflows, when measuring its orbit, then it fails.
#[test]
fn underflowed_pair_radius_is_rejected() {
    assert_eq!(
        pair_semi_major_axis(1.0_f64, [f64::MIN_POSITIVE, 0.0, 0.0], [0.0; 3]),
        Err(Error::NoValue {
            reason: "the pair radius is not finite and above 0"
        })
    );
}

/// Given a zero step count, when splitting, then Cartesian and scratch bits are preserved.
#[test]
fn wisdom_holman_zero_steps_preserves_scratch() {
    for (dt, steps) in [(1.0_f64, 0), (0.0, 1)] {
        let (mut p, mut v) = ([[1.0, -0.0, 0.0]], [[0.0, 1.0, -0.0]]);
        let (mut a, mut jp, mut jv) = ([[0.0; 3]], [[7.0; 3]], [[9.0; 3]]);
        let before = [p[0], v[0], jp[0], jv[0]].map(|x| x.map(f64::to_bits));
        wisdom_holman(&[1.0], &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, steps).unwrap();
        assert_eq!(
            [p[0], v[0], jp[0], jv[0]].map(|x| x.map(f64::to_bits)),
            before
        );
    }
}

/// Given a distant near miss, when the minimum lies inside the interval, then cancellation is avoided.
#[test]
fn interior_closest_approach_uses_the_perpendicular_distance() {
    let [_, d] = linear_closest_approach(
        [0.0_f64; 3],
        [0.0; 3],
        [1e17, 1.0, 0.0],
        [-11.0, 0.0, 0.0],
        1e17,
    )
    .unwrap();
    assert_eq!(d.to_bits(), 1.0_f64.to_bits());
}

/// Given finite components whose final norm overflows, when drifting, then the state is rejected.
#[test]
fn kepler_requires_a_finite_final_radius() {
    assert!(matches!(
        kepler_drift(1e154_f64, [1e154, 0.0, 0.0], [2.0, 0.0, 0.0], 1e154),
        Err(Error::NoValue {
            reason: "the Kepler drift exceeds the range of the type"
        })
    ));
}

/// Given radial escape, when radius grows from one to four, then speed halves.
#[test]
fn radial_parabolic_drift_matches_exact_motion() {
    let [p, v] = kepler_drift(0.5_f64, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 14.0 / 3.0).unwrap();
    for (actual, expected) in p.into_iter().chain(v).zip([4.0, 0.0, 0.0, 0.5, 0.0, 0.0]) {
        assert!((actual - expected).abs() <= 16.0 * f64::EPSILON);
    }
}

/// Given zero potential or a parabolic pair, when no scale exists, then its error identifies why.
#[test]
fn degenerate_scales_keep_their_error_values() {
    let p = [[0.0_f64; 3], [1.0, 0.0, 0.0]];
    let v = [[0.0; 3], [0.0, 2.0, 0.0]];
    assert_eq!(
        min_pair_period(&[1.0, 1.0], &p, &v),
        Err(Error::NoValue {
            reason: "no bound pair has positive total mass"
        })
    );
    assert_eq!(
        ricemath_nbody::virial_ratio(&[0.0, 0.0], &p, &v, 0.0),
        Err(Error::NoValue {
            reason: "the potential sum is not above 0"
        })
    );
}
