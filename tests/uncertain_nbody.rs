//! Tests of the `_u` and `_propagate` forms of the encounter, timescales and units functions.
//!
//! Given a point, the value has the bits of the plain result; the `std_dev` follows the
//! first-order formula; limits and slopes that do not exist are reported, never hidden.

use ricemath_nbody::encounter::*;
use ricemath_nbody::timescales::{hill_radius, hill_radius_propagate, hill_radius_u};
use ricemath_nbody::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_nbody::units::{henon_units_hm86, henon_units_hm86_propagate, henon_units_hm86_u};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// A small fixed-seed generator (xorshift) with a normal sample (`Box-Muller`).
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        f64::from(u32::try_from(self.0 >> 32).expect("32 bits")) / 4_294_967_296.0 + 1e-10
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn monte_carlo(f: impl Fn(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n: i32 = 20000;
    let xs: Vec<f64> = (0..n).map(|_| f(&mut rng)).collect();
    let mean = xs.iter().sum::<f64>() / f64::from(n);
    (xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (f64::from(n) - 1.0)).sqrt()
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    for (r, rc) in [(0.5, 1.0), (0.05, 1.0), (2.0, 1.0), (0.3, 0.7)] {
        let plain = changeover_weight(r, rc).unwrap();
        let u = changeover_weight_u(m(r, 0.01), m(rc, 0.01)).unwrap();
        assert_eq!(u.value.to_bits(), plain.to_bits());
        let e = changeover_weight_u(Measured::exact(r), Measured::exact(rc)).unwrap();
        assert_eq!(e.std_dev, 0.0);
        let d = changeover_weight_derivative(r, rc).unwrap();
        let du = changeover_weight_derivative_u(m(r, 0.01), m(rc, 0.01)).unwrap();
        assert_eq!(du.value.to_bits(), d.to_bits());
    }
    let plain = mutual_hill_radius(1.0_f32, 1.2, 1e-5, 2e-5, 1.0).unwrap();
    let args = [1.0_f32, 1.2, 1e-5, 2e-5, 1.0].map(|v| Measured::new(v, 1e-3 * v).unwrap());
    let u = mutual_hill_radius_u(args[0], args[1], args[2], args[3], args[4]).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    let h = hill_radius(1.0_f64, 0.1, 1e-3, 1.0).unwrap();
    let hu = hill_radius_u(m(1.0, 0.0), m(0.1, 0.0), m(1e-3, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!((hu.value.to_bits(), hu.std_dev), (h.to_bits(), 0.0));
    let s = henon_units_hm86(2.0_f64, 3.0, 1.0).unwrap();
    let su = henon_units_hm86_u(m(2.0, 0.1), m(3.0, 0.1), m(1.0, 0.0)).unwrap();
    assert_eq!(su.time.unwrap().value.to_bits(), s.time.to_bits());
}

#[test]
fn gradients_match_central_differences() {
    let p = changeover_weight_propagate([0.5_f64, 1.0], [0.0, 0.0], None).unwrap();
    let h = 1e-6;
    let d0 = (changeover_weight(0.5 + h, 1.0).unwrap() - changeover_weight(0.5 - h, 1.0).unwrap())
        / (2.0 * h);
    let d1 = (changeover_weight(0.5, 1.0 + h).unwrap() - changeover_weight(0.5, 1.0 - h).unwrap())
        / (2.0 * h);
    assert!((p.gradient[0] - d0).abs() < 1e-8 && (p.gradient[1] - d1).abs() < 1e-8);
    let q = changeover_weight_derivative_propagate([0.5_f64, 1.0], [0.0, 0.0], None).unwrap();
    let f = |r: f64, c: f64| changeover_weight_derivative(r, c).unwrap();
    assert!((q.gradient[0] - (f(0.5 + h, 1.0) - f(0.5 - h, 1.0)) / (2.0 * h)).abs() < 1e-7);
    assert!((q.gradient[1] - (f(0.5, 1.0 + h) - f(0.5, 1.0 - h)) / (2.0 * h)).abs() < 1e-7);
    let v = [1.0_f64, 1.1, 3e-4, 2e-4, 1.3];
    let g = mutual_hill_radius_propagate(v, [0.0; 5], None)
        .unwrap()
        .gradient;
    for i in 0..5 {
        let (mut up, mut dn) = (v, v);
        let step = 1e-7 * v[i];
        up[i] += step;
        dn[i] -= step;
        let fd = (mutual_hill_radius(up[0], up[1], up[2], up[3], up[4]).unwrap()
            - mutual_hill_radius(dn[0], dn[1], dn[2], dn[3], dn[4]).unwrap())
            / (2.0 * step);
        assert!((g[i] - fd).abs() <= 1e-6 * fd.abs(), "input {i}");
    }
    let w = [1.0_f64, 0.2, 3e-4, 1.3];
    let g = hill_radius_propagate(w, [0.0; 4], None).unwrap().gradient;
    for i in 0..4 {
        let (mut up, mut dn) = (w, w);
        let step = 1e-7 * w[i];
        up[i] += step;
        dn[i] -= step;
        let fd = (hill_radius(up[0], up[1], up[2], up[3]).unwrap()
            - hill_radius(dn[0], dn[1], dn[2], dn[3]).unwrap())
            / (2.0 * step);
        assert!((g[i] - fd).abs() <= 1e-6 * fd.abs(), "input {i}");
    }
}

#[test]
fn near_limit_warning_names_the_input() {
    let w = changeover_weight_u(m(0.01, 0.01), m(1.0, 0.0)).unwrap();
    let warning = w.warning.unwrap();
    assert_eq!((warning.kind, warning.input), (WarningKind::NearLimit, "r"));
    assert_eq!(warning.to_string(), "near_limit: r");
    let h = hill_radius_u(m(1.0, 0.0), m(0.99, 0.01), m(1e-3, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!(h.warning.unwrap().input, "e");
    assert!(h.to_string().contains("(warning: near_limit: e)"));
    let far = hill_radius_u(m(1.0, 0.01), m(0.1, 0.01), m(1e-3, 1e-5), m(1.0, 0.0)).unwrap();
    assert!(far.warning.is_none());
    let u = henon_units_hm86_u(m(1.0, 0.6), m(1.0, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!(u.mass.unwrap().warning.unwrap().input, "total_mass");
}

#[test]
fn no_slope_at_zero_mass_is_unavailable() {
    let e = hill_radius_u(m(1.0, 0.0), m(0.1, 0.0), m(0.0, 1e-6), m(1.0, 0.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(u) if u.reason.contains("mu_body")));
    // All inputs exact: the plain value with std_dev 0.
    let ok = hill_radius_u(m(1.0, 0.0), m(0.1, 0.0), m(0.0, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!((ok.value, ok.std_dev), (0.0, 0.0));
    // `_propagate` promises the full gradient: an exact input counts too.
    assert!(hill_radius_propagate([1.0, 0.1, 0.0, 1.0], [0.0; 4], None).is_err());
    // Another mass above 0 gives a finite slope.
    let fine = mutual_hill_radius_u(
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(0.0, 1e-6),
        m(1e-4, 0.0),
        m(1.0, 0.0),
    )
    .unwrap();
    assert!(fine.std_dev.is_finite() && fine.std_dev > 0.0);
    let bad = mutual_hill_radius_u(
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(0.0, 0.0),
        m(0.0, 1e-6),
        m(1.0, 0.0),
    );
    assert!(matches!(bad, Err(UncertainError::Unavailable(_))));
}

#[test]
fn bad_arguments_are_errors() {
    assert_eq!(
        Measured::new(1.0_f64, -1.0).unwrap_err().to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let e = changeover_weight_propagate([0.5, 1.0], [0.1, -0.1], None).unwrap_err();
    assert_eq!(
        e.to_string(),
        "std_dev of input `r_crit` is negative, infinite or NaN"
    );
    let ok = [[1.0, 0.5], [0.5, 1.0]];
    assert!(changeover_weight_propagate([0.5, 1.0], [0.1, 0.1], Some(&ok)).is_ok());
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        let e = changeover_weight_propagate([0.5, 1.0], [0.1, 0.1], Some(&bad)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    }
    let plain = changeover_weight_u(m(-1.0, 0.1), m(1.0, 0.1)).unwrap_err();
    assert!(matches!(plain, UncertainError::Plain(_)));
    assert!(
        henon_units_hm86_propagate([1.0, 1.0, 1.0], [0.1, 0.1, 0.1], Some(&[[1.0; 3]; 3])).is_ok()
    );
}

#[test]
fn clamped_branch_has_zero_first_order_uncertainty_and_warns() {
    // Linked inputs near the seam y = 1 (r = r_crit), with correlation 0.8.
    let (r, rc, sr, sc, rho) = (1.02, 1.0, 0.03, 0.03, 0.8);
    let corr = [[1.0, rho], [rho, 1.0]];
    let p = changeover_weight_propagate([r, rc], [sr, sc], Some(&corr)).unwrap();
    assert_eq!(p.output.warning.unwrap().input, "r");
    let mc = monte_carlo(|g| {
        let (z1, z2) = (g.normal(), g.normal());
        let (x, y) = (z1, rho * z1 + (1.0 - rho * rho).sqrt() * z2);
        changeover_weight(r + sr * x, rc + sc * y).unwrap()
    });
    // The nominal branch is constant. Monte Carlo samples across the seam
    // include higher-order effects; they are not the first-order Jacobian.
    assert_eq!(p.output.std_dev.to_bits(), 0.0_f64.to_bits());
    assert!(p.gradient.iter().all(|g| g.to_bits() == 0.0_f64.to_bits()));
    assert!(mc > 0.0, "samples crossing the seam must vary");
}

#[test]
fn smooth_points_match_monte_carlo() {
    let mc = monte_carlo(|g| {
        let v = |x: f64, s: f64, g: &mut Rng| x + s * g.normal();
        mutual_hill_radius(
            v(1.0, 0.002, g),
            v(1.2, 0.002, g),
            v(3e-4, 1e-6, g),
            v(2e-4, 1e-6, g),
            1.0,
        )
        .unwrap()
    });
    let u = mutual_hill_radius_u(
        m(1.0, 0.002),
        m(1.2, 0.002),
        m(3e-4, 1e-6),
        m(2e-4, 1e-6),
        m(1.0, 0.0),
    )
    .unwrap();
    assert!((u.std_dev - mc).abs() < 0.05 * mc);
    let mc = monte_carlo(|g| {
        hill_radius(1.0 + 0.01 * g.normal(), 0.1 + 0.01 * g.normal(), 1e-3, 1.0).unwrap()
    });
    let u = hill_radius_u(m(1.0, 0.01), m(0.1, 0.01), m(1e-3, 0.0), m(1.0, 0.0)).unwrap();
    assert!((u.std_dev - mc).abs() < 0.05 * mc);
    let mc = monte_carlo(|g| {
        henon_units_hm86(1.0 + 0.01 * g.normal(), 1.0, 1.0)
            .unwrap()
            .time
    });
    let u = henon_units_hm86_u(m(1.0, 0.01), m(1.0, 0.0), m(1.0, 0.0)).unwrap();
    assert!((u.time.unwrap().std_dev - mc).abs() < 0.05 * mc);
    let mc = monte_carlo(|g| changeover_weight(0.5 + 0.02 * g.normal(), 1.0).unwrap());
    let u = changeover_weight_u(m(0.5, 0.02), m(1.0, 0.0)).unwrap();
    assert!((u.std_dev - mc).abs() < 0.05 * mc);
}

#[test]
fn propagated_uncertainty_that_does_not_fit_f32_is_unavailable() {
    let m = |v, sd| Measured::new(v, sd).unwrap();
    // dR/de = -a when mu_body = 3 mu_central. The nominal R = 2 fits,
    // but its propagated standard deviation 2 * f32::MAX does not.
    let out = hill_radius_u(m(2.0_f32, 0.0), m(0.0, f32::MAX), m(3.0, 0.0), m(1.0, 0.0));
    assert!(matches!(out, Err(UncertainError::Unavailable(_))));
    let out = henon_units_hm86_u(m(1.0_f32, 0.0), m(2.0, f32::MAX), m(1.0, 0.0)).unwrap();
    assert!(out.time.is_err());
}

#[test]
fn overflowed_variance_is_not_silently_zero() {
    let out = hill_radius_u(
        m(1.0, f64::MAX),
        m(0.5, f64::MAX),
        m(1.0, f64::MAX),
        m(1.0, f64::MAX),
    );
    assert!(matches!(out, Err(UncertainError::Unavailable(_))));
}
