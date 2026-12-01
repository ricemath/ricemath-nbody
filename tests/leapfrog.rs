//! Fixture replay and independent properties of both second-order leapfrog integrators.

mod common;

use ricemath_nbody::leapfrog::{leapfrog_dkd, leapfrog_kdk};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("leapfrog_kdk", |c| {
        let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work());
        leapfrog_kdk(&c.mu(), &mut p, &mut v, &mut a, c.arg(0), c.arg(1), c.steps(2))?;
        Ok(common::flat(&p, &v))
    }).unwrap();
    assert_eq!((r.rows, r.error_rows), (186, 12));
    let r = common::replay::<T, _>("leapfrog_dkd", |c| {
        let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work());
        leapfrog_dkd(&c.mu(), &mut p, &mut v, &mut a, c.arg(0), c.arg(1), c.steps(2))?;
        Ok(common::flat(&p, &v))
    }).unwrap();
    assert_eq!((r.rows, r.error_rows), (186, 12));
}

#[test]
fn replay_f64() { replay::<f64>(); }

#[test]
fn replay_f32() { replay::<f32>(); }
