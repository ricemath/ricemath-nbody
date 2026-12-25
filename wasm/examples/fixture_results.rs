//! Calls the native build of the module on every fixture row and prints the results as text.
//!
//! The Node replay (`wasm/tests/replay.mjs`) calls the same rows through the WebAssembly module
//! and compares the bits. Stdout: one `R` line per row, tab separated: `R`, type (`f64` or `f32`),
//! function, case, arguments (16 hex digits of `to_bits` each, `-` for none), results (the same),
//! status, detail field (or `-`); the last line is `END <count>`.
//!
//! A row without an error must give `Ok`; a row with an error must give the error of its column.
//! A `BadCall` is a failure (stderr, exit 1). A row whose lists have a length that the single body
//! count of the argument list cannot express (a case `short_*`), or that holds no inputs (the test
//! code builds it), is not called; stderr names the count.
use core::fmt::Write as _;
use std::collections::HashMap;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_nbody_wasm::{FUNCTION_NAMES, Fault, call};

macro_rules! file {
    ($path:literal, $f32:literal) => {
        ($path, $f32, include_str!(concat!("../../", $path)))
    };
}

const FILES: [(&str, bool, &str); 20] = [
    file!("tests/fixtures/yoshida6.tsv", false),
    file!("tests/fixtures/yoshida6_f32.tsv", true),
    file!("tests/fixtures/cases.tsv", false),
    file!("tests/fixtures/cases_f32.tsv", true),
    file!("tests/data/changeover.tsv", false),
    file!("tests/data/changeover_f32.tsv", true),
    file!("tests/data/collision.tsv", false),
    file!("tests/data/collision_f32.tsv", true),
    file!("tests/data/inertia.tsv", false),
    file!("tests/data/inertia_f32.tsv", true),
    file!("tests/data/kepler_drift.tsv", false),
    file!("tests/data/kepler_drift_f32.tsv", true),
    file!("tests/data/leapfrog_compensated.tsv", false),
    file!("tests/data/leapfrog_compensated_f32.tsv", true),
    file!("tests/data/pair_elements.tsv", false),
    file!("tests/data/pair_elements_f32.tsv", true),
    file!("tests/data/suzuki.tsv", false),
    file!("tests/data/suzuki_f32.tsv", true),
    file!("tests/data/wisdom_holman.tsv", false),
    file!("tests/data/wisdom_holman_f32.tsv", true),
];
const SYSTEMS: &str = include_str!("../../tests/fixtures/systems.tsv");

/// Gravitational parameters, positions and velocities of a system, flat.
type Lists = (Vec<f64>, Vec<f64>, Vec<f64>);

fn nums(s: &str) -> Result<Vec<f64>, String> {
    if s == "-" {
        return Ok(Vec::new());
    }
    s.split([',', ';'])
        .map(|x| {
            x.parse::<f64>()
                .map_err(|e| format!("bad number {x:?}: {e}"))
        })
        .collect()
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn systems() -> Result<HashMap<String, Lists>, String> {
    let mut map = HashMap::new();
    for line in SYSTEMS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (Some(name), Some(values)) = (f.first(), f.get(2)) else {
            return Err(format!("systems.tsv: bad line {line:?}"));
        };
        let mut lists: Lists = (Vec::new(), Vec::new(), Vec::new());
        for body in nums(values)?.chunks_exact(7) {
            let (Some(m), Some(p), Some(v)) = (body.first(), body.get(1..4), body.get(4..7)) else {
                continue;
            };
            lists.0.push(*m);
            lists.1.extend_from_slice(p);
            lists.2.extend_from_slice(v);
        }
        map.insert((*name).to_string(), lists);
    }
    Ok(map)
}

