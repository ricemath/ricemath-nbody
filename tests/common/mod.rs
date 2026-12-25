//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/cases.tsv` (f64) or
//! `cases_f32.tsv` (f32). A row checks one component (`index`) of the result vector of one case.
//! The checks of the routes O and X are written in the header of each fixture file and in the
//! doc of [`replay`]. The helper collects every failed check and returns them as an `Err` with
//! the text `failed rows`; a test unwraps the result. Route P is in the test files.
//! `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|case| -> Result<Vec<T>, Error>` that returns
//! the whole result vector of the case. The accessors of [`Case`] give the inputs in the type:
//! [`Case::mu`], [`Case::pos`], [`Case::vel`] (the system of column `system`), [`Case::work`]
//! (a zero slice for `acc` or an output), [`Case::arg`], [`Case::steps`] and [`Case::vec3`]
//! (column `args`). A case named `short_pos`, `short_vel`, `short_acc` or `short_out` makes the
//! matching accessor give one entry too few. [`flat`] gives the result vector of a state: per
//! body `[x, y, z, vx, vy, vz]`. Examples:
//! `|c| { let mut acc = c.work(); accelerations(&c.mu(), &c.pos(), c.arg(0), &mut acc)?; Ok(acc.concat()) }`
//! and for an integrator
//! `|c| { let (mut p, mut v, mut a) = (c.pos(), c.vel(), c.work()); leapfrog_kdk(&c.mu(), &mut p, &mut v, &mut a, c.arg(0), c.arg(1), c.steps(2))?; Ok(common::flat(&p, &v)) }`.
//!
//! The helper uses no `panic!`, no `unwrap` and no indexing, so it compiles under the lint
//! tables also outside a test (an example can include it with `#[path]`).

use std::fs;
use std::path::PathBuf;

use ricemath_nbody::{Error, Float};

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// One row of a fixture file, with the system of the row (as f64 values).
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `case`: the name of the case.
    pub(crate) label: String,
    args: Vec<f64>,
    /// Column `system`: `-` or the name of a system of `tests/fixtures/systems.tsv`.
    pub(crate) system: String,
    /// Column `index`: the component of the result that the row checks.
    pub(crate) index: usize,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value (NaN for an error row).
    pub(crate) o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
    bodies: Vec<[f64; 7]>,
}

fn num(field: &str) -> Result<f64, String> {
    if field == "-" {
        return Ok(f64::NAN);
    }
    field
        .parse()
        .map_err(|e| format!("bad number {field:?}: {e}"))
}

impl Case {
    /// The gravitational parameters of the system, in the type.
    pub(crate) fn mu<T: Float>(&self) -> Vec<T> {
        self.bodies.iter().map(|b| T::from_f64(b[0])).collect()
    }

    fn vectors<T: Float>(&self, at: usize, short: &str) -> Vec<[T; 3]> {
        let n = self.bodies.len();
        let keep = if self.label == short {
            n.saturating_sub(1)
        } else {
            n
        };
        self.bodies
            .iter()
            .take(keep)
            .map(|b| {
                let mut v = [T::ZERO; 3];
                for (vc, bc) in v.iter_mut().zip(b.iter().skip(at)) {
                    *vc = T::from_f64(*bc);
                }
                v
            })
            .collect()
    }

    /// The positions of the system (one too few for the case `short_pos`).
    pub(crate) fn pos<T: Float>(&self) -> Vec<[T; 3]> {
        self.vectors(1, "short_pos")
    }

    /// The velocities of the system (one too few for the case `short_vel`).
    pub(crate) fn vel<T: Float>(&self) -> Vec<[T; 3]> {
        self.vectors(4, "short_vel")
    }

    /// A zero slice with one entry for each body (one too few for the cases `short_acc` and
    /// `short_out`).
    pub(crate) fn work<T: Float>(&self) -> Vec<[T; 3]> {
        let n = self.bodies.len();
        let short = self.label == "short_acc" || self.label == "short_out";
        vec![[T::ZERO; 3]; if short { n.saturating_sub(1) } else { n }]
    }

    /// The argument `i` of column `args`, in the type (NaN when missing).
    pub(crate) fn arg<T: Float>(&self, i: usize) -> T {
        T::from_f64(self.args.get(i).copied().unwrap_or(f64::NAN))
    }

    /// The arguments `i`, `i + 1`, `i + 2` as a 3-vector in the type.
    pub(crate) fn vec3<T: Float>(&self, i: usize) -> [T; 3] {
        [self.arg(i), self.arg(i + 1), self.arg(i + 2)]
    }

    /// The argument `i` as a step count (0 when missing or not a whole number in range).
    pub(crate) fn steps(&self, i: usize) -> u32 {
        let v = self.args.get(i).copied().unwrap_or(0.0);
        format!("{v}").parse().unwrap_or(0)
    }
}

/// The result vector of a state: per body `[x, y, z, vx, vy, vz]`.
pub(crate) fn flat<T: Float>(pos: &[[T; 3]], vel: &[[T; 3]]) -> Vec<T> {
    pos.iter()
        .zip(vel)
        .flat_map(|(p, v)| p.iter().chain(v.iter()).copied())
        .collect()
}

fn fixture_text(name: &str) -> Result<String, String> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// A named system of `tests/fixtures/systems.tsv`: per body `mu, x, y, z, vx, vy, vz`.
type System = (String, Vec<[f64; 7]>);

