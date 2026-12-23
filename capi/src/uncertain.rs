//! Uncertain forms of the C functions: `_u` (one `rm_measured` for each input) and `_propagate`
//! (arrays, with an optional correlation matrix and the full gradient).
//!
//! This layer has no formula of its own, except the closed-form slopes of the Henon time unit in
//! `unit_system_gradient`. Each value has the bits of the plain result. An error writes nothing
//! to the outputs. A warning or an unavailable output gives status 0 and a `note`.
//!
//! `note`: 0 nothing to report; otherwise `kind + 256 * (input position + 1)`, with kind 1
//! `near_limit` (the result is valid) and kind 2 `unavailable` (value and `std_dev` are NaN).
use super::{Fault, R, RmNbodyErrorDetail, at, fault_of, finish, nn, sl};
use core::ffi::c_char;
use ricemath_nbody::uncertain::{Field, Measured, Propagated, Uncertain, UncertainError, Warning};
use ricemath_nbody::units::UnitSystemU;
use ricemath_nbody::{Float, encounter, timescales, units};

/// A `std_dev` is negative, infinite or NaN.
pub const RM_NBODY_BAD_STD_DEV: i32 = 6;
/// The correlation matrix is not valid.
pub const RM_NBODY_BAD_CORRELATION: i32 = 7;
/// The only output (or every output) is unavailable; the reason is in the detail.
pub const RM_NBODY_UNAVAILABLE: i32 = 8;
/// Note kind: the result is valid, an input is near a limit or a corner.
pub const RM_NBODY_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: value and `std_dev` are NaN.
pub const RM_NBODY_NOTE_UNAVAILABLE: i32 = 2;

/// An input: a value and its standard deviation. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOf<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
}

/// An output: a value, its standard deviation and a note. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOutOf<T> {
    /// The value; the bits of the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or `kind + 256 * (input position + 1)`.
    pub note: i32,
}

/// Input of the `f64` functions (`rm_measured`).
pub type RmMeasured = RmMeasuredOf<f64>;
/// Input of the `f32` functions (`rm_measured_f32`).
pub type RmMeasuredF32 = RmMeasuredOf<f32>;
/// Output of the `f64` functions (`rm_measured_out`).
pub type RmMeasuredOut = RmMeasuredOutOf<f64>;
/// Output of the `f32` functions (`rm_measured_out_f32`).
pub type RmMeasuredOutF32 = RmMeasuredOutOf<f32>;

/// Result of `henon_units_hm86_u`: one output for each unit.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmNbodyUnitSystemOutOf<T> {
    /// The length unit.
    pub length: RmMeasuredOutOf<T>,
    /// The mass unit.
    pub mass: RmMeasuredOutOf<T>,
    /// The time unit.
    pub time: RmMeasuredOutOf<T>,
}

/// Static text of a note; the text is not to be freed.
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_note_text(note: i32) -> *const c_char {
    let text: &'static [u8] = match note & 255 {
        0 => b"nothing to report\0",
        1 => b"near_limit: the result is valid; the input is within 2 standard deviations of a limit or a corner\0",
        2 => b"unavailable: value and std_dev are NaN\0",
        _ => b"unknown note\0",
    };
    text.as_ptr().cast()
}

fn note_of(w: Option<Warning>, names: &[&str]) -> i32 {
    w.map_or(0, |w| {
        let p = names.iter().position(|n| *n == w.input).unwrap_or(0);
        at(RM_NBODY_NOTE_NEAR_LIMIT, i32::try_from(p).unwrap_or(0))
    })
}

fn out_of<T: Float>(u: &Uncertain<T>, names: &[&str]) -> RmMeasuredOutOf<T> {
    RmMeasuredOutOf {
        value: u.value,
        std_dev: u.std_dev,
        note: note_of(u.warning, names),
    }
}

fn field_out<T: Float>(f: &Field<T>, names: &[&str]) -> RmMeasuredOutOf<T> {
    match f {
        Ok(u) => out_of(u, names),
        Err(_) => RmMeasuredOutOf {
            value: T::from_f64(f64::NAN),
            std_dev: T::from_f64(f64::NAN),
            note: RM_NBODY_NOTE_UNAVAILABLE,
        },
    }
}

