//! Entry points of the hybrid integrators. They are separate from the numbered calls.
//!
//! The host writes the argument list with `rm_nbody_wasm_args`, as for a numbered call.
//! `rm_nbody_wasm_hybrid_c99` reads `n dt steps substeps mu pos vel r_crit`;
//! `rm_nbody_wasm_hybrid_dll98` reads `n dt steps levels substeps ratio mu pos vel r_crit`.
//! The result list is `pos` then `vel`.

use super::{Cur, Fault, MAX_VALUES, bad, core_fault, put3, run};
use ricemath_nbody::Float;
use ricemath_nbody::hybrid::{HybridWork, Shells, hybrid_c99, hybrid_dll98};

const NAMES: [&str; 11] = [
    "mu", "pos", "vel", "r_crit", "q", "v", "close", "dt", "substeps", "levels", "ratio",
];

fn small(c: &mut Cur<'_>) -> Result<u8, Fault> {
    u8::try_from(c.steps()?).or(bad("levels or substeps above 255"))
}

/// Runs one hybrid integrator on the argument list `args`; the result goes to `out`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong list; [`Fault::Core`] for a core error.
pub fn call_hybrid<T: Float>(nested: bool, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("argument list too long");
    }
    let mut c = Cur { rest: args };
    let n = c.count()?;
    let (dt, steps) = (c.s::<T>()?, c.steps()?);
    let (shells, substeps) = if nested {
        let shells = Shells {
            levels: small(&mut c)?,
            substeps: small(&mut c)?,
            ratio: c.s::<T>()?,
        };
        (Some(shells), 0)
    } else {
        (None, c.steps()?)
    };
    let (mu, mut pos, mut vel) = (c.ss::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?);
    let r_crit = c.ss::<T>(n)?;
    c.done()?;
    let (mut q, mut v, mut close) = (pos.clone(), vel.clone(), vec![false; n]);
    let work = HybridWork {
        q: &mut q,
        v: &mut v,
        close: &mut close,
    };
    let (p, u) = (&mut pos, &mut vel);
    match shells {
        Some(shells) => hybrid_dll98(&mu, p, u, &r_crit, work, dt, steps, shells),
        None => hybrid_c99(&mu, p, u, &r_crit, work, dt, steps, substeps),
    }
    .map_err(|e| core_fault(e, &NAMES))?;
    put3(out, &pos);
    put3(out, &vel);
    Ok(())
}

fn status(nested: bool, single: u32) -> i32 {
    if single == 0 {
        run(|args, out| call_hybrid::<f64>(nested, args, out))
    } else {
        run(|args, out| call_hybrid::<f32>(nested, args, out))
    }
}

/// The changeover method; `single` not 0 rounds each float argument to f32. Gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_hybrid_c99(single: u32) -> i32 {
    status(false, single)
}

/// The nested time-step method; arguments and status as for [`rm_nbody_wasm_hybrid_c99`].
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_hybrid_dll98(single: u32) -> i32 {
    status(true, single)
}
