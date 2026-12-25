//! WebAssembly module of `ricemath-nbody`: a plain C ABI with numbered calls (see `docs/wasm.md`).
//!
//! The module has no formula of its own: [`call`] reads the argument list, calls the core function
//! and writes the result list. The host writes the arguments in linear memory, calls
//! `rm_nbody_wasm_call` (f64) or `rm_nbody_wasm_call_f32` (each float argument rounded to f32) and
//! reads the results. Argument list: the body count `n` first (only for slice functions), then the
//! scalars and vectors in the order of the Rust parameters, then the slices (3 values per body, except
//! `mu`). Results are in field order, f64 each.
pub mod hybrid;
pub mod uncertain;
pub mod x13;

use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_nbody as nb;
use ricemath_nbody::{Error, Float};
use ricemath_nbody_capi::{RmNbodyErrorDetail, fault_of};

/// Status of a call with a wrong argument count, an unknown function number or a list that is too long.
pub const RM_NBODY_WASM_BAD_CALL: i32 = 100;
/// The largest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;
/// The number of C exports (f64 form) of the C library; they are the numbers `0..C_EXPORT_COUNT`.
pub const C_EXPORT_COUNT: usize = 19;

/// The function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 43] = [
    c"accelerations",
    c"energy",
    c"momentum",
    c"angular_momentum",
    c"center_of_mass",
    c"to_center_of_mass_frame",
    c"min_free_fall_time",
    c"min_crossing_time",
    c"hill_radius",
    c"virial_ratio",
    c"leapfrog_kdk",
    c"leapfrog_dkd",
    c"yoshida4",
    c"triple_jump6",
    c"triple_jump8",
    c"to_jacobi",
    c"from_jacobi",
    c"closest_pair",
    c"linear_closest_approach",
    c"kick",
    c"drift",
    c"add",
    c"sub",
    c"scale",
    c"dot",
    c"cross",
    c"norm",
    c"linear_collision_time",
    c"merge_pair",
    c"changeover_weight",
    c"changeover_weight_derivative",
    c"mutual_hill_radius",
    c"suzuki4",
    c"suzuki6",
    c"moment_of_inertia",
    c"moment_of_inertia_rate",
    c"inertia_tensor",
    c"kepler_drift",
    c"wisdom_holman",
    c"leapfrog_kdk_compensated",
    c"pair_semi_major_axis",
    c"pair_eccentricity",
    c"min_pair_period",
];

/// Why a call gave no result.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// A wrong argument count, an unknown function, or a list that is too long.
    BadCall(&'static str),
    /// A core error, with the C code and detail of the C library.
    Core(ricemath_nbody_capi::Fault),
    /// An error of an uncertain call: the C code, the input field and the reason.
    Named {
        /// The C code.
        code: i32,
        /// The input field.
        field: &'static str,
        /// The reason.
        reason: &'static str,
    },
}

type Res<X> = Result<X, Fault>;

fn bad<X>(why: &'static str) -> Res<X> {
    Err(Fault::BadCall(why))
}

fn core_fault(e: Error, names: &[&str]) -> Fault {
    Fault::Core(fault_of(&e, names))
}

/// The value of `x` when it is a whole number from 0 to `u32::MAX`, from its bits.
fn exact_u32(x: f64) -> Option<u32> {
    let bits = x.to_bits();
    if bits == 0 {
        return Some(0);
    }
    let shift = 1075_u64.checked_sub(bits >> 52)?;
    if shift > 52 {
        return None;
    }
    let m = (bits & ((1 << 52) - 1)) | (1 << 52);
    if m & ((1_u64 << shift) - 1) != 0 {
        return None;
    }
    u32::try_from(m >> shift).ok()
}

/// A reader of the argument list.
struct Cur<'a> {
    rest: &'a [f64],
}

impl Cur<'_> {
    fn num(&mut self) -> Res<f64> {
        let (&x, rest) = self
            .rest
            .split_first()
            .ok_or(Fault::BadCall("too few values"))?;
        self.rest = rest;
        Ok(x)
    }
    fn s<T: Float>(&mut self) -> Res<T> {
        self.num().map(T::from_f64)
    }
    fn v<T: Float>(&mut self) -> Res<[T; 3]> {
        Ok([self.s()?, self.s()?, self.s()?])
    }
    fn count(&mut self) -> Res<usize> {
        let n = exact_u32(self.num()?).ok_or(Fault::BadCall("count is not a whole number"))?;
        usize::try_from(n)
            .ok()
            .filter(|&n| n <= MAX_VALUES)
            .ok_or(Fault::BadCall("count too large"))
    }
    fn steps(&mut self) -> Res<u32> {
        exact_u32(self.num()?).ok_or(Fault::BadCall("steps is not a whole number"))
    }
    fn take(&mut self, k: usize) -> Res<&[f64]> {
        let (head, rest) = self
            .rest
            .split_at_checked(k)
            .ok_or(Fault::BadCall("too few values"))?;
        self.rest = rest;
        Ok(head)
    }
    fn ss<T: Float>(&mut self, n: usize) -> Res<Vec<T>> {
        Ok(self.take(n)?.iter().map(|&x| T::from_f64(x)).collect())
    }
    fn vs<T: Float>(&mut self, n: usize) -> Res<Vec<[T; 3]>> {
        let k = n.checked_mul(3).ok_or(Fault::BadCall("count too large"))?;
        Ok(self
            .take(k)?
            .chunks_exact(3)
            .filter_map(|c| match c {
                [a, b, c] => Some([T::from_f64(*a), T::from_f64(*b), T::from_f64(*c)]),
                _ => None,
            })
            .collect())
    }
    fn done(&self) -> Res<()> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            bad("too many values")
        }
    }
}

