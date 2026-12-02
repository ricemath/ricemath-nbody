//! Replays every case of `tests/fixtures/cases.tsv` and `cases_f32.tsv` through the exported
//! C functions and compares them with the core: same bits, same error code, same error detail.
//! The oracle columns are not used here: the core tests check them against the oracle.

use std::io::Write;

use ricemath_nbody::{
    Error, Float, accelerations, angular_momentum, center_of_mass, closest_pair, energy,
    from_jacobi, hill_radius, leapfrog_dkd, leapfrog_kdk, linear_closest_approach,
    min_crossing_time, min_free_fall_time, momentum, to_center_of_mass_frame, to_jacobi,
    triple_jump6, triple_jump8, virial_ratio, yoshida4,
};
use ricemath_nbody_capi::{RmNbodyErrorDetail, error_code, fault_of, *};

const FILES: [(&str, &str); 2] = [
    ("cases.tsv", include_str!("../../tests/fixtures/cases.tsv")),
    (
        "cases_f32.tsv",
        include_str!("../../tests/fixtures/cases_f32.tsv"),
    ),
];
const SYSTEMS: &str = include_str!("../../tests/fixtures/systems.tsv");
const COLUMNS: &str = "function\tcase\targs\tsystem\tindex\terror\to\tscale\tk\tx";

/// One case: the consecutive rows of one function and case name.
struct Case {
    function: String,
    label: String,
    args: Vec<f64>,
    error: String,
    bodies: Vec<[f64; 7]>,
}

fn num(field: &str) -> Result<f64, String> {
    field
        .parse()
        .map_err(|e| format!("bad number {field:?}: {e}"))
}

type System = (String, Vec<[f64; 7]>);
type Run = fn(&Case) -> Option<Vec<String>>;

fn systems() -> Result<Vec<System>, String> {
    let mut out = Vec::new();
    for line in SYSTEMS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, _, values, ..] = f.as_slice() else {
            return Err(format!("systems.tsv: bad line {line:?}"));
        };
        let mut nums = Vec::new();
        for v in values.split(',').filter(|v| *v != "-") {
            nums.push(num(v)?);
        }
        let bodies = nums
            .chunks_exact(7)
            .map(|c| c.try_into().unwrap_or([0.0; 7]))
            .collect();
        out.push(((*name).to_string(), bodies));
    }
    Ok(out)
}

/// Reads the cases of a file and the number of its rows.
fn read(name: &str, text: &str) -> Result<(Vec<Case>, usize), String> {
    let systems = systems()?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    if lines.next() != Some(COLUMNS) {
        return Err(format!("{name}: bad column line"));
    }
    let (mut cases, mut rows): (Vec<Case>, usize) = (Vec::new(), 0);
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let [function, label, args, system, _, error, ..] = f.as_slice() else {
            return Err(format!("{name}: bad row {line:?}"));
        };
        rows += 1;
        if cases
            .last()
            .is_some_and(|c| c.function == *function && c.label == *label)
        {
            continue;
        }
        let mut parsed = Vec::new();
        for a in args.split(',').filter(|a| *a != "-") {
            parsed.push(num(a)?);
        }
        let bodies = if *system == "-" {
            Vec::new()
        } else {
            let found = systems.iter().find(|(n, _)| n == system);
            found
                .ok_or_else(|| format!("{name}: no system {system}"))?
                .1
                .clone()
        };
        cases.push(Case {
            function: (*function).to_string(),
            label: (*label).to_string(),
            args: parsed,
            error: (*error).to_string(),
            bodies,
        });
    }
    Ok((cases, rows))
}

