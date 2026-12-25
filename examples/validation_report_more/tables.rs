//! Readers of the table files of `tests/data/` with one value per row.

use super::{Check, Got, fields, list, num, one_x, settle, table, triples, typed};
use crate::common::{self, Report};
use ricemath_nbody::composition::{suzuki4, suzuki6};
use ricemath_nbody::encounter::{
    changeover_weight, changeover_weight_derivative, mutual_hill_radius,
};
use ricemath_nbody::invariants::{inertia_tensor, moment_of_inertia, moment_of_inertia_rate};
use ricemath_nbody::jacobi::{kepler_drift, wisdom_holman};
use ricemath_nbody::leapfrog::leapfrog_kdk_compensated;
use ricemath_nbody::timescales::{min_pair_period, pair_eccentricity, pair_semi_major_axis};
use ricemath_nbody::{Error, Float};

fn pick<T: Float>(f64_text: &'static str, f32_text: &'static str) -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        f64_text
    } else {
        f32_text
    }
}

fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

fn whole(v: f64) -> u32 {
    format!("{v}").parse().unwrap_or(0)
}

fn scalar<T: Float>(r: Result<T, Error>) -> Got {
    r.map(|y| vec![y.to_f64()])
}

/// `changeover_weight`, `changeover_weight_derivative` and `mutual_hill_radius`
/// (`tests/changeover.rs`: `|y - o| <= k eps scale`).
pub(crate) fn changeover_rows<T: Float>(function: &str) -> Result<Report, String> {
    let mut rep = Report::default();
    let text = pick::<T>(
        include_str!("../../tests/data/changeover.tsv"),
        include_str!("../../tests/data/changeover_f32.tsv"),
    );
    for row in table(text) {
        let [name, case, args, error, o, scale, k, x] = fields::<8>(&row)?;
        if name != function {
            continue;
        }
        rep.rows += 1;
        let a = typed::<T>(&list(args)?);
        let got = match (function, a.as_slice()) {
            ("changeover_weight", [r, s]) => scalar(changeover_weight(*r, *s)),
            ("changeover_weight_derivative", [r, s]) => {
                scalar(changeover_weight_derivative(*r, *s))
            }
            ("mutual_hill_radius", [a, b, c, d, e]) => {
                scalar(mutual_hill_radius(*a, *b, *c, *d, *e))
            }
            _ => Ok(Vec::new()),
        };
        let (o, scale) = (num(o)?, num(scale)?);
        let check = Check::new(eps::<T>(), o, scale, num(k)?).with_x(x, (o - num(x)?).abs())?;
        settle(
            &mut rep,
            &format!("{function} {case}"),
            &got,
            error,
            0,
            &check,
        )?;
    }
    Ok(rep)
}

/// `moment_of_inertia`, `moment_of_inertia_rate`, `inertia_tensor` (`tests/inertia.rs`).
pub(crate) fn inertia_rows<T: Float>(function: &str) -> Result<Report, String> {
    let mut rep = Report::default();
    let text = pick::<T>(
        include_str!("../../tests/data/inertia.tsv"),
        include_str!("../../tests/data/inertia_f32.tsv"),
    );
    for row in table(text) {
        let [name, case, mu, pos, vel, error, o, scale, k, x] = fields::<10>(&row)?;
        if name != function {
            continue;
        }
        rep.rows += 1;
        let mu = typed::<T>(&list(mu)?);
        let (mut p, mut v) = (triples::<T>(&list(pos)?), triples::<T>(&list(vel)?));
        if *case == *"short_pos" {
            p.pop();
        }
        if *case == *"short_vel" {
            v.pop();
        }
        let got: Got = match function {
            "moment_of_inertia" => scalar(moment_of_inertia(&mu, &p)),
            "moment_of_inertia_rate" => scalar(moment_of_inertia_rate(&mu, &p, &v)),
            _ => inertia_tensor(&mu, &p)
                .map(|t| t.into_iter().flatten().map(Float::to_f64).collect()),
        };
        let at = format!("{function} {case}");
        if error != "-" {
            settle(
                &mut rep,
                &at,
                &got,
                error,
                0,
                &Check::new(1.0, 0.0, 0.0, 0.0),
            )?;
            continue;
        }
        let factor = k.parse::<f64>().unwrap_or(16.0);
        let (os, ss, xs) = (list(o)?, list(scale)?, list(x)?);
        let before = rep.x_rows;
        for (i, ((o, s), x)) in os.iter().zip(&ss).zip(&xs).enumerate() {
            let bound = factor * eps::<T>() * s;
            let slack = (1e-12 * s - bound).max(0.0);
            let check = Check::new(eps::<T>(), *o, *s, factor).with_x(&x.to_string(), slack)?;
            settle(&mut rep, &at, &got, "-", i, &check)?;
        }
        one_x(&mut rep, before);
    }
    Ok(rep)
}

