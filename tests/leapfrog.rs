//! Fixture replay and independent properties of both second-order leapfrog integrators.

mod common;

use ricemath_nbody::leapfrog::{leapfrog_dkd, leapfrog_kdk};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("leapfrog_kdk", |c| {
        let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work());
        leapfrog_kdk(
            &c.mu(),
            &mut p,
            &mut v,
            &mut a,
            c.arg(0),
            c.arg(1),
            c.steps(2),
        )?;
        Ok(common::flat(&p, &v))
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (186, 12));
    let r = common::replay::<T, _>("leapfrog_dkd", |c| {
        let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work());
        leapfrog_dkd(
            &c.mu(),
            &mut p,
            &mut v,
            &mut a,
            c.arg(0),
            c.arg(1),
            c.steps(2),
        )?;
        Ok(common::flat(&p, &v))
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (186, 12));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

type Integrator = fn(
    &[f64],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    f64,
    f64,
    u32,
) -> Result<(), Error>;

const INTEGRATORS: [Integrator; 2] = [leapfrog_kdk, leapfrog_dkd];
const POS: [[f64; 3]; 2] = [[0.0; 3], [1.0, 0.0, 0.0]];
const VEL: [[f64; 3]; 2] = [[0.0; 3], [0.0, 1.0, 0.0]];

#[test]
fn time_reversal() -> Result<(), Error> {
    for integrate in INTEGRATORS {
        let (mut p, mut v, mut a) = (POS, VEL, [[0.0; 3]; 2]);
        integrate(&[1.0, 0.0], &mut p, &mut v, &mut a, 0.0, 0.01, 100)?;
        integrate(&[1.0, 0.0], &mut p, &mut v, &mut a, 0.0, -0.01, 100)?;
        for (got, want) in p
            .iter()
            .flatten()
            .chain(v.iter().flatten())
            .zip(POS.iter().flatten().chain(VEL.iter().flatten()))
        {
            assert!((got - want).abs() < 1e-12);
        }
    }
    Ok(())
}

fn eccentric_binary_max_energy_error(integrate: Integrator, steps: u32) -> Result<f64, Error> {
    use ricemath_nbody::gravity::energy;

    let mu = [1.0, 0.5];
    let relative_speed = libm::sqrt(0.75);
    let mut p = POS;
    let mut v = [
        [0.0, -relative_speed / 3.0, 0.0],
        [0.0, 2.0 * relative_speed / 3.0, 0.0],
    ];
    let mut a = [[0.0; 3]; 2];
    // The relative orbit starts at apoapsis, with eccentricity 1/2 and semimajor axis 2/3.
    let semimajor_axis: f64 = 2.0 / 3.0;
    let period =
        core::f64::consts::TAU * libm::sqrt(semimajor_axis * semimajor_axis * semimajor_axis / 1.5);
    let dt = period / f64::from(steps);
    let initial_energy = energy(&mu, &p, &v, 0.0)?;
    let mut largest_error = 0.0_f64;
    for _ in 0..steps {
        integrate(&mu, &mut p, &mut v, &mut a, 0.0, dt, 1)?;
        let relative_error = ((energy(&mu, &p, &v, 0.0)? - initial_energy) / initial_energy).abs();
        largest_error = largest_error.max(relative_error);
    }
    Ok(largest_error)
}

#[test]
fn eccentric_binary_energy_error_converges_at_second_order() -> Result<(), Error> {
    for (name, integrate) in ["kdk", "dkd"].into_iter().zip(INTEGRATORS) {
        let coarse = eccentric_binary_max_energy_error(integrate, 200)?;
        let fine = eccentric_binary_max_energy_error(integrate, 400)?;
        let ratio = coarse / fine;
        assert!(
            (3.0..=5.0).contains(&ratio),
            "{name}: coarse={coarse:e}, fine={fine:e}, ratio={ratio}"
        );
    }
    Ok(())
}

#[test]
fn zero_steps_and_zero_dt_preserve_state_bits() -> Result<(), Error> {
    for integrate in INTEGRATORS {
        for (dt, steps) in [(0.01, 0), (0.0, 100)] {
            let (mut p, mut v, mut a) = (POS, VEL, [[f64::NAN; 3]; 2]);
            integrate(&[1.0, 0.0], &mut p, &mut v, &mut a, 0.0, dt, steps)?;
            for (got, want) in p
                .iter()
                .flatten()
                .chain(v.iter().flatten())
                .zip(POS.iter().flatten().chain(VEL.iter().flatten()))
            {
                assert_eq!(got.to_bits(), want.to_bits());
            }
        }
    }
    Ok(())
}

#[test]
fn coincident_bodies_and_short_workspace() {
    for integrate in INTEGRATORS {
        let (mut p, mut v, mut a) = ([[0.0; 3]; 2], VEL, [[0.0; 3]; 2]);
        assert!(matches!(
            integrate(
                &[1.0, 0.0],
                &mut p,
                &mut [[0.0; 3]; 2],
                &mut a,
                0.0,
                0.01,
                1
            ),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            integrate(
                &[1.0, 0.0],
                &mut p,
                &mut v,
                &mut [[0.0; 3]; 1],
                0.0,
                0.01,
                1
            ),
            Err(Error::InvalidInput { name: "acc", .. })
        ));
    }
}

#[test]
fn input_checks_precede_mutation_in_argument_order() {
    for integrate in INTEGRATORS {
        let (mut p, mut v, mut a) = (POS, VEL, [[42.0; 3]; 2]);
        for (mu, softening, dt, name) in [
            ([-1.0, 0.0], -1.0, f64::NAN, "mu"),
            ([1.0, 0.0], -1.0, f64::NAN, "softening"),
            ([1.0, 0.0], 0.0, f64::NAN, "dt"),
        ] {
            assert!(matches!(integrate(&mu, &mut p, &mut v, &mut a,
                softening, dt, 0), Err(Error::InvalidInput { name: got, .. }) if got == name));
            assert_eq!(p, POS);
            assert_eq!(v, VEL);
            assert_eq!(a, [[42.0; 3]; 2]);
        }
    }
}

#[test]
fn workspace_holds_last_force_evaluation() -> Result<(), Error> {
    use ricemath_nbody::gravity::accelerations;
    let (mut p, mut v, mut a) = (POS, VEL, [[f64::NAN; 3]; 2]);
    leapfrog_kdk(&[1.0, 0.0], &mut p, &mut v, &mut a, 0.0, 0.01, 3)?;
    let mut expected = [[0.0; 3]; 2];
    accelerations(&[1.0, 0.0], &p, 0.0, &mut expected)?;
    assert_eq!(a, expected);
    let (mut p, mut v, mut a) = (POS, VEL, [[42.0; 3]; 2]);
    leapfrog_dkd(&[1.0, 0.0], &mut p, &mut v, &mut a, 0.0, 0.01, 0)?;
    assert_eq!(a, [[42.0; 3]; 2]);
    // A single DKD step evaluates the force after its initial half drift.
    let midpoint = [[0.0; 3], [1.0, 0.005, 0.0]];
    accelerations(&[1.0, 0.0], &midpoint, 0.0, &mut expected)?;
    leapfrog_dkd(&[1.0, 0.0], &mut p, &mut v, &mut a, 0.0, 0.01, 1)?;
    assert_eq!(a, expected);
    Ok(())
}
