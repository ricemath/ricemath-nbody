//! Generated O/X replay and independent compensated KDK properties.

use ricemath_nbody::leapfrog::{leapfrog_kdk, leapfrog_kdk_compensated};
use ricemath_nbody::{Error, Float};

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}

fn system<T: Float>(name: &str) -> (Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>) {
    let source = if name == "circular" { "kepler" } else { name };
    let line = include_str!("fixtures/systems.tsv")
        .lines()
        .find(|line| line.split('\t').next() == Some(source))
        .unwrap();
    let fields: Vec<_> = line.split('\t').collect();
    let values: Vec<T> = if fields[2] == "-" {
        Vec::new()
    } else {
        fields[2].split(',').map(number).collect()
    };
    let (mut mu, mut pos, mut vel) = (Vec::new(), Vec::new(), Vec::new());
    for b in values.chunks_exact(7) {
        mu.push(b[0]);
        pos.push([b[1], b[2], b[3]]);
        vel.push([b[4], b[5], b[6]]);
    }
    if name == "circular" {
        mu[1] = T::ZERO;
        vel[1] = [T::ZERO, T::ONE, T::ZERO];
    }
    (mu, pos, vel)
}

fn replay<T: Float>(data: &str) {
    let (mut rows, mut errors, mut cross_checks) = (0, 0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        assert_eq!(f[0], "leapfrog_kdk_compensated");
        let args: Vec<_> = f[2].split(',').collect();
        let (mu, mut p, mut v) = system::<T>(f[3]);
        let (mut a, mut pc, mut vc) = (
            vec![[T::NAN; 3]; mu.len()],
            vec![[T::ZERO; 3]; mu.len()],
            vec![[T::ZERO; 3]; mu.len()],
        );
        for (name, array) in [
            ("pos", &mut p),
            ("vel", &mut v),
            ("acc", &mut a),
            ("pos_c", &mut pc),
            ("vel_c", &mut vc),
        ] {
            if f[1] == format!("short_{name}") {
                array.pop();
            }
            if f[1] == format!("nan_{name}") {
                array[0][1] = T::NAN;
            }
            if f[1] == format!("inf_{name}") {
                array[0][2] = T::from_f64(f64::INFINITY);
            }
        }
        let result = leapfrog_kdk_compensated(
            &mu,
            &mut p,
            &mut v,
            &mut a,
            &mut pc,
            &mut vc,
            number(args[0]),
            number(args[1]),
            args[2].parse().unwrap(),
        );
        rows += 1;
        if f[5] != "-" {
            errors += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"), "{}", f[1]);
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[5], "NoValue", "{}", f[1]),
                other => panic!("{}: expected {}, got {other:?}", f[1], f[5]),
            }
            continue;
        }
        result.unwrap();
        let i: usize = f[4].parse().unwrap();
        let y = p
            .iter()
            .zip(&v)
            .flat_map(|(r, v)| r.iter().chain(v))
            .nth(i)
            .unwrap()
            .to_f64();
        let o: f64 = f[6].parse().unwrap();
        let scale: f64 = f[7].parse().unwrap();
        let k: f64 = f[8].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{} component {i}: {y} != {o}, bound {bound}",
            f[1]
        );
        if f[9] != "-" {
            let x: f64 = f[9].parse().unwrap();
            assert!((y - x).abs() <= bound + (x - o).abs(), "{} X {i}", f[1]);
            cross_checks += 1;
        }
    }
    assert_eq!((rows, errors), (282, 18));
    assert!(cross_checks > 200);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/leapfrog_compensated.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/leapfrog_compensated_f32.tsv"));
}

