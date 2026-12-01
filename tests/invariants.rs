//! Replay and independent properties of the conserved quantities and center-of-mass frame.

mod common;

use ricemath_nbody::gravity::accelerations;
use ricemath_nbody::invariants::{
    angular_momentum, center_of_mass, momentum, to_center_of_mass_frame,
};
use ricemath_nbody::stages::{drift, kick};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>() {
    let p = common::replay::<T, _>("momentum", |c| {
        Ok(momentum(&c.mu(), &c.vel())?.to_vec())
    })
    .unwrap();
    let l = common::replay::<T, _>("angular_momentum", |c| {
        Ok(angular_momentum(&c.mu(), &c.pos(), &c.vel())?.to_vec())
    })
    .unwrap();
    let c = common::replay::<T, _>("center_of_mass", |c| {
        Ok(center_of_mass(&c.mu(), &c.pos(), &c.vel())?.concat())
    })
    .unwrap();
    let f = common::replay::<T, _>("to_center_of_mass_frame", |c| {
        let (mut p, mut v) = (c.pos(), c.vel());
        to_center_of_mass_frame(&c.mu(), &mut p, &mut v)?;
        Ok(common::flat(&p, &v))
    })
    .unwrap();
    assert_eq!((p.rows, p.error_rows), (28, 4));
    assert_eq!((l.rows, l.error_rows), (30, 6));
    assert_eq!((c.rows, c.error_rows), (49, 7));
    assert_eq!((f.rows, f.error_rows), (115, 7));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

const MU: [f64; 3] = [3.0, 4.0, 5.0];
const POS: [[f64; 3]; 3] = [[1.0, 3.0, 0.5], [-2.0, -1.0, 0.0], [1.0, -1.0, -0.25]];
const VEL: [[f64; 3]; 3] = [[0.1, 0.0, 0.0], [0.0, -0.2, 0.05], [0.3, 0.1, 0.0]];

#[test]
fn frame_has_zero_momentum_and_center() {
    let (mut pos, mut vel) = (POS, VEL);
    to_center_of_mass_frame(&MU, &mut pos, &mut vel).unwrap();
    for x in momentum(&MU, &vel)
        .unwrap()
        .iter()
        .chain(center_of_mass(&MU, &pos, &vel).unwrap().iter().flatten())
    {
        assert!(x.abs() <= 1e-14, "residual: {x}");
    }
}

#[test]
fn translation_preserves_momentum_and_center_velocity_bits() {
    let moved = POS.map(|[x, y, z]| [x + 64.0, y - 32.0, z + 8.0]);
    let p = momentum(&MU, &VEL).unwrap();
    let [_, v] = center_of_mass(&MU, &POS, &VEL).unwrap();
    let [_, moved_v] = center_of_mass(&MU, &moved, &VEL).unwrap();
    let (mut pos, mut vel) = (moved, VEL);
    // A position-only drift leaves every velocity, and therefore momentum, unchanged.
    drift(&mut pos, &[[0.0; 3]; 3], 1.0);
    assert_eq!(p.map(f64::to_bits), momentum(&MU, &vel).unwrap().map(f64::to_bits));
    assert_eq!(v.map(f64::to_bits), moved_v.map(f64::to_bits));
    // Keep the translated state available to the frame API as well.
    to_center_of_mass_frame(&MU, &mut pos, &mut vel).unwrap();
}

fn absolute_terms(pos: &[[f64; 3]], vel: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let (mut p, mut l) = ([0.0; 3], [0.0; 3]);
    for ((&m, &[x, y, z]), &[vx, vy, vz]) in MU.iter().zip(pos).zip(vel) {
        for (s, term) in p.iter_mut().zip([m * vx, m * vy, m * vz]) {
            *s += term.abs();
        }
        for (s, term) in l.iter_mut().zip([
            m * ((y * vz).abs() + (z * vy).abs()),
            m * ((z * vx).abs() + (x * vz).abs()),
            m * ((x * vy).abs() + (y * vx).abs()),
        ]) {
            *s += term;
        }
    }
    (p, l)
}

#[test]
fn leapfrog_conserves_momentum_and_angular_momentum() {
    let (mut pos, mut vel, mut acc) = (POS, VEL, [[0.0; 3]; 3]);
    let p = momentum(&MU, &vel).unwrap();
    let l = angular_momentum(&MU, &pos, &vel).unwrap();
    let (p_scale, l_scale) = absolute_terms(&pos, &vel);
    accelerations(&MU, &pos, 0.0, &mut acc).unwrap();
    kick(&mut vel, &acc, 0.005);
    drift(&mut pos, &vel, 0.01);
    accelerations(&MU, &pos, 0.0, &mut acc).unwrap();
    kick(&mut vel, &acc, 0.005);
    for ((before, after), scale) in p.iter().zip(momentum(&MU, &vel).unwrap()).zip(p_scale) {
        assert!((after - before).abs() <= 1e-13 * scale);
    }
    for ((before, after), scale) in l.iter().zip(angular_momentum(&MU, &pos, &vel).unwrap()).zip(l_scale) {
        assert!((after - before).abs() <= 1e-13 * scale);
    }
}

#[test]
fn zero_mass_has_no_center_and_leaves_state_unchanged() {
    let mu = [0.0; 3];
    assert!(matches!(center_of_mass(&mu, &POS, &VEL), Err(Error::NoValue { .. })));
    let (mut pos, mut vel) = (POS, VEL);
    assert!(matches!(to_center_of_mass_frame(&mu, &mut pos, &mut vel), Err(Error::NoValue { .. })));
    assert_eq!(pos.map(|v| v.map(f64::to_bits)), POS.map(|v| v.map(f64::to_bits)));
    assert_eq!(vel.map(|v| v.map(f64::to_bits)), VEL.map(|v| v.map(f64::to_bits)));
}
