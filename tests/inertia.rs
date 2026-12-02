//! Center-of-mass inertia diagnostics and independent oracle checks.
use ricemath_nbody::invariants::{inertia_tensor, moment_of_inertia, moment_of_inertia_rate};

#[test]
fn inertia_single_body_is_zero() {
    let mu = [2.0_f64];
    let pos = [[3.0, -4.0, 5.0]];
    let vel = [[1.0, 2.0, 3.0]];
    assert_eq!(
        moment_of_inertia(&mu, &pos).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        moment_of_inertia_rate(&mu, &pos, &vel).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert!(
        inertia_tensor(&mu, &pos)
            .unwrap()
            .iter()
            .flatten()
            .all(|x| x.to_bits() == 0.0_f64.to_bits())
    );
}

use ricemath_nbody::{Error, Float};

fn numbers<T: Float>(text: &str) -> Vec<T> {
    if text == "-" {
        Vec::new()
    } else {
        text.split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect()
    }
}

fn vectors<T: Float>(text: &str) -> Vec<[T; 3]> {
    numbers::<T>(text)
        .chunks_exact(3)
        .map(|v| v.try_into().unwrap())
        .collect()
}

fn evaluate<T: Float>(
    function: &str,
    mu: &[T],
    pos: &[[T; 3]],
    vel: &[[T; 3]],
) -> Result<Vec<T>, Error> {
    match function {
        "moment_of_inertia" => moment_of_inertia(mu, pos).map(|x| vec![x]),
        "moment_of_inertia_rate" => moment_of_inertia_rate(mu, pos, vel).map(|x| vec![x]),
        _ => {
            assert_eq!(function, "inertia_tensor");
            inertia_tensor(mu, pos).map(|t| t.into_iter().flatten().collect())
        }
    }
}

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function\t"))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [
            function,
            case,
            mu,
            pos,
            vel,
            error,
            oracle,
            scale,
            k,
            independent,
        ] = <[&str; 10]>::try_from(fields).unwrap();
        let mu = numbers::<T>(mu);
        let mut pos = vectors::<T>(pos);
        let mut vel = vectors::<T>(vel);
        if case == "short_pos" {
            pos.pop();
        }
        if case == "short_vel" {
            vel.pop();
        }
        let got = evaluate(function, &mu, &pos, &vel);
        if error == "-" {
            let got = got.unwrap();
            let oracle = numbers::<f64>(oracle);
            let scales = numbers::<f64>(scale);
            let xs = numbers::<f64>(independent);
            assert_eq!(got.len(), oracle.len());
            assert_eq!(got.len(), scales.len());
            assert_eq!(got.len(), xs.len());
            let factor = k.parse::<f64>().unwrap() * T::EPSILON.to_f64();
            for (((value, expected), scale), x) in got.iter().zip(oracle).zip(scales).zip(xs) {
                let y = value.to_f64();
                assert!(
                    (y - expected).abs() <= factor * scale,
                    "O {function} {case}: {y} vs {expected}, bound {}",
                    factor * scale
                );
                assert!(
                    (y - x).abs() <= factor.max(1e-12) * scale,
                    "X {function} {case}: {y} vs {x}"
                );
            }
            if function == "moment_of_inertia" {
                check_tensor(&mu, &pos, got.first().unwrap().to_f64(), factor);
            }
        } else {
            let got = got.unwrap_err();
            if error == "NoValue" {
                assert!(matches!(got, Error::NoValue { .. }));
            } else {
                let expected = error.strip_prefix("InvalidInput:").unwrap();
                assert!(matches!(got, Error::InvalidInput { name, .. } if name == expected));
            }
        }
        count += 1;
    }
    assert!(count >= 30);
}

#[test]
fn inertia_oracle_f64() {
    replay::<f64>(include_str!("data/inertia.tsv"));
}

#[test]
fn inertia_oracle_f32() {
    replay::<f32>(include_str!("data/inertia_f32.tsv"));
}

fn properties<T: Float>() {
    // Dyadic inputs keep the uniform translation exact for both float types.
    let mu = [T::ONE, T::TWO, T::ONE, T::ZERO];
    let pos = [
        [-2.0, 1.0, 0.5],
        [1.0, -1.0, 2.0],
        [0.0, 3.0, -1.0],
        [8.0; 3],
    ]
    .map(|v| v.map(T::from_f64));
    let vel = [
        [0.5, -1.0, 0.0],
        [1.0, 0.5, -0.5],
        [-1.0, 0.0, 1.0],
        [4.0; 3],
    ]
    .map(|v| v.map(T::from_f64));
    let i = moment_of_inertia(&mu, &pos).unwrap().to_f64();
    let rate = moment_of_inertia_rate(&mu, &pos, &vel).unwrap().to_f64();
    for tau in [0.25, 1.0, 2.0] {
        let advanced = |sign: f64| {
            pos.into_iter()
                .zip(vel)
                .map(|(r, v)| core::array::from_fn(|c| r[c] + T::from_f64(sign * tau) * v[c]))
                .collect::<Vec<_>>()
        };
        let plus = moment_of_inertia(&mu, &advanced(1.0)).unwrap().to_f64();
        let minus = moment_of_inertia(&mu, &advanced(-1.0)).unwrap().to_f64();
        let bound = 64.0 * T::EPSILON.to_f64() * (plus.abs() + minus.abs() + rate.abs());
        assert!(((plus - minus) / (2.0 * tau) - rate).abs() <= bound);
    }
    let shifted = pos.map(|v| v.map(|x| x + T::from_f64(16.0)));
    let translated = moment_of_inertia(&mu, &shifted).unwrap().to_f64();
    assert!((translated - i).abs() <= 16.0 * T::EPSILON.to_f64() * i);
}

#[test]
fn inertia_properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}

fn validation_order<T: Float>() {
    let invalid = [[T::from_f64(f64::NAN); 3]];
    let valid = [[T::ZERO; 3]];
    let zero = [T::ZERO];
    for function in [
        "moment_of_inertia",
        "moment_of_inertia_rate",
        "inertia_tensor",
    ] {
        for mass in [
            vec![],
            vec![T::from_f64(-1.0)],
            vec![T::from_f64(f64::INFINITY)],
        ] {
            assert!(matches!(
                evaluate(function, &mass, &invalid, &invalid),
                Err(Error::InvalidInput { name: "mu", .. })
            ));
        }
        assert!(matches!(
            evaluate(function, &zero, &invalid, &invalid),
            Err(Error::InvalidInput { name: "pos", .. })
        ));
        assert!(matches!(
            evaluate(function, &zero, &valid, &valid),
            Err(Error::NoValue { .. })
        ));
    }
    assert!(matches!(
        moment_of_inertia_rate(&zero, &valid, &invalid),
        Err(Error::InvalidInput { name: "vel", .. })
    ));
}

#[test]
fn inertia_validates_before_zero_mass_check() {
    validation_order::<f64>();
    validation_order::<f32>();
}

fn check_tensor<T: Float>(mu: &[T], pos: &[[T; 3]], moment: f64, factor: f64) {
    let [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = inertia_tensor(mu, pos).unwrap();
    assert!(((xx + yy + zz).to_f64() - 2.0 * moment).abs() <= 16.0 * factor * moment.abs());
    for (a, b) in [(xy, yx), (xz, zx), (yz, zy)] {
        assert!((a.to_f64() - b.to_f64()).abs() <= 16.0 * factor * moment.abs());
    }
}