fn put<T: Float>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|&x| x.to_f64()));
}

fn put3<T: Float>(out: &mut Vec<f64>, v: &[[T; 3]]) {
    out.extend(v.iter().flatten().map(|&x| x.to_f64()));
}

type Integrator<T> =
    fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

const INTEGRATOR_NAMES: [&str; 11] = [
    "mu",
    "mu_len",
    "pos",
    "pos_len",
    "vel",
    "vel_len",
    "acc",
    "acc_len",
    "softening",
    "dt",
    "steps",
];

fn composition<T: Float>(f: Integrator<T>, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    let n = c.count()?;
    let (softening, dt, steps) = (c.s::<T>()?, c.s::<T>()?, c.steps()?);
    let (mu, mut pos, mut vel, mut acc) =
        (c.ss::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?);
    c.done()?;
    f(&mu, &mut pos, &mut vel, &mut acc, softening, dt, steps)
        .map_err(|e| core_fault(e, &INTEGRATOR_NAMES))?;
    put3(out, &pos);
    put3(out, &vel);
    put3(out, &acc);
    Ok(())
}

fn gravity<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    let n = c.count()?;
    let softening = c.s::<T>()?;
    let (mu, pos) = (c.ss::<T>(n)?, c.vs::<T>(n)?);
    if function == 0 {
        c.done()?;
        let mut acc = vec![[T::ZERO; 3]; n];
        let names = [
            "mu",
            "mu_len",
            "pos",
            "pos_len",
            "softening",
            "acc",
            "acc_len",
        ];
        nb::accelerations(&mu, &pos, softening, &mut acc).map_err(|e| core_fault(e, &names))?;
        put3(out, &acc);
    } else {
        let vel = c.vs::<T>(n)?;
        c.done()?;
        let names = [
            "mu",
            "mu_len",
            "pos",
            "pos_len",
            "vel",
            "vel_len",
            "softening",
            "out",
        ];
        let e = nb::energy(&mu, &pos, &vel, softening).map_err(|e| core_fault(e, &names))?;
        put(out, &[e]);
    }
    Ok(())
}

fn stages<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    let n = c.count()?;
    let h = c.s::<T>()?;
    let (mut x, y) = (c.vs::<T>(n)?, c.vs::<T>(n)?);
    c.done()?;
    if function == 19 {
        nb::stages::kick(&mut x, &y, h);
    } else {
        nb::stages::drift(&mut x, &y, h);
    }
    put3(out, &x);
    Ok(())
}

fn vector<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    use nb::vector::{add, cross, dot, norm, scale, sub};
    if function == 23 {
        let (s, a) = (c.s::<T>()?, c.v::<T>()?);
        c.done()?;
        put(out, &scale(s, a));
    } else if function == 26 {
        let a = c.v::<T>()?;
        c.done()?;
        put(out, &[norm(a)]);
    } else {
        let (a, b) = (c.v::<T>()?, c.v::<T>()?);
        c.done()?;
        match function {
            21 => put(out, &add(a, b)),
            22 => put(out, &sub(a, b)),
            24 => put(out, &[dot(a, b)]),
            _ => put(out, &cross(a, b)),
        }
    }
    Ok(())
}

fn pair<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    let four =
        |c: &mut Cur<'_>| Ok::<_, Fault>((c.v::<T>()?, c.v::<T>()?, c.v::<T>()?, c.v::<T>()?));
    let pair_names = ["r1", "v1", "r2", "v2", "dt", "out"];
    if function == 18 {
        let ((r1, v1, r2, v2), dt) = (four(c)?, c.s::<T>()?);
        c.done()?;
        let r = nb::linear_closest_approach(r1, v1, r2, v2, dt)
            .map_err(|e| core_fault(e, &pair_names))?;
        put(out, &r);
    } else {
        let ((r1, v1, r2, v2), radius_sum, dt) = (four(c)?, c.s::<T>()?, c.s::<T>()?);
        c.done()?;
        let r = nb::encounter::linear_collision_time(r1, v1, r2, v2, radius_sum, dt)
            .map_err(|e| core_fault(e, &["r1", "v1", "r2", "v2", "radius_sum", "dt"]))?;
        put(out, r.as_slice());
    }
    Ok(())
}

