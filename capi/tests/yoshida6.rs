//! Replays `tests/fixtures/yoshida6.tsv` (f64) and `yoshida6_f32.tsv` through the C exports
//! `rm_nbody_yoshida6` and `rm_nbody_yoshida6_f32`: value rows within `k * eps * scale` of the
//! oracle, error rows with the kind of the stated error.

use ricemath_nbody::Float;
use ricemath_nbody_capi::{rm_nbody_yoshida6, rm_nbody_yoshida6_f32};

const SYSTEMS: &str = include_str!("../../tests/fixtures/systems.tsv");
const F64: &str = include_str!("../../tests/fixtures/yoshida6.tsv");
const F32: &str = include_str!("../../tests/fixtures/yoshida6_f32.tsv");

fn cv<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

fn num(s: &str) -> Result<f64, String> {
    s.parse().map_err(|_| format!("bad number {s:?}"))
}

fn bodies(name: &str) -> Result<Vec<[f64; 7]>, String> {
    let line = SYSTEMS
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .ok_or_else(|| format!("no system {name}"))?;
    let values = line.split('\t').nth(2).ok_or("no values")?;
    if values == "-" {
        return Ok(Vec::new());
    }
    let nums = values.split(',').map(num).collect::<Result<Vec<_>, _>>()?;
    Ok(nums
        .chunks_exact(7)
        .map(|c| {
            let mut b = [0.0; 7];
            b.copy_from_slice(c);
            b
        })
        .collect())
}

macro_rules! replay {
    ($name:ident, $t:ty, $text:expr, $call:ident) => {
        mod $name {
            use super::*;

            /// Runs one labelled case through the C export: the code and the final state.
            fn case(label: &str, args: &str, system: &str) -> Result<(i32, Vec<$t>), String> {
                let a = args.split(',').map(num).collect::<Result<Vec<_>, _>>()?;
                let [soft, dt, nsteps] = a.as_slice() else {
                    return Err(format!("bad args {args:?}"));
                };
                let b = bodies(system)?;
                let n = b.len();
                let cut = |want: &str| {
                    if label == want {
                        n.saturating_sub(1)
                    } else {
                        n
                    }
                };
                let mu: Vec<$t> = b.iter().map(|x| cv::<$t>(x[0])).collect();
                let mut pos: Vec<[$t; 3]> = b
                    .iter()
                    .take(cut("short_pos"))
                    .map(|x| [cv::<$t>(x[1]), cv::<$t>(x[2]), cv::<$t>(x[3])])
                    .collect();
                let mut vel: Vec<[$t; 3]> = b
                    .iter()
                    .take(cut("short_vel"))
                    .map(|x| [cv::<$t>(x[4]), cv::<$t>(x[5]), cv::<$t>(x[6])])
                    .collect();
                let mut acc: Vec<[$t; 3]> = vec![[0.0; 3]; cut("short_acc")];
                let steps = format!("{nsteps}")
                    .parse::<u32>()
                    .map_err(|e| e.to_string())?;
                // SAFETY: each pointer is valid for the length given with it.
                let code = unsafe {
                    $call(
                        mu.as_ptr(),
                        mu.len(),
                        pos.as_mut_ptr(),
                        pos.len(),
                        vel.as_mut_ptr(),
                        vel.len(),
                        acc.as_mut_ptr(),
                        acc.len(),
                        cv::<$t>(*soft),
                        cv::<$t>(*dt),
                        steps,
                        core::ptr::null_mut(),
                    )
                };
                let at = |v: &Vec<[$t; 3]>, i: usize, j: usize| {
                    v.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0)
                };
                let state: Vec<$t> = (0..b.len())
                    .flat_map(|i| {
                        [
                            at(&pos, i, 0),
                            at(&pos, i, 1),
                            at(&pos, i, 2),
                            at(&vel, i, 0),
                            at(&vel, i, 1),
                            at(&vel, i, 2),
                        ]
                    })
                    .collect();
                Ok((code, state))
            }

            pub(super) fn run() -> Result<usize, String> {
                let mut failures = Vec::new();
                let mut cache: Option<(String, i32, Vec<$t>)> = None;
                let mut checked = 0;
                for line in $text.lines().filter(|l| !l.starts_with('#')).skip(1) {
                    let f: Vec<&str> = line.split('\t').collect();
                    let [_, label, args, system, index, error, o, scale, k, _] = f.as_slice()
                    else {
                        return Err(format!("bad row {line:?}"));
                    };
                    if cache.as_ref().is_none_or(|c| c.0 != *label) {
                        let (code, state) = case(label, args, system)?;
                        cache = Some(((*label).to_string(), code, state));
                    }
                    let Some((_, code, state)) = cache.as_ref() else {
                        continue;
                    };
                    checked += 1;
                    if *error != "-" {
                        let kind = if error.starts_with("InvalidInput") {
                            1
                        } else {
                            2
                        };
                        if code & 0xFF != kind {
                            failures.push(format!("{label}: want kind {kind}, got code {code}"));
                        }
                        continue;
                    }
                    let i: usize = index.parse().map_err(|_| "bad index".to_string())?;
                    let y = state.get(i).copied().unwrap_or(<$t>::NAN).to_f64();
                    let bound = num(k)? * <$t>::EPSILON.to_f64() * num(scale)?;
                    if *code != 0 || (y - num(o)?).abs().is_nan() || (y - num(o)?).abs() > bound {
                        failures.push(format!(
                            "{label} {index}: code {code}, got {y:e}, oracle {o}, bound {bound:e}"
                        ));
                    }
                }
                if failures.is_empty() {
                    Ok(checked)
                } else {
                    Err(failures.join("\n"))
                }
            }
        }
    };
}

replay!(run64, f64, F64, rm_nbody_yoshida6);
replay!(run32, f32, F32, rm_nbody_yoshida6_f32);

/// Given the f64 fixture, when the C export runs each case, then values and error kinds match.
#[test]
fn yoshida6_f64_replays_through_c() {
    assert_eq!(run64::run(), Ok(186));
}

/// Given the f32 fixture, when the C export runs each case, then values and error kinds match.
#[test]
fn yoshida6_f32_replays_through_c() {
    assert_eq!(run32::run(), Ok(186));
}