/// The argument list of the module for a function, or `None` when the row cannot be expressed.
fn layout(f: &str, case: &str, a: &[f64], lists: &Lists) -> Result<Option<Vec<f64>>, String> {
    let (mu, pos, vel) = lists;
    let arg = |i: usize| a.get(i).copied().unwrap_or(f64::NAN);
    match f {
        "hill_radius"
        | "linear_closest_approach"
        | "linear_collision_time"
        | "changeover_weight"
        | "changeover_weight_derivative"
        | "mutual_hill_radius" => return Ok(Some(a.to_vec())),
        "merge_pair" => return Ok(Some(a.iter().take(14).copied().collect())),
        "kepler_drift" => {
            let mut v = vec![arg(0), arg(7)];
            v.extend((1..7).map(arg));
            return Ok(Some(v));
        }
        "pair_semi_major_axis" | "pair_eccentricity" => {
            if mu.len() != 1 || pos.len() != 3 || vel.len() != 3 {
                return Ok(None);
            }
            return Ok(Some([mu.as_slice(), pos, vel].concat()));
        }
        _ => {}
    }
    let (use_mu, use_pos, use_vel) = match f {
        "accelerations" | "min_free_fall_time" | "moment_of_inertia" | "inertia_tensor" => {
            (true, true, false)
        }
        "momentum" => (true, false, true),
        "min_crossing_time" => (false, true, true),
        "closest_pair" => (false, true, false),
        _ => (true, true, true),
    };
    let n = if use_mu { mu.len() } else { pos.len() / 3 };
    if (use_mu && mu.len() != n)
        || (use_pos && pos.len() != 3 * n)
        || (use_vel && vel.len() != 3 * n)
    {
        return Ok(None);
    }
    let mut v = vec![count(n)];
    let mut zero_lists = 0;
    match f {
        "accelerations" | "energy" | "virial_ratio" => v.push(arg(0)),
        "leapfrog_kdk" | "leapfrog_dkd" | "yoshida4" | "yoshida6" | "triple_jump6"
        | "triple_jump8" | "suzuki4" | "suzuki6" => {
            v.extend([arg(0), arg(1), arg(2)]);
            zero_lists = 1;
        }
        "leapfrog_kdk_compensated" => {
            v.extend([arg(0), arg(1), arg(2)]);
            zero_lists = 3;
        }
        "wisdom_holman" => {
            v.extend([arg(0), arg(1)]);
            zero_lists = 3;
        }
        "angular_momentum"
        | "center_of_mass"
        | "to_center_of_mass_frame"
        | "to_jacobi"
        | "from_jacobi"
        | "moment_of_inertia_rate"
        | "min_pair_period"
        | "momentum"
        | "min_free_fall_time"
        | "moment_of_inertia"
        | "inertia_tensor"
        | "min_crossing_time"
        | "closest_pair" => {}
        _ => return Err(format!("no argument layout for function {f}")),
    }
    for (used, list) in [(use_mu, mu), (use_pos, pos), (use_vel, vel)] {
        if used {
            v.extend_from_slice(list);
        }
    }
    let base = v.len();
    v.resize(base + zero_lists * 3 * n, 0.0);
    work_values(case, &mut v, base, n, zero_lists);
    Ok(Some(v))
}

fn work_values(case: &str, v: &mut [f64], base: usize, n: usize, zero_lists: usize) {
    // The fixtures `nan_<list>` and `inf_<list>` put NaN or infinity in a work list.
    for (k, name) in ["acc", "pos_c", "vel_c"].iter().enumerate() {
        for (prefix, offset, value) in [("nan_", 1, f64::NAN), ("inf_", 2, f64::INFINITY)] {
            if case == format!("{prefix}{name}") && k < zero_lists {
                if let Some(slot) = v.get_mut(base + k * 3 * n + offset) {
                    *slot = value;
                }
            }
        }
    }
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    parts.join(",")
}

fn text(field: &[core::ffi::c_char]) -> String {
    field
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(u8::from_ne_bytes(c.to_ne_bytes())))
        .collect()
}

/// Runs one row; the result line, or the failure text. `None` when the row is not called.
fn row(
    line: &str,
    header: &[&str],
    f32_form: bool,
    sys: &HashMap<String, Lists>,
) -> Result<Option<String>, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let field = |name: &str| {
        header
            .iter()
            .position(|h| *h == name)
            .and_then(|i| f.get(i))
            .copied()
    };
    let (Some(function), Some(case), Some(error)) =
        (field("function"), field("case"), field("error"))
    else {
        return Err(format!("bad row {line:?}"));
    };
    let list = |name: &str| field(name).map_or(Ok(Vec::new()), nums);
    let mut args = list("args")?;
    if field("dt").is_some() {
        args = [list("dt")?, list("steps")?].concat();
    }
    let mut lists: Lists = (list("mu")?, list("pos")?, list("vel")?);
    if let Some(name) = field("system").filter(|s| *s != "-") {
        let base = if name == "circular" { "kepler" } else { name };
        lists = sys
            .get(base)
            .cloned()
            .ok_or_else(|| format!("no system {name}"))?;
        if name == "circular" {
            if let Some(m) = lists.0.get_mut(1) {
                *m = 0.0;
            }
            if let Some(v) = lists.2.get_mut(3..6) {
                v.copy_from_slice(&[0.0, 1.0, 0.0]);
            }
        }
    }
    // A row with no `dt` is built by the test code from a baseline; the file holds no inputs for it.
    if case.starts_with("short_") || field("dt") == Some("-") {
        return Ok(None);
    }
    let Some(args) = layout(function, case, &args, &lists)? else {
        return Ok(None);
    };
    let number = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(function))
        .and_then(|i| u32::try_from(i).ok())
        .ok_or_else(|| format!("no function {function}"))?;
    result_line(function, case, error, f32_form, &args, number).map(Some)
}

