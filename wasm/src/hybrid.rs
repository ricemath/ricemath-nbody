//! `rm_nbody_wasm_hybrid` reads the list of `rm_nbody_wasm_args`: `n dt steps`, then `substeps`
//! (c99) or `levels substeps ratio` (dll98), then `mu pos vel r_crit`. Result: `pos vel`.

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

/// `nested` 0 is the changeover method, else the nested time-step method; `single` not 0
/// rounds each float argument to f32. Gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_hybrid(nested: u32, single: u32) -> i32 {
    if single == 0 {
        run(|args, out| call_hybrid::<f64>(nested != 0, args, out))
    } else {
        run(|args, out| call_hybrid::<f32>(nested != 0, args, out))
    }
}