fn vectors<T: Float>(text: &str) -> Result<Vec<[T; 3]>, String> {
    let mut out = Vec::new();
    for part in text.split(';') {
        out.extend(triples::<T>(&list(part)?));
    }
    Ok(out)
}

/// `pair_semi_major_axis`, `pair_eccentricity`, `min_pair_period` (`tests/pair_elements.rs`).
pub(crate) fn pair_rows<T: Float>(function: &str) -> Result<Report, String> {
    let mut rep = Report::default();
    let text = pick::<T>(
        include_str!("../../tests/data/pair_elements.tsv"),
        include_str!("../../tests/data/pair_elements_f32.tsv"),
    );
    for row in table(text) {
        let [name, case, mu, pos, vel, error, o, scale, k, x] = fields::<10>(&row)?;
        if name != function {
            continue;
        }
        rep.rows += 1;
        let mu = typed::<T>(&list(mu)?);
        let (p, v) = (vectors::<T>(pos)?, vectors::<T>(vel)?);
        let one =
            |f: fn(T, [T; 3], [T; 3]) -> Result<T, Error>| match (mu.first(), p.first(), v.first())
            {
                (Some(m), Some(r), Some(w)) => scalar(f(*m, *r, *w)),
                _ => Ok(Vec::new()),
            };
        let got = match function {
            "pair_semi_major_axis" => one(pair_semi_major_axis),
            "pair_eccentricity" => one(pair_eccentricity),
            _ => scalar(min_pair_period(&mu, &p, &v)),
        };
        let scale = num(scale)?;
        let check = Check::new(eps::<T>(), num(o)?, scale, num(k)?).with_x(x, 0.05 * scale)?;
        settle(
            &mut rep,
            &format!("{function} {case}"),
            &got,
            error,
            0,
            &check,
        )?;
    }
    Ok(rep)
}

type Run<'a> = &'a dyn Fn(&[&str], &[f64], &[f64]) -> Got;

/// The rows of a file with the columns `function case args system index error o scale k x`.
/// `system` gives the numbers of a named system; `run` gives the result vector of a case.
fn grid(
    text: &str,
    function: &str,
    eps: f64,
    system: &dyn Fn(&str) -> Result<Vec<f64>, String>,
    run: Run<'_>,
) -> Result<Report, String> {
    let mut rep = Report::default();
    let mut last: Option<(String, Got)> = None;
    for row in table(text) {
        let [name, case, args, sys, index, error, o, scale, k, x] = fields::<10>(&row)?;
        if name != function {
            continue;
        }
        rep.rows += 1;
        if last.as_ref().is_none_or(|(l, _)| l != case) {
            last = Some((case.to_string(), run(&row, &list(args)?, &system(sys)?)));
        }
        let Some((_, got)) = last.as_ref() else {
            continue;
        };
        let scale = num(scale)?;
        let o = num(o)?;
        let slack = if function == "kepler_drift" {
            0.05 * scale
        } else {
            (o - num(x).unwrap_or(o)).abs()
        };
        let check = Check::new(eps, o, scale, num(k)?).with_x(x, slack)?;
        let at = format!("{function} {case} index={index}");
        let index = index.parse().map_err(|e| format!("{at}: {e}"))?;
        settle(&mut rep, &at, got, error, index, &check)?;
    }
    Ok(rep)
}

/// Splits the numbers of a system into masses, positions and velocities.
fn split<T: Float>(s: &[f64]) -> (Vec<T>, Vec<[T; 3]>, Vec<[T; 3]>) {
    let (mut mu, mut p, mut v) = (Vec::new(), Vec::new(), Vec::new());
    for b in s
        .chunks_exact(7)
        .filter_map(|c| <[f64; 7]>::try_from(c).ok())
    {
        let [m, x, y, z, a, b, c] = b.map(T::from_f64);
        mu.push(m);
        p.push([x, y, z]);
        v.push([a, b, c]);
    }
    (mu, p, v)
}

/// A case named `short_<array>` has one entry too few, `nan_<array>` and `inf_<array>` one bad entry.
fn corrupt<T: Float>(case: &str, name: &str, array: &mut Vec<[T; 3]>) {
    if case == format!("short_{name}") {
        array.pop();
    }
    if let Some(first) = array.first_mut() {
        if case == format!("nan_{name}") {
            first[1] = T::NAN;
        }
        if case == format!("inf_{name}") {
            first[2] = T::from_f64(f64::INFINITY);
        }
    }
}

