//! Readers of the files that have their own layout.

use super::{Check, fields, list, num, table, triples, typed};
use crate::common::Report;
use ricemath_nbody::Float;
use ricemath_nbody::encounter::{linear_collision_time, merge_pair};
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
use ricemath_nbody::units::to_henon_hm86;

fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// `linear_collision_time` (`tests/collision.rs`: `|t - o| <= 4 eps max(1, |o|)`; `none` is no hit).
pub(crate) fn collision_rows<T: Float>() -> Result<Report, String> {
    let mut rep = Report::default();
    let text = if T::MANTISSA_DIGITS == 53 {
        include_str!("../../tests/data/collision.tsv")
    } else {
        include_str!("../../tests/data/collision_f32.tsv")
    };
    for row in table(text) {
        let [name, case, args, _, t] = fields::<5>(&row)?;
        if name != "linear_collision_time" {
            continue;
        }
        rep.rows += 1;
        let a = typed::<T>(&list(args)?);
        let [
            r1x,
            r1y,
            r1z,
            v1x,
            v1y,
            v1z,
            r2x,
            r2y,
            r2z,
            v2x,
            v2y,
            v2z,
            radius,
            dt,
        ] = <[T; 14]>::try_from(a).map_err(|_| format!("{case}: want 14 arguments"))?;
        let got = linear_collision_time(
            [r1x, r1y, r1z],
            [v1x, v1y, v1z],
            [r2x, r2y, r2z],
            [v2x, v2y, v2z],
            radius,
            dt,
        )
        .map_err(|e| format!("{case}: {e:?}"))?;
        if t == "none" {
            if got.is_some() {
                return Err(format!("{case}: expected no collision"));
            }
            continue;
        }
        let o = num(t)?;
        let y = got.ok_or_else(|| format!("{case}: expected a collision"))?;
        Check::new(eps::<T>(), o, o.abs().max(1.0), 4.0).apply(&mut rep, case, y.to_f64())?;
    }
    Ok(rep)
}

/// `merge_pair` (rows of `tests/sverif/generated/fresh_points.tsv`; `tests/sverif.rs`: `k = 16`).
pub(crate) fn merge_rows<T: Float>() -> Result<Report, String> {
    let mut rep = Report::default();
    let ty = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    for row in table(text) {
        let [name, t, inputs, index, o, scale, _, _, _] = fields::<9>(&row)?;
        if name != "merge_pair" || t != ty {
            continue;
        }
        rep.rows += 1;
        let x: Vec<f64> = inputs.split(' ').map(num).collect::<Result<_, _>>()?;
        let (a, b) = (
            x.get(1..7).map(triples::<T>).unwrap_or_default(),
            x.get(8..14).map(triples::<T>).unwrap_or_default(),
        );
        let ([r1, v1], [r2, v2], Some(m1), Some(m2)) = (
            <[[T; 3]; 2]>::try_from(a).map_err(|_| "merge_pair: bad inputs")?,
            <[[T; 3]; 2]>::try_from(b).map_err(|_| "merge_pair: bad inputs")?,
            x.first(),
            x.get(7),
        ) else {
            return Err("merge_pair: bad inputs".to_string());
        };
        let (mu, p, v) = merge_pair(T::from_f64(*m1), r1, v1, T::from_f64(*m2), r2, v2)
            .map_err(|e| format!("merge_pair: {e:?}"))?;
        let all: Vec<f64> = [mu].into_iter().chain(p).chain(v).map(T::to_f64).collect();
        let i: usize = index.parse().map_err(|e| format!("merge_pair: {e}"))?;
        let y = all.get(i).ok_or("merge_pair: no value")?;
        Check::new(eps::<T>(), num(o)?, num(scale)?, 16.0).apply(&mut rep, "merge_pair", *y)?;
    }
    Ok(rep)
}

