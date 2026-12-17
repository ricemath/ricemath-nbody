//! `rm_nbody_wasm_x13` reads the list of `rm_nbody_wasm_args`. The kind selects the function:
//! 0 tiled force `n softening tile mu pos`, result `acc`;
//! 1 tree force `n softening theta mu pos`, result `acc`;
//! 2 Henon units `total_mass virial_radius g`, result `length mass time`;
//! 3 to Henon units `n mu pos vel`, result `length mass time mu pos vel`;
//! 4 to physical and 5 from physical `n length mass time pos vel`, result `pos vel`.

use super::{Cur, Fault, MAX_VALUES, bad, core_fault, put, put3, run};
use ricemath_nbody::Float;
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
use ricemath_nbody::units::{UnitSystem, henon_units_hm86, to_henon_hm86};

const NAMES: [&str; 12] = [
    "mu",
    "pos",
    "softening",
    "tile",
    "acc",
    "theta",
    "nodes",
    "total_mass",
    "virial_radius",
    "g",
    "vel",
    "length",
];

fn put_unit<T: Float>(out: &mut Vec<f64>, u: &UnitSystem<T>) {
    put(out, &[u.length, u.mass, u.time]);
}

/// Runs one function of this part on the argument list `args`; the result goes to `out`.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong list or kind; [`Fault::Core`] for a core error.
pub fn call_x13<T: Float>(kind: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("argument list too long");
    }
    let mut c = Cur { rest: args };
    let fail = |e| core_fault(e, &NAMES);
    match kind {
        0 | 1 => {
            let n = c.count()?;
            let softening = c.s::<T>()?;
            let (tile, theta) = if kind == 0 {
                (c.steps()?, T::ZERO)
            } else {
                (0, c.s::<T>()?)
            };
            let (mu, pos) = (c.ss::<T>(n)?, c.vs::<T>(n)?);
            c.done()?;
            let mut acc = vec![[T::ZERO; 3]; n];
            if kind == 0 {
                let tile = usize::try_from(tile).or(bad("tile too large"))?;
                accelerations_tiled_nhp07(&mu, &pos, softening, tile, &mut acc).map_err(fail)?;
            } else {
                let cells = n
                    .checked_mul(16)
                    .and_then(|k| k.checked_add(128))
                    .ok_or(Fault::BadCall("count too large"))?;
                let mut nodes = vec![TreeNode::<T>::EMPTY; cells];
                let mut order = vec![0_usize; n];
                let work = TreeWork {
                    nodes: &mut nodes,
                    order: &mut order,
                };
                accelerations_tree_bh86(&mu, &pos, softening, theta, work, &mut acc)
                    .map_err(fail)?;
            }
            put3(out, &acc);
        }
        2 => {
            let (m, r, g) = (c.s::<T>()?, c.s::<T>()?, c.s::<T>()?);
            c.done()?;
            put_unit(out, &henon_units_hm86(m, r, g).map_err(fail)?);
        }
        3 => {
            let n = c.count()?;
            let (mut mu, mut pos, mut vel) = (c.ss::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?);
            c.done()?;
            let u = to_henon_hm86(&mut mu, &mut pos, &mut vel).map_err(fail)?;
            put_unit(out, &u);
            put(out, &mu);
            put3(out, &pos);
            put3(out, &vel);
        }
        4 | 5 => {
            let n = c.count()?;
            let u = UnitSystem {
                length: c.s::<T>()?,
                mass: c.s::<T>()?,
                time: c.s::<T>()?,
            };
            let (mut pos, mut vel) = (c.vs::<T>(n)?, c.vs::<T>(n)?);
            c.done()?;
            if kind == 4 {
                u.to_physical(&mut pos, &mut vel).map_err(fail)?;
            } else {
                u.from_physical(&mut pos, &mut vel).map_err(fail)?;
            }
            put3(out, &pos);
            put3(out, &vel);
        }
        _ => return bad("unknown x13 kind"),
    }
    Ok(())
}

/// `kind` selects the function (see the module doc); `single` not 0 rounds each float argument
/// to f32. Gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_x13(kind: u32, single: u32) -> i32 {
    if single == 0 {
        run(|args, out| call_x13::<f64>(kind, args, out))
    } else {
        run(|args, out| call_x13::<f32>(kind, args, out))
    }
}
