//! Analytic first-order propagation of invariant sums and means.
use ricemath_nbody::{invariants::*, uncertain::Measured};
fn m(x: f64, s: f64) -> Measured<f64> {
    Measured::new(x, s).unwrap()
}
fn exact(x: [f64; 3]) -> [Measured<f64>; 3] {
    x.map(Measured::exact)
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-12), "{a} != {b}");
}
#[test]
fn sums_and_means_match_analytic_derivatives_and_plain_bits() {
    let mu = [m(2.0, 0.01), m(3.0, 0.02)];
    let pos = [exact([-1.0, 2.0, 0.0]), exact([4.0, -2.0, 1.0])];
    let vel = [exact([1.0, 3.0, -2.0]), exact([-2.0, 1.0, 4.0])];
    let (mut mw, mut rw, mut vw) = ([0.0; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
    let p = momentum_u(&mu, &vel, &mut mw, &mut vw).unwrap();
    let plain = momentum(&mw, &vw).unwrap();
    for (j, u) in p.iter().enumerate() {
        assert_eq!(u.value.to_bits(), plain[j].to_bits());
        near(u.std_dev, libm::hypot(vw[0][j] * 0.01, vw[1][j] * 0.02));
    }
    let h = angular_momentum_u(&mu, &pos, &vel, &mut mw, &mut rw, &mut vw).unwrap();
    let plain = angular_momentum(&mw, &rw, &vw).unwrap();
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    for (j, u) in h.iter().enumerate() {
        assert_eq!(u.value.to_bits(), plain[j].to_bits());
        near(
            u.std_dev,
            libm::hypot(cross(rw[0], vw[0])[j] * 0.01, cross(rw[1], vw[1])[j] * 0.02),
        );
    }
    let c = center_of_mass_u(&mu, &pos, &vel, &mut mw, &mut rw, &mut vw).unwrap();
    let plain = center_of_mass(&mw, &rw, &vw).unwrap();
    for (k, row) in c.iter().enumerate() {
        let input = if k == 0 { rw } else { vw };
        for (j, u) in row.iter().enumerate() {
            assert_eq!(u.value.to_bits(), plain[k][j].to_bits());
            near(
                u.std_dev,
                libm::hypot(
                    (input[0][j] - plain[k][j]) * 0.01 / 5.0,
                    (input[1][j] - plain[k][j]) * 0.02 / 5.0,
                ),
            );
        }
    }
    let i = moment_of_inertia_u(&mu, &pos, &mut mw, &mut rw).unwrap();
    assert_eq!(
        i.value.to_bits(),
        moment_of_inertia(&mw, &rw).unwrap().to_bits()
    );
    let rate = moment_of_inertia_rate_u(&mu, &pos, &vel, &mut mw, &mut rw, &mut vw).unwrap();
    assert_eq!(
        rate.value.to_bits(),
        moment_of_inertia_rate(&mw, &rw, &vw).unwrap().to_bits()
    );
    let [r, v] = plain;
    let dot = |a: [f64; 3], b: [f64; 3]| a.into_iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let d = rw.map(|a| core::array::from_fn(|j| a[j] - r[j]));
    let w = vw.map(|a| core::array::from_fn(|j| a[j] - v[j]));
    near(
        i.std_dev,
        libm::hypot(dot(d[0], d[0]) * 0.01, dot(d[1], d[1]) * 0.02),
    );
    near(
        rate.std_dev,
        libm::hypot(2.0 * dot(d[0], w[0]) * 0.01, 2.0 * dot(d[1], w[1]) * 0.02),
    );
}

#[test]
fn coordinate_errors_follow_each_analytic_partial_derivative() {
    let mu = [Measured::exact(2.0), Measured::exact(3.0)];
    let pos = [
        [m(-1.0, 0.01), m(2.0, 0.02), m(0.5, 0.03)],
        [m(4.0, 0.04), m(-2.0, 0.05), m(1.0, 0.06)],
    ];
    let vel = [
        [m(1.0, 0.06), m(3.0, 0.05), m(-2.0, 0.04)],
        [m(-2.0, 0.03), m(1.0, 0.02), m(4.0, 0.01)],
    ];
    let (mut mw, mut rw, mut vw) = ([0.0; 2], [[0.0; 3]; 2], [[0.0; 3]; 2]);
    let p = momentum_u(&mu, &vel, &mut mw, &mut vw).unwrap();
    let h = angular_momentum_u(&mu, &pos, &vel, &mut mw, &mut rw, &mut vw).unwrap();
    let c = center_of_mass_u(&mu, &pos, &vel, &mut mw, &mut rw, &mut vw).unwrap();
    let inertia = moment_of_inertia_u(&mu, &pos, &mut mw, &mut rw).unwrap();
    let rate = moment_of_inertia_rate_u(&mu, &pos, &vel, &mut mw, &mut rw, &mut vw).unwrap();
    let [center, bulk] = center_of_mass(&mw, &rw, &vw).unwrap();
    let mut ivar = 0.0;
    let mut rvar = 0.0;
    for j in 0..3 {
        let k = (j + 1) % 3;
        let l = (j + 2) % 3;
        let mut pvar = 0.0;
        let mut hvar = 0.0;
        let mut position_variance = 0.0;
        let mut velocity_variance = 0.0;
        for i in 0..2 {
            let mass2 = mw[i] * mw[i];
            pvar += mass2 * vel[i][j].std_dev().powi(2);
            position_variance += mass2 * pos[i][j].std_dev().powi(2) / 25.0;
            velocity_variance += mass2 * vel[i][j].std_dev().powi(2) / 25.0;
            hvar += mass2
                * (vw[i][l].powi(2) * pos[i][k].std_dev().powi(2)
                    + vw[i][k].powi(2) * pos[i][l].std_dev().powi(2)
                    + rw[i][l].powi(2) * vel[i][k].std_dev().powi(2)
                    + rw[i][k].powi(2) * vel[i][l].std_dev().powi(2));
            ivar += 4.0 * mass2 * (rw[i][j] - center[j]).powi(2) * pos[i][j].std_dev().powi(2);
            rvar += 4.0
                * mass2
                * ((vw[i][j] - bulk[j]).powi(2) * pos[i][j].std_dev().powi(2)
                    + (rw[i][j] - center[j]).powi(2) * vel[i][j].std_dev().powi(2));
        }
        near(p[j].std_dev, pvar.sqrt());
        near(h[j].std_dev, hvar.sqrt());
        near(c[0][j].std_dev, position_variance.sqrt());
        near(c[1][j].std_dev, velocity_variance.sqrt());
    }
    near(inertia.std_dev, ivar.sqrt());
    near(rate.std_dev, rvar.sqrt());
}

#[test]
fn exact_inputs_single_body_and_single_precision_preserve_plain_values() {
    let mu = [Measured::exact(2.0_f32)];
    let r = [[Measured::exact(3.0_f32); 3]];
    let v = [[Measured::exact(-2.0_f32); 3]];
    let (mut mw, mut rw, mut vw) = ([0.0_f32], [[0.0_f32; 3]], [[0.0_f32; 3]]);
    let p = momentum_u(&mu, &v, &mut mw, &mut vw).unwrap();
    let h = angular_momentum_u(&mu, &r, &v, &mut mw, &mut rw, &mut vw).unwrap();
    let c = center_of_mass_u(&mu, &r, &v, &mut mw, &mut rw, &mut vw).unwrap();
    let i = moment_of_inertia_u(&mu, &r, &mut mw, &mut rw).unwrap();
    let rate = moment_of_inertia_rate_u(&mu, &r, &v, &mut mw, &mut rw, &mut vw).unwrap();
    for (got, want) in p
        .into_iter()
        .zip(momentum(&mw, &vw).unwrap())
        .chain(h.into_iter().zip(angular_momentum(&mw, &rw, &vw).unwrap()))
        .chain(
            c.into_iter()
                .flatten()
                .zip(center_of_mass(&mw, &rw, &vw).unwrap().into_iter().flatten()),
        )
        .chain([
            (i, moment_of_inertia(&mw, &rw).unwrap()),
            (rate, moment_of_inertia_rate(&mw, &rw, &vw).unwrap()),
        ])
    {
        assert_eq!(got.value.to_bits(), want.to_bits());
        assert_eq!(got.std_dev.to_bits(), 0.0_f32.to_bits());
    }
}

#[test]
fn invalid_inputs_work_lengths_overflow_and_mass_boundaries_are_checked() {
    let mu = [m(0.0, 0.01)];
    let v = [exact([1.0, 2.0, 3.0])];
    let (mut mw, mut rw, mut vw) = ([0.0], [[0.0; 3]], [[0.0; 3]]);
    let result = momentum_u(&mu, &v, &mut mw, &mut vw).unwrap();
    assert!(result.iter().all(|u| u.warning.is_some()));
    near(result[0].std_dev, 0.01);
    assert!(center_of_mass_u(&mu, &v, &v, &mut mw, &mut rw, &mut vw).is_err());
    assert!(momentum_u(&mu, &v, &mut [], &mut vw).is_err());
    assert!(momentum_u(&mu, &v, &mut mw, &mut []).is_err());
    assert!(momentum_u::<f64>(&[], &[], &mut [], &mut []).is_err());
    assert!(momentum_u(&[Measured::exact(-1.0)], &v, &mut mw, &mut vw).is_err());
    assert!(angular_momentum_u(&mu, &[], &v, &mut mw, &mut [], &mut vw).is_err());
    let huge = [m(f64::MAX, f64::MAX)];
    assert!(momentum_u(&huge, &v, &mut mw, &mut vw).is_err());
    assert!(moment_of_inertia_u(&mu, &[], &mut mw, &mut []).is_err());
    assert!(moment_of_inertia_rate_u(&mu, &v, &[], &mut mw, &mut rw, &mut []).is_err());
}