impl Case {
    fn mu<T: Float>(&self) -> Vec<T> {
        self.bodies
            .iter()
            .map(|b| T::from_f64(b.first().copied().unwrap_or(0.0)))
            .collect()
    }
    fn vectors<T: Float>(&self, at: usize, short: &str) -> Vec<[T; 3]> {
        let keep = self.bodies.len() - usize::from(self.label == short && !self.bodies.is_empty());
        let part = |b: &[f64; 7]| {
            let mut v = [T::ZERO; 3];
            for (x, y) in v.iter_mut().zip(b.iter().skip(at)) {
                *x = T::from_f64(*y);
            }
            v
        };
        self.bodies.iter().take(keep).map(part).collect()
    }
    fn pos<T: Float>(&self) -> Vec<[T; 3]> {
        self.vectors(1, "short_pos")
    }
    fn vel<T: Float>(&self) -> Vec<[T; 3]> {
        self.vectors(4, "short_vel")
    }
    /// An output array of the marker; one entry too few for `short_acc` and `short_out`.
    fn work<T: Float>(&self, bodies: usize) -> Vec<[T; 3]> {
        let short = self.label == "short_acc" || self.label == "short_out";
        vec![[mark(); 3]; bodies - usize::from(short && bodies > 0)]
    }
    fn arg<T: Float>(&self, i: usize) -> T {
        T::from_f64(self.args.get(i).copied().unwrap_or(f64::NAN))
    }
    fn vec3<T: Float>(&self, i: usize) -> [T; 3] {
        [self.arg(i), self.arg(i + 1), self.arg(i + 2)]
    }
    fn steps(&self, i: usize) -> u32 {
        format!("{}", self.args.get(i).copied().unwrap_or(0.0))
            .parse()
            .unwrap_or(0)
    }
}

fn mark<T: Float>() -> T {
    T::from_f64(-123.0)
}

fn index<T: Float>(i: usize) -> T {
    T::from(u16::try_from(i).unwrap_or(u16::MAX))
}

fn bits<T: Float>(parts: &[Vec<T>]) -> Vec<u64> {
    parts
        .iter()
        .flatten()
        .map(|x| x.to_f64().to_bits())
        .collect()
}

fn flat<T: Float>(a: &[[T; 3]]) -> Vec<T> {
    a.concat()
}

fn take<X>(r: Result<X, Error>, put: impl FnOnce(X)) -> Option<Error> {
    match r {
        Ok(x) => {
            put(x);
            None
        }
        Err(e) => Some(e),
    }
}

/// A detail struct filled with one value, so that a call that does not write it is seen.
fn filled(byte: u8, word: u32) -> RmNbodyErrorDetail {
    let text = i8::from_ne_bytes([byte]);
    RmNbodyErrorDetail {
        code: i32::try_from(word).unwrap_or(0),
        set: word,
        expected: u64::from(word),
        found: u64::from(word),
        index: u64::from(word),
        expected_value: f64::from(word),
        found_value: f64::from(word),
        field: [text; 32],
        reason: [text; 128],
    }
}

fn same_detail(a: &RmNbodyErrorDetail, b: &RmNbodyErrorDetail) -> bool {
    (a.code, a.set, a.expected, a.found, a.index) == (b.code, b.set, b.expected, b.found, b.index)
        && a.expected_value.to_bits() == b.expected_value.to_bits()
        && a.found_value.to_bits() == b.found_value.to_bits()
        && a.field == b.field
        && a.reason == b.reason
}

/// Runs the core (`None`) or the C function (`Some(detail)`, maybe null) on fresh copies of
/// the inputs; gives the core error, the C code and the bits of the outputs and arrays.
type Go<'a> = &'a dyn Fn(Option<*mut RmNbodyErrorDetail>) -> (Option<Error>, i32, Vec<u64>);

/// Compares the core with the C function: bits, code, detail, the call with a null detail and
/// the column `error` of the case.
fn check(error_column: &str, names: &[&str], go: Go<'_>) -> Vec<String> {
    let mut bad = Vec::new();
    let (core_error, _, want) = go(None);
    let mut detail = filled(1, 7);
    let (_, code, snapshot) = go(Some(&raw mut detail));
    if snapshot != want {
        bad.push("outputs or arrays differ in bits".to_string());
    }
    let expected = if let Some(e) = &core_error {
        if !same_detail(&detail, &fault_of(e, names).detail()) {
            bad.push(format!("detail differs for {e:?}"));
        }
        if go(Some(core::ptr::null_mut())).1 != code {
            bad.push("code differs with null detail".to_string());
        }
        error_code(e, names)
    } else {
        if !same_detail(&detail, &filled(0, 0)) {
            bad.push("detail not zero after success".to_string());
        }
        0
    };
    let from_column = match error_column.split_once(':') {
        None if error_column == "-" => 0,
        None if error_column == "NoValue" => 2,
        Some(("InvalidInput", arg)) => names
            .iter()
            .position(|n| *n == arg)
            .and_then(|k| i32::try_from(k).ok())
            .map_or(-1, |k| 1 + 256 * (k + 1)),
        _ => -1,
    };
    if code != expected || code != from_column {
        bad.push(format!(
            "code {code}, core {expected}, column {error_column} gives {from_column}"
        ));
    }
    bad
}

