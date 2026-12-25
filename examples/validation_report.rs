//! Writes the validation report (one JSON line per function and type) to the path in the first argument.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;

#[path = "validation_report_more/mod.rs"]
mod more;

use common::Case;
use ricemath_nbody::composition::{triple_jump6, triple_jump8, yoshida4, yoshida6};
use ricemath_nbody::encounter::{closest_pair, linear_closest_approach};
use ricemath_nbody::gravity::{accelerations, energy};
use ricemath_nbody::invariants::{
    angular_momentum, center_of_mass, momentum, to_center_of_mass_frame,
};
use ricemath_nbody::jacobi::{from_jacobi, to_jacobi};
use ricemath_nbody::leapfrog::{leapfrog_dkd, leapfrog_kdk};
use ricemath_nbody::timescales::{
    hill_radius, min_crossing_time, min_free_fall_time, virial_ratio,
};
use ricemath_nbody::{Error, Float};

type Step<T> =
    fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

fn acc_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let mut acc = c.work();
    accelerations(&c.mu(), &c.pos(), c.arg(0), &mut acc)?;
    Ok(acc.concat())
}

fn energy_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![energy(&c.mu(), &c.pos(), &c.vel(), c.arg(0))?])
}

fn state<T: Float>(c: &Case, integrate: Step<T>) -> Result<Vec<T>, Error> {
    let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work());
    integrate(
        &c.mu(),
        &mut p,
        &mut v,
        &mut a,
        c.arg(0),
        c.arg(1),
        c.steps(2),
    )?;
    Ok(common::flat(&p, &v))
}

fn to_t<T: Float>(index: usize) -> T {
    u16::try_from(index).map_or(T::ZERO, T::from)
}

fn pair_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let (i, j, d) = closest_pair(&c.pos())?;
    Ok(vec![to_t(i), to_t(j), d])
}

fn linear_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(linear_closest_approach(c.vec3(0), c.vec3(3), c.vec3(6), c.vec3(9), c.arg(12))?.to_vec())
}

fn momentum_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(momentum(&c.mu(), &c.vel())?.to_vec())
}

fn angular_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(angular_momentum(&c.mu(), &c.pos(), &c.vel())?.to_vec())
}

fn com_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(center_of_mass(&c.mu(), &c.pos(), &c.vel())?.concat())
}

fn frame_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let (mut p, mut v) = (c.pos(), c.vel());
    to_center_of_mass_frame(&c.mu(), &mut p, &mut v)?;
    Ok(common::flat(&p, &v))
}

fn forward_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let (mut p, mut v) = (c.work(), vec![[T::ZERO; 3]; c.mu::<T>().len()]);
    to_jacobi(&c.mu(), &c.pos(), &c.vel(), &mut p, &mut v)?;
    Ok(common::flat(&p, &v))
}

fn inverse_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let (mut p, mut v) = (c.work(), vec![[T::ZERO; 3]; c.mu::<T>().len()]);
    from_jacobi(&c.mu(), &c.pos(), &c.vel(), &mut p, &mut v)?;
    Ok(common::flat(&p, &v))
}

fn free_fall_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![min_free_fall_time(&c.mu(), &c.pos())?])
}

fn crossing_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![min_crossing_time(&c.pos(), &c.vel())?])
}

fn hill_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![hill_radius(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?])
}

fn virial_case<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![virial_ratio(&c.mu(), &c.pos(), &c.vel(), c.arg(0))?])
}

type Case64 = fn(&Case) -> Result<Vec<f64>, Error>;
type Case32 = fn(&Case) -> Result<Vec<f32>, Error>;

