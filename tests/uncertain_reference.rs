//! Replay of `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`).
//!
//! Given each in-scope function and each reference row, when the `_propagate` form runs with the
//! stated standard deviations, then the value has the bits of the plain result and each gradient
//! entry and the `std_dev` agree with the 50-digit mpmath value at relative tolerance 1e-9
//! (the derivatives are closed forms in f64; the reference differentiates the formula).

use ricemath_nbody::encounter::{
    changeover_weight, changeover_weight_derivative, changeover_weight_derivative_propagate,
    changeover_weight_propagate, mutual_hill_radius, mutual_hill_radius_propagate,
};
use ricemath_nbody::timescales::{hill_radius, hill_radius_propagate};
use ricemath_nbody::units::{henon_units_hm86, henon_units_hm86_propagate};

const TSV: &str = include_str!("data/uncertain_reference.tsv");
const TOL: f64 = 1e-9;

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

fn close(got: f64, want: f64, what: &str) {
    let scale = want.abs().max(f64::MIN_POSITIVE);
    assert!(
        (got - want).abs() <= TOL * scale,
        "{what}: got {got}, want {want}"
    );
}

fn check_grad(got: &[f64], want: &[f64], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        close(*g, *w, &format!("{what} gradient {i}"));
    }
}

#[test]
fn reference_rows_agree_with_mpmath() {
    let mut rows = 0;
    for line in TSV.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        let (name, v, u) = (f[0], list(f[2]), list(f[3]));
        let value: f64 = f[4].parse().unwrap();
        let (grad, sd): (Vec<f64>, f64) = (list(f[5]), f[6].parse().unwrap());
        let what = format!("{name} case {}", f[1]);
        match name {
            "changeover_weight" => {
                let p = changeover_weight_propagate([v[0], v[1]], [u[0], u[1]], None).unwrap();
                let plain = changeover_weight(v[0], v[1]).unwrap();
                assert_eq!(p.output.value.to_bits(), plain.to_bits());
                close(p.output.value, value, &what);
                check_grad(&p.gradient, &grad, &what);
                close(p.output.std_dev, sd, &what);
            }
            "changeover_weight_derivative" => {
                let p = changeover_weight_derivative_propagate([v[0], v[1]], [u[0], u[1]], None)
                    .unwrap();
                let plain = changeover_weight_derivative(v[0], v[1]).unwrap();
                assert_eq!(p.output.value.to_bits(), plain.to_bits());
                close(p.output.value, value, &what);
                check_grad(&p.gradient, &grad, &what);
                close(p.output.std_dev, sd, &what);
            }
            "mutual_hill_radius" => {
                let p = mutual_hill_radius_propagate(
                    [v[0], v[1], v[2], v[3], v[4]],
                    [u[0], u[1], u[2], u[3], u[4]],
                    None,
                )
                .unwrap();
                let plain = mutual_hill_radius(v[0], v[1], v[2], v[3], v[4]).unwrap();
                assert_eq!(p.output.value.to_bits(), plain.to_bits());
                close(p.output.value, value, &what);
                check_grad(&p.gradient, &grad, &what);
                close(p.output.std_dev, sd, &what);
            }
            "hill_radius" => {
                let p =
                    hill_radius_propagate([v[0], v[1], v[2], v[3]], [u[0], u[1], u[2], u[3]], None)
                        .unwrap();
                let plain = hill_radius(v[0], v[1], v[2], v[3]).unwrap();
                assert_eq!(p.output.value.to_bits(), plain.to_bits());
                close(p.output.value, value, &what);
                check_grad(&p.gradient, &grad, &what);
                close(p.output.std_dev, sd, &what);
            }
            _ => {
                let r = henon_units_hm86_propagate([v[0], v[1], v[2]], [u[0], u[1], u[2]], None)
                    .unwrap();
                let plain = henon_units_hm86(v[0], v[1], v[2]).unwrap();
                let (field, bits) = match name {
                    "henon_units_hm86_length" => (r.length, plain.length.to_bits()),
                    "henon_units_hm86_mass" => (r.mass, plain.mass.to_bits()),
                    "henon_units_hm86_time" => (r.time, plain.time.to_bits()),
                    other => panic!("unknown function {other}"),
                };
                let out = field.unwrap();
                assert_eq!(out.value.to_bits(), bits);
                close(out.value, value, &what);
                close(out.std_dev, sd, &what);
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 14);
}