fn result_line(
    function: &str,
    case: &str,
    error: &str,
    f32_form: bool,
    args: &[f64],
    number: u32,
) -> Result<String, String> {
    let mut out = Vec::new();
    let got = if f32_form {
        call::<f32>(number, args, &mut out)
    } else {
        call::<f64>(number, args, &mut out)
    };
    let at = format!(
        "{function} {case} ({})",
        if f32_form { "f32" } else { "f64" }
    );
    let (status, detail) = match got {
        Ok(()) if error == "-" => (0, "-".to_string()),
        Ok(()) => return Err(format!("{at}: expected {error}, got Ok")),
        Err(Fault::BadCall(why)) => return Err(format!("{at}: BadCall: {why}")),
        Err(Fault::Named {
            code,
            field,
            reason,
        }) => return Err(format!("{at}: Named {code} {field}: {reason}")),
        Err(Fault::Core(c)) => {
            let d = c.detail();
            let field = text(&d.field);
            let matches = match error.strip_prefix("InvalidInput:") {
                Some(name) => d.code & 0xff == 1 && field == name,
                None => error == "NoValue" && d.code & 0xff == 2,
            };
            if !matches {
                return Err(format!(
                    "{at}: expected {error}, got code {} field {field}",
                    d.code
                ));
            }
            (
                d.code,
                if field.is_empty() {
                    "-".to_string()
                } else {
                    field
                },
            )
        }
    };
    let ty = if f32_form { "f32" } else { "f64" };
    Ok(format!(
        "R\t{ty}\t{function}\t{case}\t{}\t{}\t{status}\t{detail}",
        hex(args),
        hex(&out)
    ))
}

fn run() -> Result<(String, usize, usize), Vec<String>> {
    let sys = systems().map_err(|e| vec![e])?;
    let (mut text, mut rows, mut skipped, mut failures) = (String::new(), 0, 0, Vec::new());
    for (path, f32_form, data) in FILES {
        let mut lines = data.lines().filter(|l| !l.starts_with('#'));
        let header: Vec<&str> = lines
            .next()
            .map(|h| h.split('\t').collect())
            .unwrap_or_default();
        for line in lines {
            match row(line, &header, f32_form, &sys) {
                Ok(Some(r)) => {
                    text.push_str(&r);
                    text.push('\n');
                    rows += 1;
                }
                Ok(None) => skipped += 1,
                Err(e) => failures.push(format!("{path}: {e}")),
            }
        }
    }
    // Stages and vectors have no fixture table; derive their inputs from a generated system.
    if let Some((mu, pos, vel)) = sys.get("single") {
        for number in 19..=26 {
            let args = match number {
                19 | 20 => [
                    vec![count(mu.len()), mu.first().copied().unwrap_or_default()],
                    pos.clone(),
                    vel.clone(),
                ]
                .concat(),
                23 => [mu.clone(), pos.clone()].concat(),
                26 => pos.clone(),
                _ => [pos.clone(), vel.clone()].concat(),
            };
            let function = FUNCTION_NAMES
                .get(usize::try_from(number).unwrap_or_default())
                .and_then(|name| name.to_str().ok())
                .unwrap_or_default();
            for f32_form in [false, true] {
                match result_line(function, "generated_system", "-", f32_form, &args, number) {
                    Ok(r) => {
                        let _ = writeln!(text, "{r}");
                        rows += 1;
                    }
                    Err(e) => failures.push(e),
                }
            }
        }
    } else {
        failures.push("no single system for stages and vectors".to_string());
    }
    if failures.is_empty() {
        Ok((text, rows, skipped))
    } else {
        Err(failures)
    }
}

fn main() -> ExitCode {
    match run() {
        Ok((mut text, rows, skipped)) => {
            let _ = writeln!(text, "END {rows}");
            let mut err = std::io::stderr();
            let _ = writeln!(
                err,
                "fixture_results: {rows} rows, {skipped} not called (lists the argument list cannot express)"
            );
            if std::io::stdout().write_all(text.as_bytes()).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(failures) => {
            let mut err = std::io::stderr();
            for f in failures.iter().take(20) {
                let _ = writeln!(err, "{f}");
            }
            let _ = writeln!(err, "fixture_results: {} failures", failures.len());
            ExitCode::FAILURE
        }
    }
}
