//! Fixture replays (routes O and X) and timescale properties (route P).
mod common;

use ricemath_nbody::timescales::{
    hill_radius, min_crossing_time, min_free_fall_time, virial_ratio,
};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>() {
    let free_fall = common::replay::<T, _>("min_free_fall_time", |c| {
        Ok(vec![min_free_fall_time(&c.mu(), &c.pos())?])
    })
    .unwrap();
    let crossing = common::replay::<T, _>("min_crossing_time", |c| {
        Ok(vec![min_crossing_time(&c.pos(), &c.vel())?])
    })
    .unwrap();
    let hill = common::replay::<T, _>("hill_radius", |c| {
        Ok(vec![hill_radius(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?])
    })
    .unwrap();
    let virial = common::replay::<T, _>("virial_ratio", |c| {
        Ok(vec![virial_ratio(&c.mu(), &c.pos(), &c.vel(), c.arg(0))?])
    })
    .unwrap();
    assert_eq!((free_fall.rows, free_fall.error_rows), (15, 6));
    assert_eq!((crossing.rows, crossing.error_rows), (15, 8));
    assert_eq!((hill.rows, hill.error_rows), (14, 7));
    assert_eq!((virial.rows, virial.error_rows), (29, 12));
    for r in [free_fall, crossing, hill, virial] {
        assert!(r.x_rows > 0);
    }
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn close<T: Float>(got: T, want: T, eps: u16) {
    assert!(
        (got - want).abs() <= T::from(eps) * T::EPSILON * want.abs(),
        "got {got}, want {want}"
    );
}

fn scaling_and_circular_orbit<T: Float>() {
    let mu = [T::ONE, T::ONE, T::from(3)];
    let pos = [
        [-T::ONE, T::ZERO, T::ZERO],
        [T::ONE, T::ZERO, T::ZERO],
        [T::ZERO, T::from(3), T::ONE],
    ];
    let scaled = pos.map(|p| p.map(|x| T::from(4) * x));
    close(
        min_free_fall_time(&mu, &scaled).unwrap(),
        T::from(8) * min_free_fall_time(&mu, &pos).unwrap(),
        4,
    );
    let pos = [[-T::ONE, T::ZERO, T::ZERO], [T::ONE, T::ZERO, T::ZERO]];
    let vel = [[T::ZERO, -T::HALF, T::ZERO], [T::ZERO, T::HALF, T::ZERO]];
    close(
        virial_ratio(&[T::ONE; 2], &pos, &vel, T::ZERO).unwrap(),
        T::ONE,
        4,
    );
    let (a, e, body, central) = (T::from(3), T::HALF, T::TWO, T::from(7));
    let radius = hill_radius(a, e, body, central).unwrap();
    close(
        hill_radius(T::from(8) * a, e, body, central).unwrap(),
        T::from(8) * radius,
        8,
    );
    close(
        hill_radius(a, e, T::from(8) * body, central).unwrap(),
        T::TWO * radius,
        8,
    );
}

#[test]
fn route_p_scaling_and_circular_orbit() {
    scaling_and_circular_orbit::<f64>();
    scaling_and_circular_orbit::<f32>();
}

fn boundary_errors<T: Float>() {
    let one = [[T::ZERO; 3]];
    assert!(matches!(
        min_free_fall_time(&[T::ONE], &one),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        min_crossing_time(&one, &one),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        hill_radius(T::ONE, T::ONE, T::ONE, T::ONE),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        min_crossing_time::<T>(&[], &[]),
        Err(Error::InvalidInput { name: "pos", .. })
    ));
    assert!(matches!(
        min_crossing_time(&[[T::NAN; 3]], &[]),
        Err(Error::InvalidInput { name: "pos", .. })
    ));
    assert!(matches!(
        min_free_fall_time::<T>(&[], &[]),
        Err(Error::InvalidInput { name: "mu", .. })
    ));
    assert!(matches!(
        virial_ratio(&[T::ONE], &one, &[], -T::ONE),
        Err(Error::InvalidInput { name: "vel", .. })
    ));
    assert!(matches!(
        hill_radius(T::NAN, T::NAN, -T::ONE, T::ZERO),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

#[test]
fn route_p_boundary_errors_and_validation_order() {
    boundary_errors::<f64>();
    boundary_errors::<f32>();
}
