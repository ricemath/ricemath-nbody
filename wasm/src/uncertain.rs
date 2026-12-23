//! `rm_nbody_wasm_uncertain`: the uncertain forms of the five scalar functions.
//!
//! The module has no formula of its own: it calls the `_propagate` form of the core with no
//! correlation (independent inputs). The argument list has `value, std_dev` for each input, in the
//! order of the plain function. Kinds: 0 `hill_radius`, 1 `changeover_weight`,
//! 2 `changeover_weight_derivative`, 3 `mutual_hill_radius`, 4 `henon_units_hm86`.
//! Result: for each output `value std_dev warning unavailable gradient...` where `warning` is 0 or
//! the position (from 1) of the input named by a `near_limit` warning, and `unavailable` is 0 or 1.
//! The reason of an unavailable output is the text of `rm_nbody_wasm_unavailable_reason`.
use super::{Cur, Fault, MAX_VALUES, Res, bad, core_fault, run};
use ricemath_nbody::uncertain::{Field, Propagated, Uncertain, UncertainError};
use ricemath_nbody::{Float, encounter, timescales, units};
use ricemath_nbody_capi::{RM_NBODY_BAD_STD_DEV, RM_NBODY_UNAVAILABLE};

const HILL: [&str; 4] = ["a", "e", "mu_body", "mu_central"];
const WEIGHT: [&str; 2] = ["r", "r_crit"];
const MUTUAL: [&str; 5] = ["a1", "a2", "mu1", "mu2", "mu_central"];
const HENON: [&str; 3] = ["total_mass", "virial_radius", "g"];

fn named(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault::Named {
        code,
        field,
        reason,
    }
}

fn ufault(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::Plain(p) => core_fault(*p, names),
        UncertainError::BadStdDev { input } => {
            let k = names.iter().position(|n| n == input).unwrap_or(0);
            let code = RM_NBODY_BAD_STD_DEV + 256 * i32::try_from(k + 1).unwrap_or(0);
            named(code, "std_dev", "std_dev is negative, infinite or NaN")
        }
        UncertainError::Unavailable(u) => named(RM_NBODY_UNAVAILABLE, "", u.reason),
        _ => named(5, "", "unknown error"),
    }
}

/// Reads `N` inputs (`value`, `std_dev`) in order.
fn read<T: Float, const N: usize>(c: &mut Cur<'_>) -> Res<([T; N], [T; N])> {
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    for (a, b) in v.iter_mut().zip(s.iter_mut()) {
        *a = c.s::<T>()?;
        *b = c.s::<T>()?;
    }
    c.done()?;
    Ok((v, s))
}

fn position<T: Float>(u: &Uncertain<T>, names: &[&str]) -> f64 {
    u.warning.map_or(0.0, |w| {
        let k = names.iter().position(|n| *n == w.input).unwrap_or(0) + 1;
        f64::from(u32::try_from(k).unwrap_or(0))
    })
}

fn put_row<T: Float>(out: &mut Vec<f64>, u: &Uncertain<T>, grad: &[f64], names: &[&str]) {
    out.extend([
        u.value.to_f64(),
        u.std_dev.to_f64(),
        position(u, names),
        0.0,
    ]);
    out.extend_from_slice(grad);
}

fn put_one<T: Float, const N: usize>(out: &mut Vec<f64>, r: &Propagated<T, N>, names: &[&str]) {
    let g = r.gradient.map(Float::to_f64);
    put_row(out, &r.output, &g, names);
}

fn put_field<T: Float>(out: &mut Vec<f64>, f: &Field<T>, grad: [f64; 3], names: &[&str]) {
    match f {
        Ok(u) => put_row(out, u, &grad, names),
        Err(_) => {
            out.extend([f64::NAN, f64::NAN, 0.0, 1.0]);
            out.extend([f64::NAN; 3]);
        }
    }
}

/// Runs the uncertain form `kind` on the argument list `args`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong list or kind; [`Fault::Core`] or [`Fault::Named`] for an error.
pub fn call_uncertain<T: Float>(kind: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("argument list too long");
    }
    let mut c = Cur { rest: args };
    match kind {
        0 => {
            let (v, s) = read::<T, 4>(&mut c)?;
            let r = timescales::hill_radius_propagate(v, s, None).map_err(|e| ufault(&e, &HILL))?;
            put_one(out, &r, &HILL);
        }
        1 | 2 => {
            let (v, s) = read::<T, 2>(&mut c)?;
            let r = if kind == 1 {
                encounter::changeover_weight_propagate(v, s, None)
            } else {
                encounter::changeover_weight_derivative_propagate(v, s, None)
            }
            .map_err(|e| ufault(&e, &WEIGHT))?;
            put_one(out, &r, &WEIGHT);
        }
        3 => {
            let (v, s) = read::<T, 5>(&mut c)?;
            let r = encounter::mutual_hill_radius_propagate(v, s, None)
                .map_err(|e| ufault(&e, &MUTUAL))?;
            put_one(out, &r, &MUTUAL);
        }
        4 => {
            let (v, s) = read::<T, 3>(&mut c)?;
            let r =
                units::henon_units_hm86_propagate(v, s, None).map_err(|e| ufault(&e, &HENON))?;
            if let (Err(_), Err(_), Err(e)) = (&r.length, &r.mass, &r.time) {
                return Err(ufault(&UncertainError::Unavailable(*e), &HENON));
            }
            let [m, rr, g] = v.map(Float::to_f64);
            let t = r.time.as_ref().map_or(0.0, |u| u.value.to_f64());
            put_field(out, &r.length, [0.0, 1.0, 0.0], &HENON);
            put_field(out, &r.mass, [1.0, 0.0, 0.0], &HENON);
            put_field(
                out,
                &r.time,
                [-t / (2.0 * m), 1.5 * t / rr, -t / (2.0 * g)],
                &HENON,
            );
        }
        _ => return bad("unknown uncertain kind"),
    }
    Ok(())
}

/// Calls the uncertain function `kind`; `single` not 0 rounds each float argument to f32.
/// Gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_uncertain(kind: u32, single: u32) -> i32 {
    if single == 0 {
        run(|args, out| call_uncertain::<f64>(kind, args, out))
    } else {
        run(|args, out| call_uncertain::<f32>(kind, args, out))
    }
}

/// The address of the zero-terminated reason of an unavailable output.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_unavailable_reason() -> u32 {
    let text: &'static [u8] = b"the std_dev is not finite\0";
    u32::try_from(text.as_ptr().addr()).unwrap_or(0)
}