fn encounter<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    use nb::encounter as en;
    match function {
        17 => {
            let n = c.count()?;
            let pos = c.vs::<T>(n)?;
            c.done()?;
            let names = ["pos", "pos_len", "out_i", "out_j", "out_distance"];
            let (i, j, d) = nb::closest_pair(&pos).map_err(|e| core_fault(e, &names))?;
            let idx = |k: usize| u32::try_from(k).map_or(f64::NAN, f64::from);
            out.extend([idx(i), idx(j), d.to_f64()]);
        }
        18 | 27 => return pair::<T>(function, c, out),
        28 => {
            let (mu1, r1, v1) = (c.s::<T>()?, c.v::<T>()?, c.v::<T>()?);
            let (mu2, r2, v2) = (c.s::<T>()?, c.v::<T>()?, c.v::<T>()?);
            c.done()?;
            let names = ["mu1", "r1", "v1", "mu2", "r2", "v2"];
            let (mu, r, v) =
                en::merge_pair(mu1, r1, v1, mu2, r2, v2).map_err(|e| core_fault(e, &names))?;
            put(out, &[mu]);
            put(out, &r);
            put(out, &v);
        }
        29 | 30 => {
            let (r, r_crit) = (c.s::<T>()?, c.s::<T>()?);
            c.done()?;
            let f = if function == 29 {
                en::changeover_weight::<T>
            } else {
                en::changeover_weight_derivative::<T>
            };
            put(
                out,
                &[f(r, r_crit).map_err(|e| core_fault(e, &["r", "r_crit"]))?],
            );
        }
        _ => {
            let (a1, a2, mu1, mu2, mu_central) = (
                c.s::<T>()?,
                c.s::<T>()?,
                c.s::<T>()?,
                c.s::<T>()?,
                c.s::<T>()?,
            );
            c.done()?;
            let names = ["a1", "a2", "mu1", "mu2", "mu_central"];
            put(
                out,
                &[en::mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
                    .map_err(|e| core_fault(e, &names))?],
            );
        }
    }
    Ok(())
}

fn system<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    use nb::{invariants as inv, timescales as ts};
    let n = c.count()?;
    let softening = if function == 9 { c.s::<T>()? } else { T::ZERO };
    let mu = if function == 7 {
        Vec::new()
    } else {
        c.ss::<T>(n)?
    };
    let mut pos = c.vs::<T>(n)?;
    let mut vel = if matches!(function, 2 | 6 | 34 | 36) {
        Vec::new()
    } else {
        c.vs::<T>(n)?
    };
    c.done()?;
    let names: &[&str] = match function {
        2 => &["mu", "mu_len", "vel", "vel_len", "out"],
        7 => &["pos", "pos_len", "vel", "vel_len", "out"],
        _ => &[
            "mu",
            "mu_len",
            "pos",
            "pos_len",
            "vel",
            "vel_len",
            "softening",
        ],
    };
    let fault = |e| core_fault(e, names);
    match function {
        2 => put(out, &nb::momentum(&mu, &pos).map_err(fault)?),
        3 => put(out, &nb::angular_momentum(&mu, &pos, &vel).map_err(fault)?),
        4 => put3(out, &nb::center_of_mass(&mu, &pos, &vel).map_err(fault)?),
        5 => {
            nb::to_center_of_mass_frame(&mu, &mut pos, &mut vel).map_err(fault)?;
            put3(out, &pos);
            put3(out, &vel);
        }
        15 | 16 => {
            let (mut op, mut ov) = (vec![[T::ZERO; 3]; n], vec![[T::ZERO; 3]; n]);
            let f = if function == 15 {
                nb::to_jacobi::<T>
            } else {
                nb::from_jacobi::<T>
            };
            f(&mu, &pos, &vel, &mut op, &mut ov).map_err(fault)?;
            put3(out, &op);
            put3(out, &ov);
        }
        36 => put3(out, &inv::inertia_tensor(&mu, &pos).map_err(fault)?),
        _ => {
            let value = match function {
                6 => nb::min_free_fall_time(&mu, &pos),
                7 => nb::min_crossing_time(&pos, &vel),
                9 => nb::virial_ratio(&mu, &pos, &vel, softening),
                34 => inv::moment_of_inertia(&mu, &pos),
                35 => inv::moment_of_inertia_rate(&mu, &pos, &vel),
                _ => ts::min_pair_period(&mu, &pos, &vel),
            }
            .map_err(fault)?;
            put(out, &[value]);
        }
    }
    Ok(())
}