/// One case through the core and the C function (one closure runs either, on fresh copies of
/// the inputs): the argument shapes.
macro_rules! shape {
    (acc, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "softening", "acc", "acc_len"];
        let (mu, pos, s) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.arg::<$t>(0));
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut a = $c.work::<$t>(mu.len());
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &pos, s, &mut a), |_| ()), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), s, a.as_mut_ptr(), a.len(), d) }),
            };
            (e, code, bits(&[flat(&a)]))
        };
        check(&$c.error, N, &go)
    }};
    (scalar, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "softening", "out"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let s = $c.arg::<$t>(0);
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = mark::<$t>();
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &pos, &vel, s), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), s, &raw mut o, d) }),
            };
            (e, code, bits(&[vec![o]]))
        };
        check(&$c.error, N, &go)
    }};
    (momentum, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "vel", "vel_len", "out"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = [mark::<$t>(); 3];
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &vel), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), vel.as_ptr(), vel.len(), &raw mut o, d) }),
            };
            (e, code, bits(&[o.to_vec()]))
        };
        check(&$c.error, N, &go)
    }};
    (angular, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = [mark::<$t>(); 3];
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &pos, &vel), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), &raw mut o, d) }),
            };
            (e, code, bits(&[o.to_vec()]))
        };
        check(&$c.error, N, &go)
    }};
    (com, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out_pos", "out_vel"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = [[mark::<$t>(); 3]; 2];
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &pos, &vel), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), &raw mut o[0], &raw mut o[1], d) }),
            };
            (e, code, bits(&[flat(&o)]))
        };
        check(&$c.error, N, &go)
    }};
    (frame, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let (mut p, mut v) = (pos.clone(), vel.clone());
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &mut p, &mut v), |()| ()), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), p.as_mut_ptr(), p.len(), v.as_mut_ptr(), v.len(), d) }),
            };
            (e, code, bits(&[flat(&p), flat(&v)]))
        };
        check(&$c.error, N, &go)
    }};
    (fall, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "out"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = mark::<$t>();
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &pos), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), &raw mut o, d) }),
            };
            (e, code, bits(&[vec![o]]))
        };
        check(&$c.error, N, &go)
    }};
    (crossing, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["pos", "pos_len", "vel", "vel_len", "out"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = mark::<$t>();
            let (e, code) = match d {
                None => (take($core::<$t>(&pos, &vel), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), &raw mut o, d) }),
            };
            (e, code, bits(&[vec![o]]))
        };
        check(&$c.error, N, &go)
    }};
    (hill, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["a", "e", "mu_body", "mu_central", "out"];
        let (a, e) = ($c.arg::<$t>(0), $c.arg::<$t>(1));
        let (mb, mc) = ($c.arg::<$t>(2), $c.arg::<$t>(3));
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = mark::<$t>();
            let (e, code) = match d {
                None => (take($core::<$t>(a, e, mb, mc), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(a, e, mb, mc, &raw mut o, d) }),
            };
            (e, code, bits(&[vec![o]]))
        };
        check(&$c.error, N, &go)
    }};
    (integrator, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "acc", "acc_len", "softening", "dt", "steps"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let (s, dt, n) = ($c.arg::<$t>(0), $c.arg::<$t>(1), $c.steps(2));
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let (mut p, mut v, mut a) = (pos.clone(), vel.clone(), $c.work::<$t>(mu.len()));
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &mut p, &mut v, &mut a, s, dt, n), |()| ()), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), p.as_mut_ptr(), p.len(), v.as_mut_ptr(), v.len(), a.as_mut_ptr(), a.len(), s, dt, n, d) }),
            };
            (e, code, bits(&[flat(&p), flat(&v), flat(&a)]))
        };
        check(&$c.error, N, &go)
    }};
    (jacobi, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out_pos", "out_pos_len", "out_vel", "out_vel_len"];
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let (mut p, mut v) = ($c.work::<$t>(mu.len()), vec![[mark::<$t>(); 3]; mu.len()]);
            let (e, code) = match d {
                None => (take($core::<$t>(&mu, &pos, &vel, &mut p, &mut v), |()| ()), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), p.as_mut_ptr(), p.len(), v.as_mut_ptr(), v.len(), d) }),
            };
            (e, code, bits(&[flat(&p), flat(&v)]))
        };
        check(&$c.error, N, &go)
    }};
    (pair, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["pos", "pos_len", "out_i", "out_j", "out_distance"];
        let pos = $c.pos::<$t>();
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let (mut i, mut j, mut o) = (123_usize, 123_usize, mark::<$t>());
            let (e, code) = match d {
                None => (take($core::<$t>(&pos), |x| (i, j, o) = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(pos.as_ptr(), pos.len(), &raw mut i, &raw mut j, &raw mut o, d) }),
            };
            (e, code, bits(&[vec![index::<$t>(i), index::<$t>(j), o]]))
        };
        check(&$c.error, N, &go)
    }};
    (linear, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        const N: &[&str] = &["r1", "v1", "r2", "v2", "dt", "out"];
        let (r1, v1, r2, v2) = ($c.vec3::<$t>(0), $c.vec3::<$t>(3), $c.vec3::<$t>(6), $c.vec3::<$t>(9));
        let dt = $c.arg::<$t>(12);
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let mut o = [mark::<$t>(); 2];
            let (e, code) = match d {
                None => (take($core::<$t>(r1, v1, r2, v2, dt), |x| o = x), 0),
                // SAFETY: valid arrays or outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf(&raw const r1, &raw const v1, &raw const r2, &raw const v2, dt, &raw mut o, d) }),
            };
            (e, code, bits(&[o.to_vec()]))
        };
        check(&$c.error, N, &go)
    }};
}

