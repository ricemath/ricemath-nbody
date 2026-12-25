//! Report entries of the functions whose reference rows are in `tests/data/` (and the
//! `fresh_points.tsv` rows of `merge_pair`). Each reader uses the file, the columns and the
//! tolerance of the test of the function in `tests/`. The unit of `worst` is `eps * scale`.

use super::common::Report;
use ricemath_nbody::{Error, Float};

mod flows;
mod tables;

/// The bound of one value row: `|y - o| <= k * eps * scale`, and the X value when there is one.
pub(crate) struct Check {
    eps: f64,
    o: f64,
    scale: f64,
    k: f64,
    x: Option<(f64, f64)>,
}

impl Check {
    pub(crate) fn new(eps: f64, o: f64, scale: f64, k: f64) -> Self {
        Self {
            eps,
            o,
            scale,
            k,
            x: None,
        }
    }

    /// Adds the independent value `x` and the slack of its bound (the bound is `k eps scale + slack`).
    pub(crate) fn with_x(mut self, x: &str, slack: f64) -> Result<Self, String> {
        if x != "-" {
            self.x = Some((num(x)?, slack));
        }
        Ok(self)
    }

    /// The bound `k * eps * scale`.
    pub(crate) fn bound(&self) -> f64 {
        self.k * self.eps * self.scale
    }

    /// Counts the value `y` in the report; an error when it is outside the bound.
    pub(crate) fn apply(&self, rep: &mut Report, at: &str, y: f64) -> Result<(), String> {
        let unit = self.eps * self.scale;
        let err = (y - self.o).abs();
        if unit > 0.0 && err.is_finite() {
            rep.worst = rep.worst.max(err / unit);
        }
        if !y.is_finite() || err.is_nan() || err > self.bound() {
            return Err(format!(
                "{at}: got {y:e}, oracle {:e}, bound {:e}",
                self.o,
                self.bound()
            ));
        }
        if let Some((x, slack)) = self.x {
            rep.x_rows += 1;
            if (y - x).abs() > self.bound() + slack {
                return Err(format!("{at}: route X: got {y:e}, x {x:e}"));
            }
        }
        Ok(())
    }
}

/// A number of a table; `-` is NaN.
pub(crate) fn num(s: &str) -> Result<f64, String> {
    if s == "-" {
        return Ok(f64::NAN);
    }
    s.parse().map_err(|e| format!("bad number {s:?}: {e}"))
}

/// A comma list of numbers (`-` is the empty list).
pub(crate) fn list(s: &str) -> Result<Vec<f64>, String> {
    if s == "-" || s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',').map(num).collect()
}

/// The data rows of a table: no comment line and no column line.
pub(crate) fn table(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| l.split('\t').collect())
        .collect()
}

/// The numbers of a list in the type.
pub(crate) fn typed<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|x| T::from_f64(*x)).collect()
}

/// The vectors of a flat list.
pub(crate) fn triples<T: Float>(v: &[f64]) -> Vec<[T; 3]> {
    v.chunks_exact(3)
        .filter_map(|c| <[f64; 3]>::try_from(c).ok())
        .map(|c| c.map(T::from_f64))
        .collect()
}

/// The result of a case as numbers; the error is kept for the rows that expect one.
pub(crate) type Got = Result<Vec<f64>, Error>;

fn error_matches(want: &str, got: &Error) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => want == "NoValue" && matches!(got, Error::NoValue { .. }),
    }
}

/// Counts an error row, or checks the value `index` of the result against `check`.
pub(crate) fn settle(
    rep: &mut Report,
    at: &str,
    got: &Got,
    error: &str,
    index: usize,
    check: &Check,
) -> Result<(), String> {
    if error != "-" {
        rep.error_rows += 1;
        return match got {
            Err(e) if error_matches(error, e) => Ok(()),
            _ => Err(format!("{at}: expected {error}, got {got:?}")),
        };
    }
    let values = got.as_ref().map_err(|e| format!("{at}: error {e:?}"))?;
    let y = values
        .get(index)
        .ok_or_else(|| format!("{at}: no value {index}"))?;
    check.apply(rep, at, *y)
}

/// The fields of a row, or an error that names the row.
pub(crate) fn fields<'a, const N: usize>(row: &[&'a str]) -> Result<[&'a str; N], String> {
    <[&str; N]>::try_from(row).map_err(|_| format!("bad row {row:?}: want {N} fields"))
}

/// Counts a row of several values as one row with an X value.
pub(crate) fn one_x(rep: &mut Report, before: usize) {
    rep.x_rows = before + usize::from(rep.x_rows > before);
}

pub(crate) use flows::{
    collision_rows, hybrid_rows, merge_rows, tiled_rows, tree_rows, units_rows,
};
pub(crate) use tables::{
    changeover_rows, drift_rows, inertia_rows, pair_rows, suzuki_rows, wisdom_rows,
    compensated_rows,
};