fn orbital<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    if function == 8 {
        let (a, e, body, central) = (c.s::<T>()?, c.s::<T>()?, c.s::<T>()?, c.s::<T>()?);
        c.done()?;
        let value = nb::hill_radius(a, e, body, central)
            .map_err(|e| core_fault(e, &["a", "e", "mu_body", "mu_central"]))?;
        put(out, &[value]);
    } else {
        let gm = c.s::<T>()?;
        let dt = if function == 37 { c.s::<T>()? } else { T::ZERO };
        let (pos, vel) = (c.v::<T>()?, c.v::<T>()?);
        c.done()?;
        if function == 37 {
            let result = nb::jacobi::kepler_drift(gm, pos, vel, dt)
                .map_err(|e| core_fault(e, &["gm", "pos", "vel", "dt"]))?;
            put3(out, &result);
        } else {
            let f = if function == 40 {
                nb::timescales::pair_semi_major_axis::<T>
            } else {
                nb::timescales::pair_eccentricity::<T>
            };
            let value = f(gm, pos, vel).map_err(|e| core_fault(e, &["mu_pair", "dr", "dv"]))?;
            put(out, &[value]);
        }
    }
    Ok(())
}

fn extended_step<T: Float>(function: u32, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    let n = c.count()?;
    let softening = if function == 39 { c.s::<T>()? } else { T::ZERO };
    let (dt, steps) = (c.s::<T>()?, c.steps()?);
    let (mu, mut pos, mut vel, mut acc) =
        (c.ss::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?);
    let (mut x, mut y) = (c.vs::<T>(n)?, c.vs::<T>(n)?);
    c.done()?;
    let (result, names): (_, &[&str]) = if function == 38 {
        (
            nb::jacobi::wisdom_holman(&mu, &mut pos, &mut vel, &mut acc, &mut x, &mut y, dt, steps),
            &["mu", "pos", "vel", "acc", "jpos", "jvel", "dt", "steps"],
        )
    } else {
        (
            nb::leapfrog::leapfrog_kdk_compensated(
                &mu,
                &mut pos,
                &mut vel,
                &mut acc,
                (&mut x, &mut y),
                softening,
                dt,
                steps,
            ),
            &[
                "mu",
                "pos",
                "vel",
                "acc",
                "pos_c",
                "vel_c",
                "softening",
                "dt",
                "steps",
            ],
        )
    };
    result.map_err(|e| core_fault(e, names))?;
    for values in [&pos, &vel, &acc, &x, &y] {
        put3(out, values);
    }
    Ok(())
}

/// Calls the function number `function` of the core with the argument list `args`; the result list
/// goes to `out` (empty after an error). The float type `T` is `f64`, or `f32` for the rounded form.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above 16777216 values; [`Fault::Core`] for a core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("argument list too long");
    }
    let mut c = Cur { rest: args };
    let r = match function {
        0 | 1 => gravity::<T>(function, &mut c, out),
        2..=7 | 9 | 15 | 16 | 34..=36 | 42 => system::<T>(function, &mut c, out),
        8 | 37 | 40 | 41 => orbital::<T>(function, &mut c, out),
        38 | 39 => extended_step::<T>(function, &mut c, out),
        10..=14 | 32 | 33 => {
            let f: Integrator<T> = match function {
                10 => nb::leapfrog_kdk::<T>,
                11 => nb::leapfrog_dkd::<T>,
                12 => nb::yoshida4::<T>,
                13 => nb::triple_jump6::<T>,
                14 => nb::triple_jump8::<T>,
                32 => nb::composition::suzuki4::<T>,
                _ => nb::composition::suzuki6::<T>,
            };
            composition(f, &mut c, out)
        }
        17..=18 | 27..=31 => encounter::<T>(function, &mut c, out),
        19 | 20 => stages::<T>(function, &mut c, out),
        21..=26 => vector::<T>(function, &mut c, out),
        _ => bad("unknown function"),
    };
    if r.is_err() {
        out.clear();
    }
    r
}

struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmNbodyErrorDetail,
}

const fn blank() -> RmNbodyErrorDetail {
    RmNbodyErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn bad_detail(why: &str) -> RmNbodyErrorDetail {
    let mut d = blank();
    d.code = RM_NBODY_WASM_BAD_CALL;
    for (slot, b) in d.reason.iter_mut().zip(why.bytes().take(127)) {
        *slot = c_char::from_ne_bytes([b]);
    }
    d
}

fn named_detail(code: i32, field: &str, reason: &str) -> RmNbodyErrorDetail {
    let mut d = blank();
    d.code = code;
    for (dst, text) in [(&mut d.field[..], field), (&mut d.reason[..], reason)] {
        let room = dst.len().saturating_sub(1);
        for (slot, b) in dst.iter_mut().zip(text.bytes().take(room)) {
            *slot = c_char::from_ne_bytes([b]);
        }
    }
    d
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: blank() }) };
}

fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run(call: impl FnOnce(&[f64], &mut Vec<f64>) -> Result<(), Fault>) -> i32 {
    STATE.with_borrow_mut(|s| {
        let State { args, out, detail } = s;
        *detail = match call(args, out) {
            Ok(()) => blank(),
            Err(Fault::BadCall(why)) => bad_detail(why),
            Err(Fault::Core(f)) => f.detail(),
            Err(Fault::Named {
                code,
                field,
                reason,
            }) => named_detail(code, field, reason),
        };
        detail.code
    })
}