fn state<T: Float>(p: &[[T; 3]], v: &[[T; 3]]) -> Vec<f64> {
    common::flat(p, v).iter().map(|y| y.to_f64()).collect()
}

fn named_system(text: &str, name: &str) -> Result<Vec<f64>, String> {
    let prefix = format!("# system\t{name}\t");
    let line = text
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .ok_or_else(|| format!("no system {name}"))?;
    list(line)
}

/// `suzuki4` and `suzuki6` (`tests/suzuki.rs`).
pub(crate) fn suzuki_rows<T: Float>(function: &str) -> Result<Report, String> {
    let text = pick::<T>(
        include_str!("../../tests/data/suzuki.tsv"),
        include_str!("../../tests/data/suzuki_f32.tsv"),
    );
    let run = |row: &[&str], args: &[f64], sys: &[f64]| -> Got {
        let (mu, mut p, mut v) = split::<T>(sys);
        let mut a = vec![[T::NAN; 3]; mu.len()];
        let case = row.get(1).copied().unwrap_or("");
        corrupt(case, "pos", &mut p);
        corrupt(case, "vel", &mut v);
        corrupt(case, "acc", &mut a);
        let [soft, dt, steps] = <[f64; 3]>::try_from(args).unwrap_or([f64::NAN; 3]);
        let (soft, dt) = (T::from_f64(soft), T::from_f64(dt));
        match function {
            "suzuki4" => suzuki4(&mu, &mut p, &mut v, &mut a, soft, dt, whole(steps)),
            _ => suzuki6(&mu, &mut p, &mut v, &mut a, soft, dt, whole(steps)),
        }
        .map(|()| state(&p, &v))
    };
    grid(text, function, eps::<T>(), &|s| named_system(text, s), &run)
}

fn fixture_system(name: &str) -> Result<Vec<f64>, String> {
    let source = if name == "circular" { "kepler" } else { name };
    let text = include_str!("../../tests/fixtures/systems.tsv");
    let line = text
        .lines()
        .find(|l| l.split('\t').next() == Some(source))
        .ok_or_else(|| format!("no system {source}"))?;
    let mut values = list(line.split('\t').nth(2).unwrap_or("-"))?;
    if name == "circular" {
        for (i, v) in [(7, 0.0), (11, 0.0), (12, 1.0), (13, 0.0)] {
            if let Some(slot) = values.get_mut(i) {
                *slot = v;
            }
        }
    }
    Ok(values)
}

/// `leapfrog_kdk_compensated` (`tests/leapfrog_compensated.rs`).
pub(crate) fn compensated_rows<T: Float>() -> Result<Report, String> {
    let text = pick::<T>(
        include_str!("../../tests/data/leapfrog_compensated.tsv"),
        include_str!("../../tests/data/leapfrog_compensated_f32.tsv"),
    );
    let run = |row: &[&str], args: &[f64], sys: &[f64]| -> Got {
        let (mu, mut p, mut v) = split::<T>(sys);
        let n = mu.len();
        let (mut a, mut pc, mut vc) = (
            vec![[T::NAN; 3]; n],
            vec![[T::ZERO; 3]; n],
            vec![[T::ZERO; 3]; n],
        );
        let case = row.get(1).copied().unwrap_or("");
        corrupt(case, "pos", &mut p);
        corrupt(case, "vel", &mut v);
        corrupt(case, "acc", &mut a);
        corrupt(case, "pos_c", &mut pc);
        corrupt(case, "vel_c", &mut vc);
        let [soft, dt, steps] = <[f64; 3]>::try_from(args).unwrap_or([f64::NAN; 3]);
        let (soft, dt) = (T::from_f64(soft), T::from_f64(dt));
        let corr = (pc.as_mut_slice(), vc.as_mut_slice());
        leapfrog_kdk_compensated(&mu, &mut p, &mut v, &mut a, corr, soft, dt, whole(steps))
            .map(|()| state(&p, &v))
    };
    grid(
        text,
        "leapfrog_kdk_compensated",
        eps::<T>(),
        &fixture_system,
        &run,
    )
}

