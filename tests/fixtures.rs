//! Checks of the fixture files themselves: both files hold every function of the plan, each
//! value row has a bound, each error row has none, and the hard cases of `PLAN.md` have rows.

mod common;

use common::Case;
use ricemath_nbody::{Error, Float};

const PLAN: [&str; 20] = [
    "accelerations",
    "angular_momentum",
    "center_of_mass",
    "closest_pair",
    "energy",
    "from_jacobi",
    "hill_radius",
    "leapfrog_dkd",
    "leapfrog_kdk",
    "linear_closest_approach",
    "min_crossing_time",
    "min_free_fall_time",
    "momentum",
    "to_center_of_mass_frame",
    "to_jacobi",
    "triple_jump6",
    "triple_jump8",
    "virial_ratio",
    "yoshida4",
    "yoshida6",
];

/// The oracle values of the case of row `c` (and the stated error of an error row).
fn oracle<T: Float>(all: &[Case], c: &Case) -> Result<Vec<T>, Error> {
    if c.error != "-" {
        return Err(match c.error.strip_prefix("InvalidInput:") {
            Some(n) => Error::InvalidInput {
                name: Box::leak(n.to_string().into_boxed_str()),
                reason: "oracle",
            },
            None => Error::NoValue { reason: "oracle" },
        });
    }
    let rows: Vec<&Case> = all
        .iter()
        .filter(|r| r.function == c.function && r.label == c.label)
        .collect();
    let mut v = vec![T::ZERO; rows.iter().map(|r| r.index + 1).max().unwrap_or(0)];
    for r in rows {
        v[r.index] = T::from_f64(r.o);
    }
    Ok(v)
}

fn check<T: Float>() {
    let (name, cases) = common::cases::<T>().unwrap();
    let mut names: Vec<&str> = cases.iter().map(|c| c.function.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names, PLAN, "{name}");
    for c in &cases {
        if c.error == "-" {
            assert!(c.o.is_finite(), "{name}: {c:?}");
        } else {
            assert!(c.o.is_nan(), "{name}: {c:?}");
            assert!(
                c.error == "NoValue" || c.error.starts_with("InvalidInput:"),
                "{name}: {c:?}"
            );
        }
    }
    // The hard cases: a system far from the origin, a mass ratio of 1e9, a close pair with and
    // without softening, a near miss, a negative step, and both kinds of error.
    for (function, label) in [
        ("leapfrog_kdk", "far_dt0.01_n50"),
        ("triple_jump8", "chain5_dt0.01_n20"),
        ("yoshida4", "kepler_dt-0.01_n100"),
        ("yoshida4", "close_dt0.001_n50"),
        ("accelerations", "close_s0.0"),
        ("accelerations", "tiny_s0.0"),
        ("to_jacobi", "chain5"),
        ("linear_closest_approach", "near_miss"),
        ("to_center_of_mass_frame", "far"),
    ] {
        assert!(
            cases
                .iter()
                .any(|c| c.function == function && c.label == label),
            "{name}: no rows of {function} {label}"
        );
    }
}

/// The oracle values themselves pass the replay of every function (rounded to the type for
/// the f32 file): the bounds hold the rounding of the result, and each label names one case.
#[test]
fn the_oracle_passes_every_row() {
    for function in PLAN {
        let (_, all) = common::cases::<f64>().unwrap();
        common::replay::<f64, _>(function, |c| oracle(&all, c)).unwrap();
        let (_, all) = common::cases::<f32>().unwrap();
        common::replay::<f32, _>(function, |c| oracle(&all, c)).unwrap();
    }
}

#[test]
fn both_files_hold_the_plan() {
    check::<f64>();
    check::<f32>();
}