/// The 19 functions: name, argument shape, core function, C function of f64 and of f32.
macro_rules! table {
    ($($name:literal => $shape:ident, $core:ident, $c64:ident, $c32:ident;)*) => {
        const FUNCTIONS: &[&str] = &[$($name),*];
        fn run_f64(c: &Case) -> Option<Vec<String>> {
            match c.function.as_str() { $($name => Some(shape!($shape, f64, c, $core, $c64)),)* _ => None }
        }
        fn run_f32(c: &Case) -> Option<Vec<String>> {
            match c.function.as_str() { $($name => Some(shape!($shape, f32, c, $core, $c32)),)* _ => None }
        }
    };
}

table! {
    "accelerations" => acc, accelerations, rm_nbody_accelerations, rm_nbody_accelerations_f32;
    "energy" => scalar, energy, rm_nbody_energy, rm_nbody_energy_f32;
    "momentum" => momentum, momentum, rm_nbody_momentum, rm_nbody_momentum_f32;
    "angular_momentum" => angular, angular_momentum, rm_nbody_angular_momentum, rm_nbody_angular_momentum_f32;
    "center_of_mass" => com, center_of_mass, rm_nbody_center_of_mass, rm_nbody_center_of_mass_f32;
    "to_center_of_mass_frame" => frame, to_center_of_mass_frame, rm_nbody_to_center_of_mass_frame, rm_nbody_to_center_of_mass_frame_f32;
    "leapfrog_kdk" => integrator, leapfrog_kdk, rm_nbody_leapfrog_kdk, rm_nbody_leapfrog_kdk_f32;
    "leapfrog_dkd" => integrator, leapfrog_dkd, rm_nbody_leapfrog_dkd, rm_nbody_leapfrog_dkd_f32;
    "yoshida4" => integrator, yoshida4, rm_nbody_yoshida4, rm_nbody_yoshida4_f32;
    "triple_jump6" => integrator, triple_jump6, rm_nbody_triple_jump6, rm_nbody_triple_jump6_f32;
    "triple_jump8" => integrator, triple_jump8, rm_nbody_triple_jump8, rm_nbody_triple_jump8_f32;
    "to_jacobi" => jacobi, to_jacobi, rm_nbody_to_jacobi, rm_nbody_to_jacobi_f32;
    "from_jacobi" => jacobi, from_jacobi, rm_nbody_from_jacobi, rm_nbody_from_jacobi_f32;
    "closest_pair" => pair, closest_pair, rm_nbody_closest_pair, rm_nbody_closest_pair_f32;
    "linear_closest_approach" => linear, linear_closest_approach, rm_nbody_linear_closest_approach, rm_nbody_linear_closest_approach_f32;
    "min_free_fall_time" => fall, min_free_fall_time, rm_nbody_min_free_fall_time, rm_nbody_min_free_fall_time_f32;
    "min_crossing_time" => crossing, min_crossing_time, rm_nbody_min_crossing_time, rm_nbody_min_crossing_time_f32;
    "hill_radius" => hill, hill_radius, rm_nbody_hill_radius, rm_nbody_hill_radius_f32;
    "virial_ratio" => scalar, virial_ratio, rm_nbody_virial_ratio, rm_nbody_virial_ratio_f32;
}