/// Reads `tests/fixtures/systems.tsv`.
fn systems() -> Result<Vec<System>, String> {
    let text = fixture_text("systems.tsv")?;
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let mut f = line.split('\t');
        let (Some(name), Some(_), Some(values)) = (f.next(), f.next(), f.next()) else {
            return Err(format!("systems.tsv: bad line {line:?}"));
        };
        let mut nums = Vec::new();
        if values != "-" {
            for v in values.split(',') {
                nums.push(num(v)?);
            }
        }
        let bodies = nums
            .chunks_exact(7)
            .map(|c| {
                let mut b = [0.0; 7];
                b.copy_from_slice(c);
                b
            })
            .collect();
        out.push((name.to_string(), bodies));
    }
    Ok(out)
}

/// One row from its fields.
fn parse_row(line: &str, systems: &[System]) -> Result<Case, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let [function, label, args, system, index, error, o, scale, k, x] = f.as_slice() else {
        return Err(format!("bad row {line:?}"));
    };
    let bodies = if *system == "-" {
        Vec::new()
    } else {
        systems
            .iter()
            .find(|(n, _)| n == system)
            .map(|(_, b)| b.clone())
            .ok_or_else(|| format!("no system {system}"))?
    };
    let mut parsed = Vec::new();
    if *args != "-" {
        for a in args.split(',') {
            parsed.push(num(a)?);
        }
    }
    Ok(Case {
        function: (*function).to_string(),
        label: (*label).to_string(),
        args: parsed,
        system: (*system).to_string(),
        index: index
            .parse()
            .map_err(|e| format!("bad index {index:?}: {e}"))?,
        error: (*error).to_string(),
        o: num(o)?,
        scale: num(scale)?,
        k: num(k)?,
        x: if *x == "-" { None } else { Some(num(x)?) },
        bodies,
    })
}

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32).
pub(crate) fn cases<T: Float>() -> Result<(String, Vec<Case>), String> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let main_text = fixture_text(name)?;
    // yoshida6 rows live in their own file (tests/fixtures/yoshida6*.tsv); append its rows.
    let yname = if T::MANTISSA_DIGITS == 53 {
        "yoshida6.tsv"
    } else {
        "yoshida6_f32.tsv"
    };
    let yoshida = fixture_text(yname)?;
    let mut text = main_text.trim_end_matches('\n').to_string();
    text.push('\n');
    text.push_str(
        &yoshida
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let systems = systems()?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = lines
        .next()
        .ok_or_else(|| format!("{name}: no column line"))?;
    if columns != "function\tcase\targs\tsystem\tindex\terror\to\tscale\tk\tx" {
        return Err(format!("{name}: columns {columns:?}"));
    }
    let mut out = Vec::new();
    for l in lines {
        let c = parse_row(l, &systems).map_err(|e| format!("{name}: {e}"))?;
        // Every accessor reads every row once: a row that the accessors cannot read fails here.
        let _ = (
            flat(&c.pos::<T>(), &c.vel::<T>()),
            c.work::<T>(),
            c.mu::<T>(),
        );
        let _ = (c.vec3::<T>(0), c.steps(0));
        out.push(c);
    }
    Ok((name.to_string(), out))
}

/// True when `got` is the error that the column `error` names.
fn error_matches(want: &str, got: &Error) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => want == "NoValue" && matches!(got, Error::NoValue { .. }),
    }
}

/// Checks one value row against the result vector of its case.
fn check_value<T: Float>(
    c: &Case,
    values: &[T],
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    let Some(y) = values.get(c.index).map(|v| v.to_f64()) else {
        failures.push(format!("{at}: no value {}", c.index));
        return;
    };
    let unit = T::EPSILON.to_f64() * c.scale;
    let bound = c.k * unit;
    let err = (y - c.o).abs();
    if unit > 0.0 {
        report.worst = report.worst.max(err / unit);
    }
    if err.is_nan() || err > bound {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {:e}, error {err:e}, bound {bound:e}",
            c.o
        ));
    }
    if let Some(x) = c.x {
        report.x_rows += 1;
        let dx = (y - x).abs();
        if dx.is_nan() || dx > bound + (x - c.o).abs() {
            failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
        }
    }
}

/// Replays every row of `function` through `f(case)`, which gives the whole result vector of
/// the case (the row checks `values[index]`). The result of a case is computed once for all
/// its rows.
///
/// - Column `error` not `-`: `f` must return that error (`NoValue`, or `InvalidInput` with the
///   name after the colon).
/// - Route O: `|y - o| <= k * eps * scale`, `eps` the `EPSILON` of `T` (a row with scale 0 must
///   give `o` exactly).
/// - Route X, where the row has an `x`: `|y - x| <= k * eps * scale + |x - o|`.
///
/// # Errors
///
/// The text `<file>: <n> failed rows:` and one line for each failed check; or a text that
/// names a fixture file that cannot be read.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Result<Report, String>
where
    T: Float,
    F: Fn(&Case) -> Result<Vec<T>, Error>,
{
    let (name, all) = cases::<T>()?;
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: Option<(String, Result<Vec<T>, Error>)> = None;
    for c in all.iter().filter(|c| c.function == function) {
        report.rows += 1;
        let at = format!(
            "{name} {function} {} system={} index={}",
            c.label, c.system, c.index
        );
        if last.as_ref().is_none_or(|(l, _)| *l != c.label) {
            last = Some((c.label.clone(), f(c)));
        }
        let Some((_, got)) = last.as_ref() else {
            continue;
        };
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        match got {
            Ok(values) => check_value(c, values, &at, &mut report, &mut failures),
            Err(e) => failures.push(format!("{at}: expected {:e}, got the error {e:?}", c.o)),
        }
    }
    if report.rows == 0 {
        return Err(format!("{name}: no rows of {function}"));
    }
    if failures.is_empty() {
        Ok(report)
    } else {
        Err(format!(
            "{name}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}