/// Sizes the argument list to `count` values (zero filled) and gives its address; 0 when too long.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_args(count: u32) -> u32 {
    let Some(n) = usize::try_from(count).ok().filter(|&n| n <= MAX_VALUES) else {
        return 0;
    };
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
}

/// Calls function `function` in f64; gives the status (0, a C code or 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_call(function: u32) -> i32 {
    run(|args, out| call::<f64>(function, args, out))
}

/// Calls function `function` with each float argument rounded to f32; the status as for f64.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_call_f32(function: u32) -> i32 {
    run(|args, out| call::<f32>(function, args, out))
}

/// The address of the result list (f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| addr(s.out.as_ptr()))
}

/// The number of values of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0))
}

/// The address of the detail record (`RmNbodyErrorDetail` of the C library) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| addr(&raw const s.detail))
}

/// The number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// The address of the zero-terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|k| FUNCTION_NAMES.get(k))
        .map_or(0, |n| addr(n.as_ptr()))
}

/// The address of the zero-terminated name of a status; `bad_call` for 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_status_name(status: i32) -> u32 {
    if status == RM_NBODY_WASM_BAD_CALL {
        return addr(c"bad_call".as_ptr());
    }
    match status & 255 {
        6 => addr(c"bad_std_dev".as_ptr()),
        7 => addr(c"bad_correlation".as_ptr()),
        8 => addr(c"unavailable".as_ptr()),
        _ => addr(ricemath_nbody_capi::rm_nbody_error_kind_name(status)),
    }
}