/// Per function: cases and error cases (the same in both files).
const COUNTS: [(&str, usize, usize); 19] = [
    ("accelerations", 21, 9),
    ("energy", 22, 10),
    ("momentum", 12, 4),
    ("angular_momentum", 14, 6),
    ("center_of_mass", 14, 7),
    ("to_center_of_mass_frame", 14, 7),
    ("leapfrog_kdk", 24, 12),
    ("leapfrog_dkd", 24, 12),
    ("yoshida4", 24, 12),
    ("triple_jump6", 24, 12),
    ("triple_jump8", 24, 12),
    ("to_jacobi", 15, 8),
    ("from_jacobi", 15, 8),
    ("closest_pair", 10, 3),
    ("linear_closest_approach", 15, 6),
    ("min_free_fall_time", 15, 6),
    ("min_crossing_time", 15, 8),
    ("hill_radius", 14, 7),
    ("virial_ratio", 29, 12),
];

/// Given every case of both fixture files, when the C function and the core function run on
/// the same inputs, then bits, codes and error details are equal.
#[test]
fn replay_through_c() -> Result<(), String> {
    let mut diffs: Vec<String> = Vec::new();
    let mut err = std::io::stderr();
    let runs: [Run; 2] = [run_f64, run_f32];
    for ((name, text), run) in FILES.into_iter().zip(runs) {
        let (cases, rows) = read(name, text)?;
        let errors = cases.iter().filter(|c| c.error != "-").count();
        let mut counts: Vec<(&str, usize, usize)> = FUNCTIONS.iter().map(|f| (*f, 0, 0)).collect();
        for c in &cases {
            for bad in run(c).ok_or_else(|| format!("{name}: unknown function {}", c.function))? {
                diffs.push(format!("{name} {} {}: {bad}", c.function, c.label));
            }
            if let Some(n) = counts.iter_mut().find(|n| n.0 == c.function) {
                n.1 += 1;
                n.2 += usize::from(c.error != "-");
            }
        }
        writeln!(
            err,
            "{name}: {rows} rows, {} cases, {errors} error cases",
            cases.len()
        )
        .map_err(|e| e.to_string())?;
        if (rows, cases.len(), errors) != (1638, 345, 161) {
            diffs.push(format!(
                "{name}: counts {rows} rows, {} cases, {errors} errors",
                cases.len()
            ));
        }
        if counts != COUNTS {
            diffs.push(format!("{name}: counts per function {counts:?}"));
        }
    }
    if diffs.is_empty() {
        return Ok(());
    }
    let shown: Vec<&str> = diffs.iter().take(20).map(String::as_str).collect();
    Err(format!(
        "{} differences:\n{}",
        diffs.len(),
        shown.join("\n")
    ))
}