/// The fault of an uncertain error; `sd_pos` and `corr_pos` are argument positions.
fn ufault(e: &UncertainError, names: &[&str], sd_pos: Option<i32>, corr_pos: i32) -> Fault {
    match e {
        UncertainError::Plain(p) => fault_of(p, names),
        UncertainError::BadStdDev { input } => {
            let k = sd_pos.or_else(|| {
                names
                    .iter()
                    .position(|n| n == input)
                    .and_then(|p| i32::try_from(p).ok())
            });
            Fault {
                code: k.map_or(RM_NBODY_BAD_STD_DEV, |k| at(RM_NBODY_BAD_STD_DEV, k)),
                field: "std_dev",
                reason: "std_dev is negative, infinite or NaN",
            }
        }
        UncertainError::BadCorrelation { reason } => Fault {
            code: at(RM_NBODY_BAD_CORRELATION, corr_pos),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_NBODY_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        _ => Fault {
            code: super::RM_NBODY_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// Runs the core call; a panic gives the panic code (with feature `std`).
fn guard<X>(f: impl FnOnce() -> Result<X, Fault>) -> Result<X, Fault> {
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: super::RM_NBODY_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let r = f();
    r
}

fn measured<T: Float>(m: RmMeasuredOf<T>, k: usize) -> Result<Measured<T>, Fault> {
    Measured::new(m.value, m.std_dev).map_err(|_| Fault {
        code: at(RM_NBODY_BAD_STD_DEV, i32::try_from(k).unwrap_or(0)),
        field: "std_dev",
        reason: "std_dev is negative, infinite or NaN",
    })
}

/// The arrays of a `_propagate` call, checked and read.
struct Arrays<T, const N: usize> {
    values: [T; N],
    sds: [T; N],
    corr: Option<[[T; N]; N]>,
}

/// Reads the arrays: `values` is argument 0, `std_devs` 1, `corr` 2.
unsafe fn read_arrays<T: Float, const N: usize>(
    values: *const T,
    std_devs: *const T,
    corr: *const T,
) -> Result<Arrays<T, N>, Fault> {
    nn(values, 0, "values")?;
    nn(std_devs, 1, "std_devs")?;
    // SAFETY: both pointers are non-null and the caller gives `N` values.
    let v = unsafe { sl(values, N) };
    // SAFETY: as above.
    let s = unsafe { sl(std_devs, N) };
    let mut a = Arrays {
        values: [T::ZERO; N],
        sds: [T::ZERO; N],
        corr: None,
    };
    a.values.copy_from_slice(v);
    a.sds.copy_from_slice(s);
    if !corr.is_null() {
        // SAFETY: the caller gives `N * N` values at a non-null `corr`.
        let c = unsafe { sl(corr, N * N) };
        let mut m = [[T::ZERO; N]; N];
        for (row, chunk) in m.iter_mut().zip(c.chunks(N)) {
            row.copy_from_slice(chunk);
        }
        a.corr = Some(m);
    }
    Ok(a)
}

type Outs<T> = (*mut T, *mut T, *mut i32, *mut T);

/// Writes one result row of a `_propagate` call.
unsafe fn write_row<T: Float>(
    row: usize,
    n_in: usize,
    o: &RmMeasuredOutOf<T>,
    grad: Option<&[T]>,
    out: Outs<T>,
) {
    // SAFETY: the caller checked the pointers and gives one slot for each output.
    unsafe { wr(out.0, row, o.value) };
    // SAFETY: as above.
    unsafe { wr(out.1, row, o.std_dev) };
    // SAFETY: as above.
    unsafe { wr(out.2, row, o.note) };
    if !out.3.is_null() {
        for j in 0..n_in {
            let g = grad.and_then(|g| g.get(j).copied());
            // SAFETY: `out_grad` has one slot for each output and input.
            unsafe {
                wr(
                    out.3,
                    row * n_in + j,
                    g.unwrap_or_else(|| T::from_f64(f64::NAN)),
                );
            }
        }
    }
}

/// Writes `v` at slot `i` of `p`.
unsafe fn wr<T>(p: *mut T, i: usize, v: T) {
    // SAFETY: the caller gives a valid slot.
    unsafe { p.wrapping_add(i).write(v) }
}

fn check_outs<T>(out: &Outs<T>) -> R {
    nn(out.0, 3, "out_value")?;
    nn(out.1, 4, "out_std_dev")?;
    nn(out.2, 5, "out_note")
}

unsafe fn single_u<T: Float, const N: usize>(
    inputs: [RmMeasuredOf<T>; N],
    names: [&str; N],
    out: *mut RmMeasuredOutOf<T>,
    call: impl FnOnce([Measured<T>; N]) -> Result<Uncertain<T>, UncertainError>,
) -> R {
    nn(out, i32::try_from(N).unwrap_or(0), "out")?;
    let r = guard(|| {
        let mut ms = [Measured::exact(T::ZERO); N];
        for (i, (slot, m)) in ms.iter_mut().zip(inputs.iter()).enumerate() {
            *slot = measured(*m, i)?;
        }
        call(ms).map_err(|e| ufault(&e, &names, None, 0))
    })?;
    // SAFETY: `out` is non-null and valid for one output.
    unsafe { out.write(out_of(&r, &names)) };
    Ok(())
}

type PropCall<T, const N: usize> =
    fn([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>;

unsafe fn single_p<T: Float, const N: usize>(
    arrays: (*const T, *const T, *const T),
    names: [&str; N],
    out: Outs<T>,
    call: PropCall<T, N>,
) -> R {
    // SAFETY: the caller keeps the contract of the exported function.
    let a = unsafe { read_arrays::<T, N>(arrays.0, arrays.1, arrays.2) }?;
    check_outs(&out)?;
    let r = guard(|| {
        call(a.values, a.sds, a.corr.as_ref()).map_err(|e| ufault(&e, &names, Some(1), 2))
    })?;
    // SAFETY: the pointers are checked; `out.3` is null or has `N` slots.
    unsafe { write_row(0, N, &out_of(&r.output, &names), Some(&r.gradient), out) };
    Ok(())
}

/// Slopes of the three Henon units for (`total_mass`, `virial_radius`, `g`).
fn unit_system_gradient<T: Float>(values: &[T; 3], time: T) -> [[f64; 3]; 3] {
    let [m, r, g] = values.map(Float::to_f64);
    let t = time.to_f64();
    [
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [-t / (2.0 * m), 1.5 * t / r, -t / (2.0 * g)],
    ]
}

const HENON: [&str; 3] = ["total_mass", "virial_radius", "g"];

/// An error when no output is left.
fn some_left<T: Float>(s: &UnitSystemU<T>) -> Result<(), Fault> {
    match [&s.length, &s.mass, &s.time].map(|f| f.as_ref().err().copied()) {
        [Some(_), Some(_), Some(e)] => {
            Err(ufault(&UncertainError::Unavailable(e), &HENON, None, 0))
        }
        _ => Ok(()),
    }
}

unsafe fn henon_u_impl<T: Float>(
    total_mass: RmMeasuredOf<T>,
    virial_radius: RmMeasuredOf<T>,
    g: RmMeasuredOf<T>,
    out: *mut RmNbodyUnitSystemOutOf<T>,
) -> R {
    nn(out, 3, "out")?;
    let s = guard(|| {
        let ms = [
            measured(total_mass, 0)?,
            measured(virial_radius, 1)?,
            measured(g, 2)?,
        ];
        let s = units::henon_units_hm86_u(ms[0], ms[1], ms[2])
            .map_err(|e| ufault(&e, &HENON, None, 0))?;
        some_left(&s)?;
        Ok(s)
    })?;
    let o = RmNbodyUnitSystemOutOf {
        length: field_out(&s.length, &HENON),
        mass: field_out(&s.mass, &HENON),
        time: field_out(&s.time, &HENON),
    };
    // SAFETY: `out` is non-null and valid for one struct.
    unsafe { out.write(o) };
    Ok(())
}

unsafe fn henon_p_impl<T: Float>(
    values: *const T,
    std_devs: *const T,
    corr: *const T,
    out: Outs<T>,
) -> R {
    // SAFETY: the caller keeps the contract of the exported function.
    let a = unsafe { read_arrays::<T, 3>(values, std_devs, corr) }?;
    check_outs(&out)?;
    let (s, rows) = guard(|| {
        let s = units::henon_units_hm86_propagate(a.values, a.sds, a.corr.as_ref())
            .map_err(|e| ufault(&e, &HENON, Some(1), 2))?;
        some_left(&s)?;
        let time = s.time.as_ref().map_or(T::ZERO, |u| u.value);
        Ok((s, unit_system_gradient(&a.values, time)))
    })?;
    for (i, f) in [&s.length, &s.mass, &s.time].into_iter().enumerate() {
        let o = field_out(f, &HENON);
        let g = rows.get(i).map(|r| r.map(T::from_f64));
        let g = if f.is_ok() { g } else { None };
        // SAFETY: the pointers are checked; `out.3` is null or has 9 slots.
        unsafe { write_row(i, 3, &o, g.as_ref().map(|g| &g[..]), out) };
    }
    Ok(())
}

macro_rules! export_u {
    ($name:ident, $t:ty, $core:path, [$($arg:ident),+]) => {
        /// Uncertain form: one `rm_measured` for each input, in the order of the plain function.
        ///
        /// # Safety
        /// `out` is null or valid for one output; `detail` is null or a writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: RmMeasuredOf<$t>),+, out: *mut RmMeasuredOutOf<$t>,
            detail: *mut RmNbodyErrorDetail) -> i32 {
            let names = [$(stringify!($arg)),+];
            // SAFETY: the C caller keeps the contract of this function.
            let r = unsafe { single_u([$($arg),+], names, out, |m| {
                let [$($arg),+] = m;
                $core($($arg),+)
            }) };
            finish(r, detail)
        }
    };
}

macro_rules! export_p {
    ($name:ident, $t:ty, $core:path, $n:expr, [$($arg:ident),+]) => {
        /// Lower-level form: all inputs in arrays, `corr` is `n x n` row-major or null; `out_grad`
        /// (outputs x inputs, row-major) may be null.
        ///
        /// # Safety
        /// The arrays have the sizes of the function; the output pointers are null or valid.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(values: *const $t, std_devs: *const $t, corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmNbodyErrorDetail) -> i32 {
            let names = [$(stringify!($arg)),+];
            // SAFETY: the C caller keeps the contract of this function.
            let r = unsafe { single_p::<$t, $n>((values, std_devs, corr), names,
                (out_value, out_std_dev, out_note, out_grad), $core) };
            finish(r, detail)
        }
    };
}

macro_rules! export_pair {
    ($u:ident, $uf:ident, $p:ident, $pf:ident, $cu:path, $cp:path, $n:expr, [$($arg:ident),+]) => {
        export_u!($u, f64, $cu, [$($arg),+]);
        export_u!($uf, f32, $cu, [$($arg),+]);
        export_p!($p, f64, $cp, $n, [$($arg),+]);
        export_p!($pf, f32, $cp, $n, [$($arg),+]);
    };
}

export_pair!(
    rm_nbody_hill_radius_u,
    rm_nbody_hill_radius_f32_u,
    rm_nbody_hill_radius_propagate,
    rm_nbody_hill_radius_f32_propagate,
    timescales::hill_radius_u,
    timescales::hill_radius_propagate,
    4,
    [a, e, mu_body, mu_central]
);
export_pair!(
    rm_nbody_changeover_weight_u,
    rm_nbody_changeover_weight_f32_u,
    rm_nbody_changeover_weight_propagate,
    rm_nbody_changeover_weight_f32_propagate,
    encounter::changeover_weight_u,
    encounter::changeover_weight_propagate,
    2,
    [r, r_crit]
);
export_pair!(
    rm_nbody_changeover_weight_derivative_u,
    rm_nbody_changeover_weight_derivative_f32_u,
    rm_nbody_changeover_weight_derivative_propagate,
    rm_nbody_changeover_weight_derivative_f32_propagate,
    encounter::changeover_weight_derivative_u,
    encounter::changeover_weight_derivative_propagate,
    2,
    [r, r_crit]
);
export_pair!(
    rm_nbody_mutual_hill_radius_u,
    rm_nbody_mutual_hill_radius_f32_u,
    rm_nbody_mutual_hill_radius_propagate,
    rm_nbody_mutual_hill_radius_f32_propagate,
    encounter::mutual_hill_radius_u,
    encounter::mutual_hill_radius_propagate,
    5,
    [a1, a2, mu1, mu2, mu_central]
);

macro_rules! export_henon {
    ($u:ident, $p:ident, $t:ty) => {
        /// Uncertain form of `henon_units_hm86`: one output for each unit.
        ///
        /// # Safety
        /// `out` is null or valid for one struct; `detail` is null or a writable struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u(
            total_mass: RmMeasuredOf<$t>,
            virial_radius: RmMeasuredOf<$t>,
            g: RmMeasuredOf<$t>,
            out: *mut RmNbodyUnitSystemOutOf<$t>,
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            finish(
                // SAFETY: the C caller keeps the contract of this function.
                unsafe { henon_u_impl(total_mass, virial_radius, g, out) },
                detail,
            )
        }
        /// Lower-level form of `henon_units_hm86`: three outputs (length, mass, time).
        ///
        /// # Safety
        /// The arrays have 3 (`corr`: 9) values; output arrays have 3 slots (`out_grad`: 9).
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(
            values: *const $t,
            std_devs: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmNbodyErrorDetail,
        ) -> i32 {
            finish(
                // SAFETY: the C caller keeps the contract of this function.
                unsafe {
                    henon_p_impl::<$t>(
                        values,
                        std_devs,
                        corr,
                        (out_value, out_std_dev, out_note, out_grad),
                    )
                },
                detail,
            )
        }
    };
}
export_henon!(
    rm_nbody_henon_units_hm86_u,
    rm_nbody_henon_units_hm86_propagate,
    f64
);
export_henon!(
    rm_nbody_henon_units_hm86_f32_u,
    rm_nbody_henon_units_hm86_f32_propagate,
    f32
);