/// The address of the zero-terminated version of the core crate.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_version() -> u32 {
    addr(ricemath_nbody_capi::rm_nbody_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb::vector::{add, cross, dot, norm, scale, sub};

    const MU: [f64; 2] = [1.0, 0.5];
    const POS: [f64; 6] = [-1.0, 0.0, 0.0, 1.0, 0.5, 0.0];
    const VEL: [f64; 6] = [0.0, 0.5, 0.0, 0.0, -0.5, 0.1];
    const ACC: [f64; 6] = [0.3, 0.1, 0.2, 0.4, 0.6, 0.5];
    const A: [f64; 3] = [0.1, 0.2, 0.3];
    const B: [f64; 3] = [-0.4, 0.5, 0.7];

    fn cat(parts: &[&[f64]]) -> Vec<f64> {
        parts.concat()
    }
    fn ts<T: Float>(v: &[f64]) -> Vec<T> {
        v.iter().map(|&x| T::from_f64(x)).collect()
    }
    fn v3<T: Float>(v: &[f64]) -> Vec<[T; 3]> {
        v.chunks_exact(3)
            .map(|c| [T::from_f64(c[0]), T::from_f64(c[1]), T::from_f64(c[2])])
            .collect()
    }
    fn t3<T: Float>(v: [f64; 3]) -> [T; 3] {
        [T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2])]
    }
    fn integ<T: Float>(f: Integrator<T>) -> Vec<f64> {
        let (mu, mut p, mut v, mut a) = (
            ts::<T>(&MU),
            v3::<T>(&POS),
            v3::<T>(&VEL),
            v3::<T>(&[0.0; 6]),
        );
        f(
            &mu,
            &mut p,
            &mut v,
            &mut a,
            T::from_f64(0.01),
            T::from_f64(0.01),
            3,
        )
        .unwrap();
        let mut out = Vec::new();
        put3(&mut out, &p);
        put3(&mut out, &v);
        put3(&mut out, &a);
        out
    }

    type Case = (u32, Vec<f64>, Vec<f64>);

    fn out<T: Float>(x: &[T]) -> Vec<f64> {
        let mut o = Vec::new();
        put(&mut o, x);
        o
    }
    type Stage<T> = fn(&mut [[T; 3]], &[[T; 3]], T);
    fn st<T: Float>(f: Stage<T>, x: &[f64], y: &[f64]) -> Vec<f64> {
        let mut m = v3::<T>(x);
        f(&mut m, &v3::<T>(y), T::from_f64(0.1));
        let mut o = Vec::new();
        put3(&mut o, &m);
        o
    }

    /// Every function of this part: (number, arguments, the core result called directly).
    fn system_cases<T: Float>() -> Vec<Case> {
        let t = T::from_f64;
        let one = |x: T| out(&[x]);
        let mut acc = vec![[T::ZERO; 3]; 2];
        nb::accelerations(&ts::<T>(&MU), &v3::<T>(&POS), t(0.01), &mut acc).unwrap();
        let mut o = Vec::new();
        put3(&mut o, &acc);
        let e = nb::energy(&ts::<T>(&MU), &v3::<T>(&POS), &v3::<T>(&VEL), t(0.01)).unwrap();
        let cp = nb::closest_pair(&v3::<T>(&POS)).unwrap();
        let (r1, v1, r2, v2) = (
            t3::<T>(A),
            t3::<T>(B),
            t3::<T>([1.0, 2.0, 3.0]),
            t3::<T>([0.5, 0.0, -0.5]),
        );
        let lca = nb::linear_closest_approach(r1, v1, r2, v2, t(0.3)).unwrap();
        let lct = nb::encounter::linear_collision_time(r1, v1, r2, v2, t(5.0), t(0.3)).unwrap();
        let mp = nb::encounter::merge_pair(t(1.0), r1, v1, t(2.0), r2, v2).unwrap();
        let mpv = [one(mp.0), out(&mp.1), out(&mp.2)].concat();
        let lcav = out(&lca);
        let two = [0.3, 2.0];
        let (hr, w, dw) = (
            nb::encounter::mutual_hill_radius(t(1.0), t(1.5), t(1e-3), t(2e-3), t(1.0)).unwrap(),
            nb::encounter::changeover_weight(t(0.3), t(2.0)).unwrap(),
            nb::encounter::changeover_weight_derivative(t(0.3), t(2.0)).unwrap(),
        );
        let s = |x: &[f64]| cat(&[&[2.0, 0.01], x]);
        let c = |g: &[&[f64]]| cat(g);
        let ints = cat(&[&[2.0, 0.01, 0.01, 3.0], &MU, &POS, &VEL, &[0.0; 6]]);
        vec![
            (0, s(&cat(&[&MU, &POS])), o),
            (1, s(&c(&[&MU, &POS, &VEL])), one(e)),
            (12, ints.clone(), integ::<T>(nb::yoshida4)),
            (13, ints.clone(), integ::<T>(nb::triple_jump6)),
            (14, ints.clone(), integ::<T>(nb::triple_jump8)),
            (32, ints.clone(), integ::<T>(nb::composition::suzuki4)),
            (33, ints, integ::<T>(nb::composition::suzuki6)),
            (
                17,
                cat(&[&[2.0], &POS]),
                vec![
                    f64::from(u32::try_from(cp.0).unwrap()),
                    f64::from(u32::try_from(cp.1).unwrap()),
                    cp.2.to_f64(),
                ],
            ),
            (
                18,
                cat(&[&A, &B, &[1.0, 2.0, 3.0, 0.5, 0.0, -0.5, 0.3]]),
                lcav,
            ),
            (
                27,
                cat(&[&A, &B, &[1.0, 2.0, 3.0, 0.5, 0.0, -0.5, 5.0, 0.3]]),
                lct.map_or(vec![], one),
            ),
            (
                28,
                cat(&[&[1.0], &A, &B, &[2.0, 1.0, 2.0, 3.0, 0.5, 0.0, -0.5]]),
                mpv,
            ),
            (29, two.to_vec(), one(w)),
            (30, two.to_vec(), one(dw)),
            (31, vec![1.0, 1.5, 1e-3, 2e-3, 1.0], one(hr)),
        ]
    }

    fn stage_vector_cases<T: Float>() -> Vec<Case> {
        let t = T::from_f64;
        let one = |x: T| out(&[x]);
        let vec = |x: [T; 3]| out(&x);
        let (a, b) = (t3::<T>(A), t3::<T>(B));
        let ab = cat(&[&A, &B]);
        vec![
            (
                19,
                cat(&[&[2.0, 0.1], &VEL, &ACC]),
                st::<T>(nb::stages::kick, &VEL, &ACC),
            ),
            (
                20,
                cat(&[&[2.0, 0.1], &POS, &VEL]),
                st::<T>(nb::stages::drift, &POS, &VEL),
            ),
            (21, ab.clone(), vec(add(a, b))),
            (22, ab.clone(), vec(sub(a, b))),
            (23, cat(&[&[0.7], &A]), vec(scale(t(0.7), a))),
            (24, ab.clone(), one(dot(a, b))),
            (25, ab, vec(cross(a, b))),
            (26, A.to_vec(), one(norm(a))),
        ]
    }

    fn remaining_cases<T: Float>() -> Vec<Case> {
        let t = T::from_f64;
        let (mu, p, v) = (ts::<T>(&MU), v3::<T>(&POS), v3::<T>(&VEL));
        let sys = cat(&[&[2.0], &MU, &POS, &VEL]);
        let mp = cat(&[&[2.0], &MU, &POS]);
        let mut matrix = Vec::new();
        put3(
            &mut matrix,
            &nb::invariants::inertia_tensor(&mu, &p).unwrap(),
        );
        let mut center = Vec::new();
        put3(&mut center, &nb::center_of_mass(&mu, &p, &v).unwrap());
        let (mut cp, mut cv) = (p.clone(), v.clone());
        nb::to_center_of_mass_frame(&mu, &mut cp, &mut cv).unwrap();
        let mut frame = Vec::new();
        put3(&mut frame, &cp);
        put3(&mut frame, &cv);
        let cases = vec![
            (
                2,
                cat(&[&[2.0], &MU, &VEL]),
                out(&nb::momentum(&mu, &v).unwrap()),
            ),
            (
                3,
                sys.clone(),
                out(&nb::angular_momentum(&mu, &p, &v).unwrap()),
            ),
            (4, sys.clone(), center),
            (5, sys.clone(), frame),
            (
                6,
                mp.clone(),
                out(&[nb::min_free_fall_time(&mu, &p).unwrap()]),
            ),
            (
                7,
                cat(&[&[2.0], &POS, &VEL]),
                out(&[nb::min_crossing_time(&p, &v).unwrap()]),
            ),
            (
                8,
                vec![1.2, 0.3, 0.01, 1.5],
                out(&[nb::hill_radius(t(1.2), t(0.3), t(0.01), t(1.5)).unwrap()]),
            ),
            (
                9,
                cat(&[&[2.0, 0.01], &MU, &POS, &VEL]),
                out(&[nb::virial_ratio(&mu, &p, &v, t(0.01)).unwrap()]),
            ),
            (
                34,
                mp.clone(),
                out(&[nb::invariants::moment_of_inertia(&mu, &p).unwrap()]),
            ),
            (
                35,
                sys.clone(),
                out(&[nb::invariants::moment_of_inertia_rate(&mu, &p, &v).unwrap()]),
            ),
            (36, mp, matrix),
            (
                42,
                sys.clone(),
                out(&[nb::timescales::min_pair_period(&mu, &p, &v).unwrap()]),
            ),
        ];
        cases
    }

    fn orbital_cases<T: Float>() -> Vec<Case> {
        let t = T::from_f64;
        let (mu, p, v) = (ts::<T>(&MU), v3::<T>(&POS), v3::<T>(&VEL));
        let sys = cat(&[&[2.0], &MU, &POS, &VEL]);
        let mut cases = Vec::new();
        let ints = cat(&[&[2.0, 0.01, 0.01, 3.0], &MU, &POS, &VEL, &[0.0; 6]]);
        cases.push((10, ints.clone(), integ::<T>(nb::leapfrog_kdk)));
        cases.push((11, ints.clone(), integ::<T>(nb::leapfrog_dkd)));
        for id in [15, 16] {
            let f = if id == 15 {
                nb::to_jacobi::<T>
            } else {
                nb::from_jacobi::<T>
            };
            let (mut op, mut ov) = (vec![[T::ZERO; 3]; 2], vec![[T::ZERO; 3]; 2]);
            f(&mu, &p, &v, &mut op, &mut ov).unwrap();
            let mut expected = Vec::new();
            put3(&mut expected, &op);
            put3(&mut expected, &ov);
            cases.push((id, sys.clone(), expected));
        }
        let mut kd = Vec::new();
        put3(
            &mut kd,
            &nb::jacobi::kepler_drift(t(1.5), t3::<T>(A), t3::<T>(B), t(0.01)).unwrap(),
        );
        cases.push((37, cat(&[&[1.5, 0.01], &A, &B]), kd));
        for id in [40, 41] {
            let f = if id == 40 {
                nb::timescales::pair_semi_major_axis::<T>
            } else {
                nb::timescales::pair_eccentricity::<T>
            };
            cases.push((
                id,
                cat(&[&[1.5], &A, &B]),
                out(&[f(t(1.5), t3::<T>(A), t3::<T>(B)).unwrap()]),
            ));
        }
        for id in [38, 39] {
            let (mut p, mut v, mut a) = (p.clone(), v.clone(), vec![[T::ZERO; 3]; 2]);
            let (mut x, mut y) = (vec![[t(0.001); 3]; 2], vec![[t(-0.002); 3]; 2]);
            let args = if id == 38 {
                cat(&[
                    &[2.0, 0.01, 3.0],
                    &MU,
                    &POS,
                    &VEL,
                    &[0.0; 6],
                    &[0.001; 6],
                    &[-0.002; 6],
                ])
            } else {
                cat(&[&ints, &[0.001; 6], &[-0.002; 6]])
            };
            if id == 38 {
                nb::jacobi::wisdom_holman(&mu, &mut p, &mut v, &mut a, &mut x, &mut y, t(0.01), 3)
                    .unwrap();
            } else {
                nb::leapfrog::leapfrog_kdk_compensated(
                    &mu,
                    &mut p,
                    &mut v,
                    &mut a,
                    (&mut x, &mut y),
                    t(0.01),
                    t(0.01),
                    3,
                )
                .unwrap();
            }
            let mut expected = Vec::new();
            for values in [&p, &v, &a, &x, &y] {
                put3(&mut expected, values);
            }
            cases.push((id, args, expected));
        }
        cases
    }

    fn cases<T: Float>() -> Vec<Case> {
        let mut cases = system_cases::<T>();
        cases.extend(stage_vector_cases::<T>());
        cases.extend(remaining_cases::<T>());
        cases.extend(orbital_cases::<T>());
        cases
    }

    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    #[test]
    fn each_function_gives_the_core_bits() {
        for (f, args, want) in cases::<f64>() {
            let mut out = Vec::new();
            assert!(call::<f64>(f, &args, &mut out).is_ok(), "f64 {f}");
            assert_eq!(bits(&out), bits(&want), "f64 {f}");
        }
        for (f, args, want) in cases::<f32>() {
            let mut out = Vec::new();
            assert!(call::<f32>(f, &args, &mut out).is_ok(), "f32 {f}");
            assert_eq!(bits(&out), bits(&want), "f32 {f}");
        }
    }

    fn status(function: u32, args: &[f64], f32_form: bool) -> i32 {
        STATE.with_borrow_mut(|s| s.args = args.to_vec());
        if f32_form {
            rm_nbody_wasm_call_f32(function)
        } else {
            rm_nbody_wasm_call(function)
        }
    }
    fn text(d: &[c_char]) -> String {
        d.iter()
            .take_while(|&&c| c != 0)
            .map(|&c| char::from(c.to_ne_bytes()[0]))
            .collect()
    }

    #[test]
    fn a_wrong_call_gives_100_and_no_result() {
        for (f, args, _) in cases::<f64>() {
            let mut short = args.clone();
            short.pop();
            let mut long = args;
            long.push(1.0);
            for bad_args in [short, long] {
                for rounded in [false, true] {
                    assert_eq!(status(f, &bad_args, rounded), RM_NBODY_WASM_BAD_CALL, "{f}");
                    assert_eq!(rm_nbody_wasm_result_len(), 0);
                }
            }
        }
        for f in [43, 99, u32::MAX] {
            for rounded in [false, true] {
                assert_eq!(status(f, &[], rounded), RM_NBODY_WASM_BAD_CALL);
                assert_eq!(rm_nbody_wasm_result_len(), 0);
            }
        }
        assert_eq!(
            status(21, &vec![0.0; MAX_VALUES + 1], false),
            RM_NBODY_WASM_BAD_CALL
        );
        assert_eq!(
            status(17, &[1.5, 0.0, 0.0, 0.0], false),
            RM_NBODY_WASM_BAD_CALL
        );
        STATE.with_borrow(|s| assert_eq!(text(&s.detail.reason), "count is not a whole number"));
    }

    #[test]
    fn a_core_error_gives_its_c_code_and_field() {
        let mut neg_mu = cat(&[&[2.0, 0.01], &[-1.0, 0.5], &POS]);
        for (f, args, code, field) in [
            (0, core::mem::take(&mut neg_mu), 257, "mu"),
            (2, cat(&[&[2.0], &[-1.0, 0.5], &VEL]), 257, "mu"),
            (15, cat(&[&[2.0], &[-1.0, 0.5], &POS, &VEL]), 257, "mu"),
            (
                10,
                cat(&[&[2.0, 0.01, f64::NAN, 3.0], &MU, &POS, &VEL, &[0.0; 6]]),
                2561,
                "dt",
            ),
            (8, vec![1.0, 1.0, 0.1, 1.0], 513, "e"),
            (29, vec![-1.0, 2.0], 257, "r"),
            (29, vec![1.0, 0.0], 513, "r_crit"),
            (
                12,
                cat(&[&[2.0, 0.01, f64::NAN, 1.0], &MU, &POS, &VEL, &[0.0; 6]]),
                2561,
                "dt",
            ),
        ] {
            for rounded in [false, true] {
                assert_eq!(status(f, &args, rounded), code, "{f}");
                STATE.with_borrow(|s| {
                    assert_eq!(text(&s.detail.field), field);
                    assert_eq!(s.detail.code, code);
                });
                assert_eq!(rm_nbody_wasm_result_len(), 0);
            }
        }
        assert_eq!(status(29, &[0.3, 2.0], false), 0);
        assert_eq!(rm_nbody_wasm_result_len(), 1);
    }

    #[test]
    fn function_names_follow_the_c_export_lines() {
        let src = include_str!("../../capi/src/lib.rs");
        let names: Vec<&str> = src
            .lines()
            .filter_map(|l| {
                l.strip_prefix("export!(rm_nbody_")
                    .or(l.strip_prefix("integrator!(rm_nbody_"))
                    .or(l.strip_prefix("jacobi!(rm_nbody_"))
            })
            .filter_map(|l| l.split(',').next())
            .filter(|n| !n.ends_with("_f32"))
            // WebAssembly does not have yoshida6 yet (its page says so).
            .filter(|n| *n != "rm_nbody_yoshida6")
            .collect();
        assert_eq!(names.len(), C_EXPORT_COUNT + 24);
        assert_eq!(FUNCTION_NAMES.len(), C_EXPORT_COUNT + 24);
        for n in &names {
            assert!(FUNCTION_NAMES.iter().any(|f| f.to_str() == Ok(*n)));
        }
        assert_eq!(rm_nbody_wasm_function_count(), 43);
    }
}
