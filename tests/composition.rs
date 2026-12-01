//! Tests of the symplectic compositions (Yoshida order 4 and the triple jumps of order 6 and
//! 8): the replay of every fixture row with the routes O and X, and properties (route P).

mod common;

use common::Case;
use ricemath_nbody::composition::{triple_jump6, triple_jump8, yoshida4};
use ricemath_nbody::{Error, Float};

/// One integrator case: `args` = `softening, dt, steps`; result per body `[x, y, z, vx, vy, vz]`.
fn state<T: Float>(
    c: &Case,
    integrate: fn(
        &[T],
        &mut [[T; 3]],
        &mut [[T; 3]],
        &mut [[T; 3]],
        T,
        T,
        u32,
    ) -> Result<(), Error>,
) -> Result<Vec<T>, Error> {
    let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work());
    integrate(
        &c.mu(),
        &mut p,
        &mut v,
        &mut a,
        c.arg(0),
        c.arg(1),
        c.steps(2),
    )?;
    Ok(common::flat(&p, &v))
}

fn replay_one<T: Float>(
    name: &str,
    integrate: fn(
        &[T],
        &mut [[T; 3]],
        &mut [[T; 3]],
        &mut [[T; 3]],
        T,
        T,
        u32,
    ) -> Result<(), Error>,
) {
    let report = common::replay::<T, _>(name, |c| state(c, integrate)).unwrap();
    assert_eq!((report.rows, report.error_rows), (186, 12), "{name}");
    assert!(report.x_rows > 0, "{name}");
}

#[test]
fn replay_f64_and_f32() {
    replay_one::<f64>("yoshida4", yoshida4);
    replay_one::<f64>("triple_jump6", triple_jump6);
    replay_one::<f64>("triple_jump8", triple_jump8);
    replay_one::<f32>("yoshida4", yoshida4);
    replay_one::<f32>("triple_jump6", triple_jump6);
    replay_one::<f32>("triple_jump8", triple_jump8);
}

type Step = fn(
    &[f64],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    f64,
    f64,
    u32,
) -> Result<(), Error>;

fn each(check: impl Fn(Step)) {
    for step in [yoshida4::<f64>, triple_jump6::<f64>, triple_jump8::<f64>] {
        check(step);
    }
}

/// Route P: the weights sum to 1, so a free body coasts at its velocity.
#[test]
fn free_body_coasts() {
    each(|step| {
        let mu = [1.0];
        let mut pos = [[0.0, 0.0, 0.0]];
        let mut vel = [[1.0, -2.0, 0.5]];
        let mut acc = [[0.0; 3]];
        step(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.125, 10).unwrap();
        let expect = [10.0 * 0.125 * 1.0, 10.0 * 0.125 * -2.0, 10.0 * 0.125 * 0.5];
        for (&got, &exp) in pos[0].iter().zip(&expect) {
            assert!((got - exp).abs() <= 1e-13 * exp.abs(), "{got} vs {exp}");
        }
    });
}

/// Position error of the test particle after time 2 on the unit circular orbit.
fn orbit_error(step: Step, dt: f64, steps: u32) -> f64 {
    let mu = [1.0, 0.0];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    step(&mu, &mut pos, &mut vel, &mut acc, 0.0, dt, steps).unwrap();
    let exact = [2.0_f64.cos(), 2.0_f64.sin(), 0.0];
    let mut sum = 0.0;
    for (&got, exp) in pos[1].iter().zip(exact) {
        let d = got - exp;
        sum += d * d;
    }
    sum.sqrt()
}

/// Route P: halving `dt` divides the error by about `2^order`.
#[test]
fn circular_orbit_order() {
    let cases: [(Step, f64, f64); 3] = [
        (yoshida4, 8.0, 32.0),
        (triple_jump6, 32.0, 128.0),
        (triple_jump8, 128.0, 512.0),
    ];
    for (step, low, high) in cases {
        let coarse = orbit_error(step, 0.25, 8);
        let fine = orbit_error(step, 0.125, 16);
        let ratio = coarse / fine;
        assert!(
            ratio >= low && ratio <= high,
            "ratio {ratio} not in [{low}, {high}] (coarse {coarse}, fine {fine})"
        );
    }
}

fn max_abs(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    a.iter()
        .zip(b)
        .flat_map(|(u, v)| u.iter().zip(v))
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max)
}

/// Route P: the same number of forward and backward steps returns to the start.
#[test]
fn time_reversal() {
    each(|step| {
        let mu = [1.0, 0.0];
        let pos0 = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        let vel0 = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let mut pos = pos0;
        let mut vel = vel0;
        let mut acc = [[0.0; 3]; 2];
        step(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.05, 20).unwrap();
        step(&mu, &mut pos, &mut vel, &mut acc, 0.0, -0.05, 20).unwrap();
        assert!(max_abs(&pos, &pos0) <= 1e-12, "{}", max_abs(&pos, &pos0));
        assert!(max_abs(&vel, &vel0) <= 1e-12, "{}", max_abs(&vel, &vel0));
    });
}

fn bits(xs: &[[f64; 3]]) -> Vec<u64> {
    xs.iter().flatten().map(|x| x.to_bits()).collect()
}

/// Route P: a zero step does not change a bit of the state.
#[test]
fn zero_dt_keeps_bits() {
    each(|step| {
        let mu = [1.0, 0.0];
        let mut pos = [[0.25, -0.5, 0.0], [1.0, 0.0, -0.5]];
        let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, -0.25]];
        let mut acc = [[0.0; 3]; 2];
        let (pos_bits, vel_bits) = (bits(&pos), bits(&vel));
        step(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.0, 5).unwrap();
        assert_eq!(bits(&pos), pos_bits);
        assert_eq!(bits(&vel), vel_bits);
    });
}

/// Route P: a negative softening is rejected before any step.
#[test]
fn negative_softening() {
    each(|step| {
        let mu = [1.0];
        let mut pos = [[0.0; 3]];
        let mut vel = [[0.0; 3]];
        let mut acc = [[0.0; 3]];
        let err = step(&mu, &mut pos, &mut vel, &mut acc, -1.0, 0.1, 1).unwrap_err();
        assert!(matches!(
            err,
            Error::InvalidInput {
                name: "softening",
                ..
            }
        ));
    });
}