/// `kepler_drift` (`tests/kepler_drift.rs`).
pub(crate) fn drift_rows<T: Float>() -> Result<Report, String> {
    let text = pick::<T>(
        include_str!("../../tests/data/kepler_drift.tsv"),
        include_str!("../../tests/data/kepler_drift_f32.tsv"),
    );
    let run = |_: &[&str], args: &[f64], _: &[f64]| -> Got {
        let Ok([gm, px, py, pz, vx, vy, vz, dt]) = <[f64; 8]>::try_from(args) else {
            return Ok(Vec::new());
        };
        let [gm, px, py, pz, vx, vy, vz, dt] = [gm, px, py, pz, vx, vy, vz, dt].map(T::from_f64);
        kepler_drift(gm, [px, py, pz], [vx, vy, vz], dt)
            .map(|s| s.into_iter().flatten().map(Float::to_f64).collect())
    };
    grid(text, "kepler_drift", eps::<T>(), &|_| Ok(Vec::new()), &run)
}

fn set<X>(v: &mut [X], i: usize, x: X) {
    if let Some(slot) = v.get_mut(i) {
        *slot = x;
    }
}

fn wisdom_error<T: Float>(case: &str) -> Option<Error> {
    let mut mu = vec![T::ONE, T::from_f64(0.001)];
    let mut p = vec![[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
    let mut v = vec![[T::ZERO; 3], [T::ZERO, T::ONE, T::ZERO]];
    let (mut a, mut jp, mut jv) = (p.clone(), p.clone(), p.clone());
    let mut dt = T::from_f64(0.01);
    match case {
        "empty" => mu.clear(),
        "negative_mu" => set(&mut mu, 1, -T::ONE),
        "nan_mu" => set(&mut mu, 1, T::NAN),
        "central_zero" => set(&mut mu, 0, T::ZERO),
        "short_pos" => p.truncate(1),
        "nan_pos" => set(&mut p, 0, [T::NAN, T::ZERO, T::ZERO]),
        "short_vel" => v.truncate(1),
        "nan_vel" => set(&mut v, 0, [T::NAN, T::ZERO, T::ZERO]),
        "short_acc" => a.truncate(1),
        "nan_dt" => dt = T::NAN,
        "short_jpos" => jp.truncate(1),
        "short_jvel" => jv.truncate(1),
        "collision" => set(&mut p, 1, [T::ZERO; 3]),
        "inner_zero" => {
            mu.push(T::ZERO);
            p.push([T::HALF, T::ZERO, T::ZERO]);
            set(&mut mu, 1, T::ONE);
            for scratch in [&mut v, &mut a, &mut jp, &mut jv] {
                scratch.push([T::ZERO; 3]);
            }
        }
        "overflow" => mu.fill(T::from_f64(if T::MANTISSA_DIGITS == 53 {
            1e308
        } else {
            3e38
        })),
        _ => return None,
    }
    wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut jp, &mut jv, dt, 1).err()
}

/// `wisdom_holman` (`tests/wisdom_holman.rs`).
pub(crate) fn wisdom_rows<T: Float>() -> Result<Report, String> {
    let mut rep = Report::default();
    let text = pick::<T>(
        include_str!("../../tests/data/wisdom_holman.tsv"),
        include_str!("../../tests/data/wisdom_holman_f32.tsv"),
    );
    for row in table(text) {
        let [_, case, mu, pos, vel, dt, steps, error, o, scale, k, x] = fields::<12>(&row)?;
        rep.rows += 1;
        if error != "-" {
            rep.error_rows += 1;
            let got = wisdom_error::<T>(case).ok_or_else(|| format!("{case}: no error"))?;
            let name = match got {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                _ => "NoValue".to_string(),
            };
            if name != error {
                return Err(format!("{case}: expected {error}, got {name}"));
            }
            continue;
        }
        let mu = typed::<T>(&list(mu)?);
        let (mut p, mut v) = (triples::<T>(&list(pos)?), triples::<T>(&list(vel)?));
        let (mut a, mut jp, mut jv) = (p.clone(), p.clone(), p.clone());
        let dt = T::from_f64(num(dt)?);
        wisdom_holman(
            &mu,
            &mut p,
            &mut v,
            &mut a,
            &mut jp,
            &mut jv,
            dt,
            whole(num(steps)?),
        )
        .map_err(|e| format!("{case}: {e:?}"))?;
        let got: Vec<f64> = state(&p, &v);
        let (scale, k) = (num(scale)?, num(k)?);
        let (os, xs) = (list(o)?, list(x)?);
        let before = rep.x_rows;
        for (i, (o, x)) in os.iter().zip(&xs).enumerate() {
            let check =
                Check::new(eps::<T>(), *o, scale, k).with_x(&x.to_string(), 0.05 * scale)?;
            settle(
                &mut rep,
                &format!("wisdom_holman {case}"),
                &Ok(got.clone()),
                "-",
                i,
                &check,
            )?;
        }
        one_x(&mut rep, before);
    }
    Ok(rep)
}
