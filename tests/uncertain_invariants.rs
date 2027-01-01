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