fn line(out: &mut String, name: &str, ty: &str, r: &common::Report) -> Result<(), String> {
    if out.len() > 2 {
        out.push_str(",\n");
    }
    write!(
        out,
        "{{\"function\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":\"{:.3e}\"}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
    .map_err(|e| e.to_string())
}

fn both(out: &mut String, name: &str, c64: Case64, c32: Case32) -> Result<(), String> {
    line(out, name, "f64", &common::replay::<f64, _>(name, c64)?)?;
    line(out, name, "f32", &common::replay::<f32, _>(name, c32)?)
}

fn pair(
    out: &mut String,
    name: &str,
    r64: Result<common::Report, String>,
    r32: Option<Result<common::Report, String>>,
) -> Result<(), String> {
    line(
        out,
        name,
        "f64",
        &r64.map_err(|e| format!("{name} f64: {e}"))?,
    )?;
    match r32 {
        Some(r) => line(
            out,
            name,
            "f32",
            &r.map_err(|e| format!("{name} f32: {e}"))?,
        ),
        None => Ok(()),
    }
}

/// The functions that have their own reference files (`tests/data/`), in both types.
fn more_entries(out: &mut String) -> Result<(), String> {
    for name in ["suzuki4", "suzuki6"] {
        pair(
            out,
            name,
            more::suzuki_rows::<f64>(name),
            Some(more::suzuki_rows::<f32>(name)),
        )?;
    }
    for name in [
        "changeover_weight",
        "changeover_weight_derivative",
        "mutual_hill_radius",
    ] {
        pair(
            out,
            name,
            more::changeover_rows::<f64>(name),
            Some(more::changeover_rows::<f32>(name)),
        )?;
    }
    pair(
        out,
        "linear_collision_time",
        more::collision_rows::<f64>(),
        Some(more::collision_rows::<f32>()),
    )?;
    pair(
        out,
        "merge_pair",
        more::merge_rows::<f64>(),
        Some(more::merge_rows::<f32>()),
    )?;
    for name in [
        "inertia_tensor",
        "moment_of_inertia",
        "moment_of_inertia_rate",
    ] {
        pair(
            out,
            name,
            more::inertia_rows::<f64>(name),
            Some(more::inertia_rows::<f32>(name)),
        )?;
    }
    for name in [
        "pair_semi_major_axis",
        "pair_eccentricity",
        "min_pair_period",
    ] {
        pair(
            out,
            name,
            more::pair_rows::<f64>(name),
            Some(more::pair_rows::<f32>(name)),
        )?;
    }
    more_entries_two(out)
}

fn more_entries_two(out: &mut String) -> Result<(), String> {
    pair(
        out,
        "kepler_drift",
        more::drift_rows::<f64>(),
        Some(more::drift_rows::<f32>()),
    )?;
    pair(
        out,
        "wisdom_holman",
        more::wisdom_rows::<f64>(),
        Some(more::wisdom_rows::<f32>()),
    )?;
    pair(
        out,
        "leapfrog_kdk_compensated",
        more::compensated_rows::<f64>(),
        Some(more::compensated_rows::<f32>()),
    )?;
    pair(
        out,
        "hybrid_c99",
        more::hybrid_rows::<f64>(true),
        Some(more::hybrid_rows::<f32>(true)),
    )?;
    pair(
        out,
        "hybrid_dll98",
        more::hybrid_rows::<f64>(false),
        Some(more::hybrid_rows::<f32>(false)),
    )?;
    pair(out, "accelerations_tree_bh86", more::tree_rows(), None)?;
    pair(out, "accelerations_tiled_nhp07", more::tiled_rows(), None)?;
    pair(out, "to_henon_hm86", more::units_rows(), None)
}

fn later_entries(out: &mut String) -> Result<(), String> {
    both(
        out,
        "leapfrog_kdk",
        |c| state(c, leapfrog_kdk),
        |c| state(c, leapfrog_kdk),
    )?;
    both(
        out,
        "leapfrog_dkd",
        |c| state(c, leapfrog_dkd),
        |c| state(c, leapfrog_dkd),
    )?;
    both(out, "min_free_fall_time", free_fall_case, free_fall_case)?;
    both(out, "min_crossing_time", crossing_case, crossing_case)?;
    both(out, "hill_radius", hill_case, hill_case)?;
    both(out, "virial_ratio", virial_case, virial_case)?;
    Ok(())
}

fn main() -> Result<(), String> {
    let path = std::env::args()
        .nth(1)
        .ok_or_else(|| "usage: validation_report <output path>".to_string())?;
    let mut out = String::from("[\n");
    both(
        &mut out,
        "yoshida4",
        |c| state(c, yoshida4),
        |c| state(c, yoshida4),
    )?;
    both(
        &mut out,
        "triple_jump6",
        |c| state(c, triple_jump6),
        |c| state(c, triple_jump6),
    )?;
    both(
        &mut out,
        "triple_jump8",
        |c| state(c, triple_jump8),
        |c| state(c, triple_jump8),
    )?;
    both(&mut out, "closest_pair", pair_case, pair_case)?;
    both(
        &mut out,
        "linear_closest_approach",
        linear_case,
        linear_case,
    )?;
    both(&mut out, "accelerations", acc_case, acc_case)?;
    both(&mut out, "energy", energy_case, energy_case)?;
    both(&mut out, "momentum", momentum_case, momentum_case)?;
    both(&mut out, "angular_momentum", angular_case, angular_case)?;
    both(&mut out, "center_of_mass", com_case, com_case)?;
    both(&mut out, "to_center_of_mass_frame", frame_case, frame_case)?;
    both(&mut out, "to_jacobi", forward_case, forward_case)?;
    both(&mut out, "from_jacobi", inverse_case, inverse_case)?;
    later_entries(&mut out)?;
    both(
        &mut out,
        "yoshida6",
        |c| state(c, yoshida6),
        |c| state(c, yoshida6),
    )?;
    more_entries(&mut out)?;
    out.push_str("\n]\n");
    std::fs::write(&path, out).map_err(|e| format!("{path}: {e}"))
}
