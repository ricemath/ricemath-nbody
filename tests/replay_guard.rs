//! Proof that the replay helper rejects wrong results: a small relative error, a value for an
//! error row, a wrong input name, and a first-order step in place of a leapfrog step.

mod common;

use ricemath_nbody::gravity::{accelerations, energy};
use ricemath_nbody::stages::{drift, kick};
use ricemath_nbody::{Error, Float};

#[test]
fn a_relative_error_of_1e_12_fails() {
    let r = common::replay::<f64, _>("energy", |c| {
        energy::<f64>(&c.mu(), &c.pos(), &c.vel(), c.arg(0)).map(|e| vec![e * (1.0 + 1e-12)])
    });
    assert!(r.is_err_and(|e| e.contains("failed rows")));
}

#[test]
fn a_value_for_an_error_row_fails() {
    let r = common::replay::<f64, _>("energy", |c| {
        Ok(vec![
            energy(&c.mu(), &c.pos(), &c.vel(), c.arg(0)).unwrap_or(1.0),
        ])
    });
    assert!(r.is_err_and(|e| e.contains("expected")));
}

#[test]
fn a_wrong_input_name_fails() {
    let r = common::replay::<f32, _>("accelerations", |c| {
        let mut acc = c.work();
        accelerations(&c.mu(), &c.pos(), c.arg(0), &mut acc).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })?;
        Ok(acc.concat())
    });
    assert!(r.is_err_and(|e| e.contains("InvalidInput")));
}

/// A symplectic Euler step (kick with the old field, then drift) in place of the leapfrog
/// fails the leapfrog rows, in f64 and in f32; the leapfrog written from the stub doc passes.
#[test]
fn a_first_order_step_fails_the_leapfrog_rows() {
    for_type::<f64>();
    for_type::<f32>();
}

fn run<T: Float>(c: &common::Case, euler: bool) -> Result<Vec<T>, Error> {
    let (mu, mut pos, mut vel, mut acc) = (c.mu::<T>(), c.pos(), c.vel(), c.work());
    let (soft, dt) = (c.arg::<T>(0), c.arg::<T>(1));
    if !dt.is_finite() {
        return Err(Error::InvalidInput {
            name: "dt",
            reason: "test",
        });
    }
    accelerations(&mu, &pos, soft, &mut acc)?;
    let half = dt * T::HALF;
    for _ in 0..c.steps(2) {
        if euler {
            kick(&mut vel, &acc, dt);
            drift(&mut pos, &vel, dt);
            accelerations(&mu, &pos, soft, &mut acc)?;
        } else {
            kick(&mut vel, &acc, half);
            drift(&mut pos, &vel, dt);
            accelerations(&mu, &pos, soft, &mut acc)?;
            kick(&mut vel, &acc, half);
        }
    }
    if vel.len() != mu.len() {
        return Err(Error::InvalidInput {
            name: "vel",
            reason: "test",
        });
    }
    Ok(common::flat(&pos, &vel))
}

fn for_type<T: Float>() {
    let wrong = common::replay::<T, _>("leapfrog_kdk", |c| run(c, true));
    assert!(wrong.is_err_and(|e| e.contains("route O")));
    let right = common::replay::<T, _>("leapfrog_kdk", |c| run(c, false));
    let failed = right.err().unwrap_or_default();
    // The hand-written leapfrog skips the input checks of vel and acc, so only those error
    // rows may fail; every value row passes.
    assert!(!failed.contains("route O"), "{failed}");
}
