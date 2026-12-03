//! WebAssembly module of `ricemath-nbody`: a plain C ABI with numbered calls (see `docs/wasm.md`).
//!
//! The module has no formula of its own: [`call`] reads the argument list, calls the core function
//! and writes the result list. The host writes the arguments in linear memory, calls
//! `rm_nbody_wasm_call` (f64) or `rm_nbody_wasm_call_f32` (each float argument rounded to f32) and
//! reads the results. Argument list: the body count `n` first (only for slice functions), then the
//! scalars and vectors in the order of the Rust parameters, then the slices (3 values per body, except
//! `mu`). Results are in field order, f64 each.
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
    c"accelerations", c"energy", c"momentum", c"angular_momentum", c"center_of_mass",
    c"to_center_of_mass_frame", c"min_free_fall_time", c"min_crossing_time", c"hill_radius",
    c"virial_ratio", c"leapfrog_kdk", c"leapfrog_dkd", c"yoshida4", c"triple_jump6",
    c"triple_jump8", c"to_jacobi", c"from_jacobi", c"closest_pair", c"linear_closest_approach",
    c"kick", c"drift", c"add", c"sub", c"scale", c"dot", c"cross", c"norm", c"linear_collision_time",
    c"merge_pair", c"changeover_weight", c"changeover_weight_derivative", c"mutual_hill_radius",
    c"suzuki4", c"suzuki6", c"moment_of_inertia", c"moment_of_inertia_rate", c"inertia_tensor",
    c"kepler_drift", c"wisdom_holman", c"leapfrog_kdk_compensated", c"pair_semi_major_axis",
    c"pair_eccentricity", c"min_pair_period",
];

/// Why a call gave no result.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// A wrong argument count, an unknown or not yet available function, or a list that is too long.
    BadCall(&'static str),
    /// A core error, with the C code and detail of the C library.
    Core(ricemath_nbody_capi::Fault),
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
        let (&x, rest) = self.rest.split_first().ok_or(Fault::BadCall("too few values"))?;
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
        usize::try_from(n).ok().filter(|&n| n <= MAX_VALUES).ok_or(Fault::BadCall("count too large"))
    }
    fn steps(&mut self) -> Res<u32> {
        exact_u32(self.num()?).ok_or(Fault::BadCall("steps is not a whole number"))
    }
    fn take(&mut self, k: usize) -> Res<&[f64]> {
        let (head, rest) = self.rest.split_at_checked(k).ok_or(Fault::BadCall("too few values"))?;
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
        if self.rest.is_empty() { Ok(()) } else { bad("too many values") }
    }
}

fn put<T: Float>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|&x| x.to_f64()));
}

fn put3<T: Float>(out: &mut Vec<f64>, v: &[[T; 3]]) {
    out.extend(v.iter().flatten().map(|&x| x.to_f64()));
}

type Integrator<T> = fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

const INTEGRATOR_NAMES: [&str; 11] =
    ["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "acc", "acc_len", "softening", "dt", "steps"];

fn composition<T: Float>(f: Integrator<T>, c: &mut Cur<'_>, out: &mut Vec<f64>) -> Res<()> {
    let n = c.count()?;
    let (softening, dt, steps) = (c.s::<T>()?, c.s::<T>()?, c.steps()?);
    let (mu, mut pos, mut vel, mut acc) = (c.ss::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?, c.vs::<T>(n)?);
    c.done()?;
    f(&mu, &mut pos, &mut vel, &mut acc, softening, dt, steps).map_err(|e| core_fault(e, &INTEGRATOR_NAMES))?;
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
        let names = ["mu", "mu_len", "pos", "pos_len", "softening", "acc", "acc_len"];
        nb::accelerations(&mu, &pos, softening, &mut acc).map_err(|e| core_fault(e, &names))?;
        put3(out, &acc);
    } else {
        let vel = c.vs::<T>(n)?;
        c.done()?;
        let names = ["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "softening", "out"];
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
    let four = |c: &mut Cur<'_>| Ok::<_, Fault>((c.v::<T>()?, c.v::<T>()?, c.v::<T>()?, c.v::<T>()?));
    let pair_names = ["r1", "v1", "r2", "v2", "dt", "out"];
    if function == 18 {
        let ((r1, v1, r2, v2), dt) = (four(c)?, c.s::<T>()?);
        c.done()?;
        let r = nb::linear_closest_approach(r1, v1, r2, v2, dt).map_err(|e| core_fault(e, &pair_names))?;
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
            let (mu, r, v) = en::merge_pair(mu1, r1, v1, mu2, r2, v2).map_err(|e| core_fault(e, &names))?;
            put(out, &[mu]);
            put(out, &r);
            put(out, &v);
        }
        29 | 30 => {
            let (r, r_crit) = (c.s::<T>()?, c.s::<T>()?);
            c.done()?;
            let f = if function == 29 { en::changeover_weight::<T> } else { en::changeover_weight_derivative::<T> };
            put(out, &[f(r, r_crit).map_err(|e| core_fault(e, &["r", "r_crit"]))?]);
        }
        _ => {
            let (a1, a2, mu1, mu2, mu_central) = (c.s::<T>()?, c.s::<T>()?, c.s::<T>()?, c.s::<T>()?, c.s::<T>()?);
            c.done()?;
            let names = ["a1", "a2", "mu1", "mu2", "mu_central"];
            put(out, &[en::mutual_hill_radius(a1, a2, mu1, mu2, mu_central).map_err(|e| core_fault(e, &names))?]);
        }
    }
    Ok(())
}

/// Calls the function number `function` of the core with the argument list `args`; the result list
/// goes to `out` (empty after an error). The float type `T` is `f64`, or `f32` for the rounded form.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above 16777216 values (also a
/// number that a later part adds); [`Fault::Core`] for a core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("argument list too long");
    }
    let mut c = Cur { rest: args };
    let r = match function {
        0 | 1 => gravity::<T>(function, &mut c, out),
        12..=14 | 32 | 33 => {
            let f: Integrator<T> = match function {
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
        0..=42 => bad("function not available yet"),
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

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: blank() }) };
}

fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let State { args, out, detail } = s;
        *detail = match call::<T>(function, args, out) {
            Ok(()) => blank(),
            Err(Fault::BadCall(why)) => bad_detail(why),
            Err(Fault::Core(f)) => f.detail(),
        };
        detail.code
    })
}

/// Sizes the argument list to `count` values (zero filled) and gives its address; 0 when too long.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_args(count: u32) -> u32 {
    let Some(n) = usize::try_from(count).ok().filter(|&n| n <= MAX_VALUES) else { return 0 };
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
}

/// Calls function `function` in f64; gives the status (0, a C code or 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Calls function `function` with each float argument rounded to f32; the status as for f64.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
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
    addr(ricemath_nbody_capi::rm_nbody_error_kind_name(status))
}

/// The address of the zero-terminated version of the core crate.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_wasm_version() -> u32 {
    addr(ricemath_nbody_capi::rm_nbody_version())
}

#[cfg(test)]
mod tests;