#[test]
fn circular_orbit_reduces_f32_position_error() -> Result<(), Error> {
    let dt = 0.001_f32;
    let (mu, mut plain, mut plain_v) = system::<f32>("circular");
    let (mut compensated, mut compensated_v) = (plain.clone(), plain_v.clone());
    let (m64, mut reference, mut reference_v) = system::<f64>("circular");
    let mut acc = [[0.0; 3]; 2];
    leapfrog_kdk(&mu, &mut plain, &mut plain_v, &mut acc, 0.0, dt, 10_000)?;
    leapfrog_kdk_compensated(
        &mu,
        &mut compensated,
        &mut compensated_v,
        &mut acc,
        &mut [[0.0; 3]; 2],
        &mut [[0.0; 3]; 2],
        0.0,
        dt,
        10_000,
    )?;
    leapfrog_kdk(
        &m64,
        &mut reference,
        &mut reference_v,
        &mut [[0.0; 3]; 2],
        0.0,
        f64::from(dt),
        10_000,
    )?;
    let error = |p: &[[f32; 3]]| {
        p.iter()
            .flatten()
            .zip(reference.iter().flatten())
            .map(|(&y, &o)| (f64::from(y) - o).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let (old, new) = (error(&plain), error(&compensated));
    assert!(
        old > 0.0 && new <= old / 4.0,
        "plain {old}, compensated {new}"
    );
    Ok(())
}

fn split_calls<T: Float>() -> Result<(), Error> {
    let (mu, mut p, mut v) = system::<T>("chain5");
    let (mut q, mut w) = (p.clone(), v.clone());
    let zeros = vec![[T::ZERO; 3]; mu.len()];
    let (mut a, mut pc, mut vc) = (zeros.clone(), zeros.clone(), zeros.clone());
    let (mut b, mut qc, mut wc) = (zeros.clone(), zeros.clone(), zeros);
    let dt = T::from_f64(0.0001);
    leapfrog_kdk_compensated(
        &mu,
        &mut p,
        &mut v,
        &mut a,
        &mut pc,
        &mut vc,
        T::ZERO,
        dt,
        123,
    )?;
    for steps in [7, 116] {
        leapfrog_kdk_compensated(
            &mu,
            &mut q,
            &mut w,
            &mut b,
            &mut qc,
            &mut wc,
            T::ZERO,
            dt,
            steps,
        )?;
    }
    for (left, right) in [(&p, &q), (&v, &w), (&a, &b), (&pc, &qc), (&vc, &wc)] {
        for (x, y) in left.iter().flatten().zip(right.iter().flatten()) {
            assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits());
        }
    }
    assert!(pc.iter().flatten().any(|x| x.abs() > T::ZERO));
    assert!(vc.iter().flatten().any(|x| x.abs() > T::ZERO));
    Ok(())
}

#[test]
fn corrections_persist_across_calls() -> Result<(), Error> {
    split_calls::<f32>()?;
    split_calls::<f64>()
}

#[test]
fn validation_precedes_mutation_and_checks_compensation_in_order() {
    let (mut p, mut v, mut a) = ([[0.0_f64; 3]], [[1.0; 3]], [[7.0; 3]]);
    let (mut pc, mut vc) = ([[f64::NAN; 3]], [[f64::NAN; 3]]);
    for (soft, dt, expected) in [
        (-1.0, f64::NAN, "softening"),
        (0.0, f64::NAN, "dt"),
        (0.0, 0.1, "pos_c"),
    ] {
        assert!(matches!(leapfrog_kdk_compensated(
            &[1.0], &mut p, &mut v, &mut a, &mut pc, &mut vc, soft, dt, 0),
            Err(Error::InvalidInput { name, .. }) if name == expected));
        assert_eq!(p[0][0].to_bits(), 0.0_f64.to_bits());
        assert_eq!(v[0][0].to_bits(), 1.0_f64.to_bits());
        assert_eq!(a[0][0].to_bits(), 7.0_f64.to_bits());
    }
    pc = [[0.0; 3]];
    assert!(matches!(
        leapfrog_kdk_compensated(
            &[1.0],
            &mut p,
            &mut v,
            &mut a,
            &mut pc,
            &mut vc,
            0.0,
            0.1,
            0
        ),
        Err(Error::InvalidInput { name: "vel_c", .. })
    ));
}

#[test]
fn zero_steps_preserves_corrections_and_evaluates_force() -> Result<(), Error> {
    let (mut p, mut v, mut a) = ([[0.0_f64; 3]], [[1.0; 3]], [[f64::NAN; 3]]);
    let (mut pc, mut vc) = ([[0.25; 3]], [[-0.125; 3]]);
    leapfrog_kdk_compensated(
        &[1.0],
        &mut p,
        &mut v,
        &mut a,
        &mut pc,
        &mut vc,
        0.0,
        0.1,
        0,
    )?;
    for ((&x, &y), (&c, &d)) in p
        .iter()
        .flatten()
        .zip(v.iter().flatten())
        .zip(pc.iter().flatten().zip(vc.iter().flatten()))
    {
        assert_eq!(x.to_bits(), 0.0_f64.to_bits());
        assert_eq!(y.to_bits(), 1.0_f64.to_bits());
        assert_eq!(c.to_bits(), 0.25_f64.to_bits());
        assert_eq!(d.to_bits(), (-0.125_f64).to_bits());
    }
    assert!(a.iter().flatten().all(|x| x.to_bits() == 0));
    Ok(())
}
