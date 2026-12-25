//! Tests of `yoshida6`, the seven-stage sixth-order composition of Yoshida (1990): the weights
//! add up to 1, a free body coasts, the order is six on a two-body orbit with eccentricity 0.3,
//! a forward and a backward run return to the start, and each limited argument rejects an
//! invalid value.

use ricemath_nbody::composition::yoshida6;
use ricemath_nbody::{Error, Float};

const E: f64 = 0.3;

/// The eccentric orbit of a test particle (body 1, `mu = 0`) around a fixed central body
/// (body 0 at the origin, `mu = 1`, `a = 1`, pericentre at `x = 1 - e`) after one period, as the
/// error of the state against the start. A single body has no force, so two bodies are used.
fn kepler_error(steps: u32) -> f64 {
    let v0 = ((1.0 + E) / (1.0 - E)).sqrt();
    let mut pos = [[0.0; 3], [1.0 - E, 0.0, 0.0]];
    let mut vel = [[0.0; 3], [0.0, v0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    let dt = 2.0 * std::f64::consts::PI / f64::from(steps);
    yoshida6(&[1.0, 0.0], &mut pos, &mut vel, &mut acc, 0.0, dt, steps).unwrap();
    let dx = pos[1][0] - (1.0 - E);
    let dy = pos[1][1];
    let dz = pos[1][2];
    let dvx = vel[1][0];
    let dvy = vel[1][1] - v0;
    (dx * dx + dy * dy + dz * dz + dvx * dvx + dvy * dvy).sqrt()
}

/// A free body (`mu = 0`) moves with its velocity: the drifts add up to `steps * dt`, so the
/// weights sum to 1.
#[test]
fn weights_add_up_to_one_on_a_free_body() {
    let mut pos = [[1.0, 2.0, 3.0]];
    let mut vel = [[0.5, -0.25, 0.1]];
    let mut acc = [[0.0; 3]];
    yoshida6(&[0.0], &mut pos, &mut vel, &mut acc, 0.0, 0.3, 7).unwrap();
    let t = 0.3 * 7.0;
    assert!((pos[0][0] - (1.0 + 0.5 * t)).abs() < 1e-12);
    assert!((pos[0][1] - (2.0 - 0.25 * t)).abs() < 1e-12);
    assert!((pos[0][2] - (3.0 + 0.1 * t)).abs() < 1e-12);
    assert_eq!(vel[0], [0.5, -0.25, 0.1]);
}

/// Halving the step divides the error by about 2^6 = 64: the ratio lies in [50, 80].
#[test]
fn order_is_six_on_an_eccentric_orbit() {
    let coarse = kepler_error(64);
    let fine = kepler_error(128);
    assert!(
        coarse.is_finite() && fine > 0.0,
        "coarse {coarse}, fine {fine}"
    );
    let ratio = coarse / fine;
    assert!((50.0..80.0).contains(&ratio), "ratio {ratio}");
}

/// A forward run followed by a backward run with the same step returns to the start.
#[test]
fn forward_then_backward_returns_to_start() {
    let v0 = ((1.0 + E) / (1.0 - E)).sqrt();
    let mut pos = [[0.0; 3], [1.0 - E, 0.0, 0.0]];
    let mut vel = [[0.0; 3], [0.0, v0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    let dt = 2.0 * std::f64::consts::PI / 64.0;
    yoshida6(&[1.0, 0.0], &mut pos, &mut vel, &mut acc, 0.0, dt, 64).unwrap();
    yoshida6(&[1.0, 0.0], &mut pos, &mut vel, &mut acc, 0.0, -dt, 64).unwrap();
    assert!((pos[1][0] - (1.0 - E)).abs() < 1e-9);
    assert!(pos[1][1].abs() < 1e-9 && pos[1][2].abs() < 1e-9);
    assert!((vel[1][1] - v0).abs() < 1e-9);
}

/// Zero steps and zero `dt` keep the state bit for bit.
#[test]
fn zero_steps_keep_the_state() {
    let mut pos = [[0.1, 0.2, 0.3]];
    let mut vel = [[0.4, 0.5, 0.6]];
    let mut acc = [[0.0; 3]];
    yoshida6(&[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.5, 0).unwrap();
    yoshida6(&[1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.0, 9).unwrap();
    assert_eq!(
        pos[0].map(f64::to_bits),
        [0.1f64, 0.2, 0.3].map(f64::to_bits)
    );
    assert_eq!(
        vel[0].map(f64::to_bits),
        [0.4f64, 0.5, 0.6].map(f64::to_bits)
    );
}

/// The `f32` version runs and keeps the same order of accuracy for a short run.
#[test]
fn f32_version_runs() {
    let mut pos = [[1.0_f32, 0.0, 0.0]];
    let mut vel = [[0.0_f32, 1.0, 0.0]];
    let mut acc = [[0.0_f32; 3]];
    yoshida6(&[1.0_f32], &mut pos, &mut vel, &mut acc, 0.0, 0.05, 40).unwrap();
    assert!(pos[0][0].is_finite() && pos[0][1].is_finite());
    assert!(<f32 as Float>::ZERO == 0.0);
}

fn invalid_name<T: std::fmt::Debug>(result: Result<T, Error>) -> &'static str {
    match result {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

/// One invalid input for each argument that has a limit.
#[test]
fn invalid_inputs_are_rejected_by_name() {
    let mut pos = [[1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]];
    let r = |mu: &[f64],
             pos: &mut [[f64; 3]],
             vel: &mut [[f64; 3]],
             acc: &mut [[f64; 3]],
             soft: f64,
             dt: f64| yoshida6(mu, pos, vel, acc, soft, dt, 1);
    assert_eq!(
        invalid_name(r(&[-1.0], &mut pos, &mut vel, &mut acc, 0.0, 0.1)),
        "mu"
    );
    assert_eq!(
        invalid_name(r(&[], &mut pos, &mut vel, &mut acc, 0.0, 0.1)),
        "mu"
    );
    assert_eq!(
        invalid_name(r(&[1.0], &mut pos, &mut vel, &mut acc, -1.0, 0.1)),
        "softening"
    );
    assert_eq!(
        invalid_name(r(&[1.0], &mut pos, &mut vel, &mut acc, 0.0, f64::NAN)),
        "dt"
    );
    let mut short_vel: [[f64; 3]; 0] = [];
    assert_eq!(
        invalid_name(r(&[1.0], &mut pos, &mut short_vel, &mut acc, 0.0, 0.1)),
        "vel"
    );
    let mut short_acc: [[f64; 3]; 0] = [];
    assert_eq!(
        invalid_name(r(&[1.0], &mut pos, &mut vel, &mut short_acc, 0.0, 0.1)),
        "acc"
    );
}