/// The rows of `tests/data/tree.tsv`: `mu x y z ax ay az` (softening 0.05).
fn tree_data() -> Result<Vec<Vec<f64>>, String> {
    include_str!("../../tests/data/tree.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(num).collect())
        .collect()
}

type Field = Vec<[f64; 3]>;

/// The largest error of a body, relative to the size of its reference vector, in the report.
fn relative(rep: &mut Report, rows: &[Vec<f64>], fields: &[Field]) -> Result<(), String> {
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    for (i, row) in rows.iter().enumerate() {
        let mut rel = 0.0_f64;
        for got in fields {
            let g = got.get(i).ok_or("tree: short result")?;
            let r = row.get(4..7).ok_or("tree: short row")?;
            let d: Vec<f64> = g.iter().zip(r).map(|(a, b)| a - b).collect();
            rel = rel.max(norm(&d) / norm(r));
        }
        Check::new(f64::EPSILON, 0.0, 1.0, 1e-12 / f64::EPSILON).apply(rep, "tree", rel)?;
        rep.rows += 1;
    }
    Ok(())
}

fn masses(rows: &[Vec<f64>]) -> (Vec<f64>, Field) {
    let mu = rows.iter().filter_map(|v| v.first().copied()).collect();
    let pos = rows
        .iter()
        .filter_map(|v| v.get(1..4).and_then(|p| <[f64; 3]>::try_from(p).ok()))
        .collect();
    (mu, pos)
}

/// `accelerations_tree_bh86` with `theta = 0` (`tests/gravity_tree_bh86.rs`: below `1e-12`).
pub(crate) fn tree_rows() -> Result<Report, String> {
    let rows = tree_data()?;
    let (mu, pos) = masses(&rows);
    let mut acc = vec![[f64::NAN; 3]; mu.len()];
    let (mut nodes, mut order) = (vec![TreeNode::EMPTY; 512], vec![0; mu.len()]);
    let work = TreeWork {
        nodes: &mut nodes,
        order: &mut order,
    };
    accelerations_tree_bh86(&mu, &pos, 0.05, 0.0, work, &mut acc)
        .map_err(|e| format!("tree: {e:?}"))?;
    let mut rep = Report::default();
    relative(&mut rep, &rows, &[acc])?;
    Ok(rep)
}

/// `accelerations_tiled_nhp07` for five tile sizes (`tests/gravity_tiled_nhp07.rs`: below `1e-12`).
pub(crate) fn tiled_rows() -> Result<Report, String> {
    let rows = tree_data()?;
    let (mu, pos) = masses(&rows);
    let mut all = Vec::new();
    for tile in [1, 5, 16, 48, 1000] {
        let mut acc = vec![[f64::NAN; 3]; mu.len()];
        accelerations_tiled_nhp07(&mu, &pos, 0.05, tile, &mut acc)
            .map_err(|e| format!("tiled: {e:?}"))?;
        all.push(acc);
    }
    let mut rep = Report::default();
    relative(&mut rep, &rows, &all)?;
    Ok(rep)
}

/// The largest coordinate error of a hybrid run to `t = 6` (`tests/hybrid.rs`: below `5e-5`
/// in `f64` and `1e-4` in `f32`, 60 steps, `r_crit = 0.08`). `levels == 0` is `hybrid_c99`.
pub(crate) fn hybrid_rows<T: Float>(c99: bool) -> Result<Report, String> {
    let data: Vec<Vec<f64>> = include_str!("../../tests/data/hybrid.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(num).collect::<Result<_, _>>())
        .collect::<Result<_, _>>()?;
    let col = |i: usize| -> Vec<f64> { data.iter().filter_map(|r| r.get(i).copied()).collect() };
    let n = data.len();
    let mu = typed::<T>(&col(1));
    let (x0, y0, vx0, vy0) = (col(2), col(3), col(4), col(5));
    let mut pos: Vec<[T; 3]> = x0
        .iter()
        .zip(&y0)
        .map(|(x, y)| [T::from_f64(*x), T::from_f64(*y), T::ZERO])
        .collect();
    let mut vel: Vec<[T; 3]> = vx0
        .iter()
        .zip(&vy0)
        .map(|(x, y)| [T::from_f64(*x), T::from_f64(*y), T::ZERO])
        .collect();
    let rc = vec![T::from_f64(0.08); n];
    let (mut q, mut v, mut close) = (pos.clone(), pos.clone(), vec![false; n]);
    let work = HybridWork {
        q: &mut q,
        v: &mut v,
        close: &mut close,
    };
    let dt = T::from_f64(0.1);
    if c99 {
        hybrid_c99(&mu, &mut pos, &mut vel, &rc, work, dt, 60, 8)
    } else {
        let shells = Shells {
            levels: 4,
            substeps: 3,
            ratio: T::HALF,
        };
        hybrid_dll98(&mu, &mut pos, &mut vel, &rc, work, dt, 60, shells)
    }
    .map_err(|e| format!("hybrid: {e:?}"))?;
    let want = [col(6), col(7), col(8), col(9)];
    let mut rep = Report::default();
    let bound = if T::MANTISSA_DIGITS == 53 { 5e-5 } else { 1e-4 };
    let mut worst = 0.0_f64;
    for i in 0..n {
        let got = [
            pos.get(i).map(|p| p[0]),
            pos.get(i).map(|p| p[1]),
            vel.get(i).map(|p| p[0]),
            vel.get(i).map(|p| p[1]),
        ];
        for (g, w) in got.iter().zip(&want) {
            let (g, w) = (
                g.ok_or("hybrid: short")?.to_f64(),
                w.get(i).ok_or("hybrid: short")?,
            );
            worst = worst.max((g - w).abs());
        }
        rep.rows += 1;
    }
    Check::new(eps::<T>(), 0.0, 1.0, bound / eps::<T>()).apply(&mut rep, "hybrid", worst)?;
    Ok(rep)
}

/// `to_henon_hm86` (`tests/units.rs`: `|a - b| <= 1e-12 max(|b|, 1e-3)`).
pub(crate) fn units_rows() -> Result<Report, String> {
    let all: Vec<Vec<f64>> = include_str!("../../tests/data/units.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(num).collect::<Result<_, _>>())
        .collect::<Result<_, _>>()?;
    let (body, unit) = all.split_at(all.len().saturating_sub(1));
    let part = |a: usize| -> Vec<Vec<f64>> {
        body.iter()
            .filter_map(|v| v.get(a..a + 7).map(<[f64]>::to_vec))
            .collect()
    };
    let (start, want) = (part(0), part(7));
    let split = |s: &[Vec<f64>], from: usize| -> Vec<f64> {
        s.iter().filter_map(|v| v.get(from).copied()).collect()
    };
    let mut mu = split(&start, 0);
    let mut pos: Field = start
        .iter()
        .filter_map(|v| v.get(1..4).and_then(|p| <[f64; 3]>::try_from(p).ok()))
        .collect();
    let mut vel: Field = start
        .iter()
        .filter_map(|v| v.get(4..7).and_then(|p| <[f64; 3]>::try_from(p).ok()))
        .collect();
    let u = to_henon_hm86(&mut mu, &mut pos, &mut vel).map_err(|e| format!("units: {e:?}"))?;
    let mut rep = Report::default();
    let check = |rep: &mut Report, y: f64, o: f64| {
        Check::new(f64::EPSILON, o, o.abs().max(1e-3), 1e-12 / f64::EPSILON).apply(rep, "units", y)
    };
    for (i, w) in want.iter().enumerate() {
        let (m, p, v) = (mu.get(i), pos.get(i), vel.get(i));
        let got: Vec<f64> = [m.copied()]
            .into_iter()
            .flatten()
            .chain(p.into_iter().flatten().copied())
            .chain(v.into_iter().flatten().copied())
            .collect();
        for (y, o) in got.iter().zip(w) {
            check(&mut rep, *y, *o)?;
        }
        rep.rows += 1;
    }
    let last = unit.first().ok_or("units: no unit row")?;
    for (y, o) in [u.mass, u.length, u.time].iter().zip(last) {
        check(&mut rep, *y, *o)?;
    }
    rep.rows += 1;
    Ok(rep)
}
