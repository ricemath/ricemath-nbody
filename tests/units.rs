//! Henon units. Reference: the mpmath 60-digit scaling of `tools/oracle/gen_units.py`
//! (`tests/data/units.tsv`), independent of the crate. Tolerance: 1e-12 relative (f64).

use ricemath_nbody::units::{UnitSystem, henon_units_hm86, to_henon_hm86};
use ricemath_nbody::{Error, energy};

type Sys = (Vec<f64>, Vec<[f64; 3]>, Vec<[f64; 3]>);

fn rows() -> (Sys, Sys, [f64; 3]) {
    let all: Vec<Vec<f64>> = include_str!("data/units.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(|s| s.parse().unwrap()).collect())
        .collect();
    let part = |a: usize| -> Sys {
        let body = &all[..all.len() - 1];
        (
            body.iter().map(|v| v[a]).collect(),
            body.iter()
                .map(|v| [v[a + 1], v[a + 2], v[a + 3]])
                .collect(),
            body.iter()
                .map(|v| [v[a + 4], v[a + 5], v[a + 6]])
                .collect(),
        )
    };
    let last = &all[all.len() - 1];
    (part(0), part(7), [last[0], last[1], last[2]])
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs().max(1e-3)
}

#[test]
fn henon_matches_reference() {
    let ((mut mu, mut pos, mut vel), (rmu, rpos, rvel), unit) = rows();
    let u = to_henon_hm86(&mut mu, &mut pos, &mut vel).unwrap();
    assert!(close(u.mass, unit[0]) && close(u.length, unit[1]) && close(u.time, unit[2]));
    for i in 0..mu.len() {
        assert!(close(mu[i], rmu[i]));
        for c in 0..3 {
            assert!(close(pos[i][c], rpos[i][c]), "pos {i} {c}");
            assert!(close(vel[i][c], rvel[i][c]), "vel {i} {c}");
        }
    }
    // The definition of the units (Heggie and Mathieu 1986): M = 1, G = 1, E = -1/4.
    assert!((mu.iter().sum::<f64>() - 1.0).abs() < 1e-14);
    assert!((energy(&mu, &pos, &vel, 0.0).unwrap() + 0.25).abs() < 1e-13);
}

#[test]
fn round_trip_gives_start_value() {
    let ((mut mu, mut pos, mut vel), _, _) = rows();
    let (mut p0, mut v0) = (pos.clone(), vel.clone());
    // The start value in the center-of-mass frame.
    ricemath_nbody::to_center_of_mass_frame(&mu, &mut p0, &mut v0).unwrap();
    let u = to_henon_hm86(&mut mu, &mut pos, &mut vel).unwrap();
    u.to_physical(&mut pos, &mut vel).unwrap();
    for i in 0..pos.len() {
        for c in 0..3 {
            assert!(close(pos[i][c], p0[i][c]) && close(vel[i][c], v0[i][c]));
        }
    }
}

#[test]
fn henon_units_from_physical_values() {
    // G = 6.6743e-11 (CODATA 2018); time = sqrt(r^3 / (G M)) by the definition of the units.
    let u = henon_units_hm86(2.0e30_f64, 1.5e11, 6.6743e-11).unwrap();
    let t = (1.5e11_f64.powi(3) / (6.6743e-11 * 2.0e30)).sqrt();
    assert!((u.time - t).abs() <= 1e-14 * t);
    assert_eq!((u.length, u.mass), (1.5e11, 2.0e30));
    let w = henon_units_hm86(1.0_f32, 4.0, 1.0).unwrap();
    assert_eq!(w.time, 8.0);
}

#[test]
fn errors_do_not_panic() {
    let name = |r: Result<UnitSystem<f64>, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name(henon_units_hm86(bad, 1.0, 1.0)), "total_mass");
        assert_eq!(name(henon_units_hm86(1.0, bad, 1.0)), "virial_radius");
        assert_eq!(name(henon_units_hm86(1.0, 1.0, bad)), "g");
    }
    let mut pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0; 3]; 2];
    assert_eq!(
        name(to_henon_hm86(&mut [0.0, 0.0], &mut pos, &mut vel)),
        "mu"
    );
    assert_eq!(name(to_henon_hm86(&mut [], &mut [], &mut [])), "mu");
    assert_eq!(
        name(to_henon_hm86(&mut [-1.0, 2.0], &mut pos, &mut vel)),
        "mu"
    );
    assert_eq!(
        name(to_henon_hm86(&mut [1.0, 1.0], &mut pos, &mut [[0.0; 3]])),
        "vel"
    );
    // Unbound system: no value.
    let mut fast = [[0.0, 9.0, 0.0], [0.0, -9.0, 0.0]];
    let r = to_henon_hm86(&mut [1.0, 1.0], &mut pos, &mut fast);
    assert!(matches!(r, Err(Error::NoValue { .. })));
    // A unit system with a bad field.
    let bad = UnitSystem {
        length: 0.0,
        mass: 1.0,
        time: 1.0,
    };
    let r = bad.to_physical(&mut pos, &mut vel);
    assert!(matches!(r, Err(Error::InvalidInput { name: "length", .. })));
    let neg = UnitSystem {
        length: 1.0,
        mass: -1.0,
        time: 1.0,
    };
    assert!(neg.from_physical(&mut pos, &mut vel).is_err());
    let big = UnitSystem {
        length: 1e300,
        mass: 1.0,
        time: 1e-10,
    };
    assert!(matches!(
        big.to_physical(&mut pos, &mut vel),
        Err(Error::NoValue { .. })
    ));
}
