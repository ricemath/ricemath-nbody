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

const F64: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32: &str = include_str!("../../tests/fixtures/cases_f32.tsv");
const SYSTEMS: &str = include_str!("../../tests/fixtures/systems.tsv");
const COLUMNS: &str = "function\tcase\targs\tsystem\tindex\terror\to\tscale\tk\tx";

/// One case: the consecutive rows of one function and case name.
#[derive(Clone)]
struct Case {
    probe: Probe,
    runner: Run,
    function: String,
    label: String,
    args: Vec<f64>,
    error: String,
    bodies: Vec<[f64; 7]>,
}

fn num(field: &str) -> Result<f64, String> {
    field.parse().map_err(|_| format!("bad number {field:?}"))
}

type Run = fn(&Case) -> Option<Vec<String>>;

/// The bodies of a named system of `systems.tsv`: `mu, x, y, z, vx, vy, vz` for each.
fn bodies(name: &str) -> Result<Vec<[f64; 7]>, String> {
    let find = |l: &&str| l.split('\t').next() == Some(name);
    let line = SYSTEMS.lines().filter(|l| !l.starts_with('#')).find(find);
    let values = line.and_then(|l| l.split('\t').nth(2));
    let mut nums = Vec::new();
    for v in values
        .ok_or_else(|| format!("no system {name}"))?
        .split(',')
    {
        nums.push(if v == "-" { continue } else { num(v)? });
    }
    Ok(nums
        .chunks_exact(7)
        .map(|c| c.try_into().unwrap_or([0.0; 7]))
        .collect())
}

/// Reads the cases of a file and the number of its rows.
fn read(name: &str, text: &str) -> Result<(Vec<Case>, usize), String> {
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
            bodies(system)?
        };
        cases.push(Case {
            probe: Probe::Replay,
            runner: run_f64,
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
        self.sized(
            "mu",
            self.bodies
                .iter()
                .map(|b| T::from_f64(b.first().copied().unwrap_or(0.0)))
                .collect(),
        )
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
        self.sized(
            if at == 1 { "pos" } else { "vel" },
            self.bodies.iter().take(keep).map(part).collect(),
        )
    }
    fn pos<T: Float>(&self) -> Vec<[T; 3]> {
        self.vectors(1, "short_pos")
    }
    fn vel<T: Float>(&self) -> Vec<[T; 3]> {
        self.vectors(4, "short_vel")
    }
    /// An output array of the marker; one entry too few for `short_acc` and `short_out`.
    fn work<T: Float>(&self, bodies: usize, name: &str) -> Vec<[T; 3]> {
        let short = self.label == "short_acc" || self.label == "short_out";
        self.sized(
            name,
            vec![[mark(); 3]; bodies - usize::from(short && bodies > 0)],
        )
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
        .concat()
        .iter()
        .map(|x| x.to_f64().to_bits())
        .collect()
}

fn flat<T: Float>(a: &[[T; 3]]) -> Vec<T> {
    a.concat()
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

/// Runs the core (`None`) or the C function (`Some(detail)`): error, C code, bits of the data.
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
        if detail != fault_of(e, names).detail() {
            bad.push(format!("detail differs for {e:?}"));
        }
        if go(Some(core::ptr::null_mut())).1 != code {
            bad.push("code differs with null detail".to_string());
        }
        error_code(e, names)
    } else {
        if detail != filled(0, 0) {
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

/// Runs the core and the C function on fresh copies `$v` of the data, then checks them.
#[rustfmt::skip]
macro_rules! go {
    ($c:expr, $names:expr, [$($v:ident),*] = $init:expr, $core:expr, $put:expr, $cf:ident($($a:expr),*), [$($snap:expr),*]) => {{
        if matches!($c.probe, Probe::Survey) {
            input_checks($c, $names)
        } else {
        let go = |d: Option<*mut RmNbodyErrorDetail>| {
            let ($(mut $v,)*) = $init;
            let mut storage = [0_u64; 32];
            let mut args = $names.iter();
            let (e, code) = match d {
                None if matches!($c.probe, Probe::Null(..) | Probe::Overlap(..)) => (None, 0),
                None => ($core.map($put).err(), 0),
                // SAFETY: valid arrays and outputs of the stated lengths; `d` is a valid struct or null.
                Some(d) => (None, unsafe { $cf($(Argument::alter($a, args.next().copied().unwrap_or(""), &$c.probe, storage.as_mut_ptr()),)* d) }),
            };
            let mut snapshot = bits(&[$($snap),*]);
            snapshot.extend(storage);
            (e, code, snapshot)
        };
        match $c.probe {
            Probe::Replay => check(&$c.error, $names, &go),
            _ => check_probe(&$c.probe, $names, &go),
        }
        }
    }};
}

/// One case through the core and the C function: the argument shapes.
#[rustfmt::skip]
macro_rules! shape {
    (acc, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let s = $c.arg::<$t>(0);
        let (mu, pos) = ($c.mu::<$t>(), $c.pos::<$t>());
        go!($c, &["mu", "mu_len", "pos", "pos_len", "softening", "acc", "acc_len"], [a] = ($c.work::<$t>($c.bodies.len(), "acc"),), $core::<$t>(&mu, &pos, s, &mut a), |_| (),
            $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), s, a.as_mut_ptr(), a.len()), [mu.clone(), flat(&pos), flat(&a)])
    }};
    (scalar, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let s = $c.arg::<$t>(0);
        go!($c, &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "softening", "out"], [o] = (mark::<$t>(),), $core::<$t>(&mu, &pos, &vel, s), |x| o = x,
            $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), s, &raw mut o), [mu.clone(), flat(&pos), flat(&vel), vec![o]])
    }};
    (momentum, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, vel) = ($c.mu::<$t>(), $c.vel::<$t>());
        go!($c, &["mu", "mu_len", "vel", "vel_len", "out"], [o] = ([mark::<$t>(); 3],), $core::<$t>(&mu, &vel), |x| o = x,
            $cf(mu.as_ptr(), mu.len(), vel.as_ptr(), vel.len(), &raw mut o), [mu.clone(), flat(&vel), o.to_vec()])
    }};
    (angular, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        go!($c, &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"], [o] = ([mark::<$t>(); 3],), $core::<$t>(&mu, &pos, &vel), |x| o = x,
            $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), &raw mut o), [mu.clone(), flat(&pos), flat(&vel), o.to_vec()])
    }};
    (com, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        go!($c, &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out_pos", "out_vel"], [o] = ([[mark::<$t>(); 3]; 2],), $core::<$t>(&mu, &pos, &vel), |x| o = x,
            $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), &raw mut o[0], &raw mut o[1]), [mu.clone(), flat(&pos), flat(&vel), flat(&o)])
    }};
    (frame, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        go!($c, &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len"], [p, v] = (pos.clone(), vel.clone()), $core::<$t>(&mu, &mut p, &mut v), |()| (),
            $cf(mu.as_ptr(), mu.len(), p.as_mut_ptr(), p.len(), v.as_mut_ptr(), v.len()), [mu.clone(), flat(&p), flat(&v)])
    }};
    (fall, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos) = ($c.mu::<$t>(), $c.pos::<$t>());
        go!($c, &["mu", "mu_len", "pos", "pos_len", "out"], [o] = (mark::<$t>(),), $core::<$t>(&mu, &pos), |x| o = x,
            $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), &raw mut o), [mu.clone(), flat(&pos), vec![o]])
    }};
    (crossing, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (pos, vel) = ($c.pos::<$t>(), $c.vel::<$t>());
        go!($c, &["pos", "pos_len", "vel", "vel_len", "out"], [o] = (mark::<$t>(),), $core::<$t>(&pos, &vel), |x| o = x,
            $cf(pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), &raw mut o), [flat(&pos), flat(&vel), vec![o]])
    }};
    (hill, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (a, e) = ($c.arg::<$t>(0), $c.arg::<$t>(1));
        let (mb, mc) = ($c.arg::<$t>(2), $c.arg::<$t>(3));
        go!($c, &["a", "e", "mu_body", "mu_central", "out"], [o] = (mark::<$t>(),), $core::<$t>(a, e, mb, mc), |x| o = x,
            $cf(a, e, mb, mc, &raw mut o), [vec![o]])
    }};
    (integrator, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        let (s, dt, n) = ($c.arg::<$t>(0), $c.arg::<$t>(1), $c.steps(2));
        go!($c, &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "acc", "acc_len", "softening", "dt", "steps"], [p, v, a] = (pos.clone(), vel.clone(), $c.work::<$t>($c.bodies.len(), "acc")), $core::<$t>(&mu, &mut p, &mut v, &mut a, s, dt, n), |()| (),
            $cf(mu.as_ptr(), mu.len(), p.as_mut_ptr(), p.len(), v.as_mut_ptr(), v.len(), a.as_mut_ptr(), a.len(), s, dt, n), [mu.clone(), flat(&p), flat(&v), flat(&a)])
    }};
    (jacobi, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (mu, pos, vel) = ($c.mu::<$t>(), $c.pos::<$t>(), $c.vel::<$t>());
        go!($c, &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out_pos", "out_pos_len", "out_vel", "out_vel_len"], [p, v] = ($c.work::<$t>($c.bodies.len(), "out_pos"), $c.work::<$t>($c.bodies.len(), "out_vel")), $core::<$t>(&mu, &pos, &vel, &mut p, &mut v), |()| (),
            $cf(mu.as_ptr(), mu.len(), pos.as_ptr(), pos.len(), vel.as_ptr(), vel.len(), p.as_mut_ptr(), p.len(), v.as_mut_ptr(), v.len()), [mu.clone(), flat(&pos), flat(&vel), flat(&p), flat(&v)])
    }};
    (pair, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let pos = $c.pos::<$t>();
        go!($c, &["pos", "pos_len", "out_i", "out_j", "out_distance"], [i, j, o] = (123_usize, 123_usize, mark::<$t>()), $core::<$t>(&pos), |x| (i, j, o) = x,
            $cf(pos.as_ptr(), pos.len(), &raw mut i, &raw mut j, &raw mut o), [flat(&pos), vec![index::<$t>(i), index::<$t>(j), o]])
    }};
    (linear, $t:ty, $c:expr, $core:ident, $cf:ident) => {{
        let (r1, v1, r2, v2) = ($c.vec3::<$t>(0), $c.vec3::<$t>(3), $c.vec3::<$t>(6), $c.vec3::<$t>(9));
        let dt = $c.arg::<$t>(12);
        go!($c, &["r1", "v1", "r2", "v2", "dt", "out"], [o] = ([mark::<$t>(); 2],), $core::<$t>(r1, v1, r2, v2, dt), |x| o = x,
            $cf(&raw const r1, &raw const v1, &raw const r2, &raw const v2, dt, &raw mut o), [r1.to_vec(), v1.to_vec(), r2.to_vec(), v2.to_vec(), o.to_vec()])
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

/// Per function: name, cases and error cases (the same in both files).
const COUNTS: &str = "accelerations 21 9;energy 22 10;momentum 12 4;angular_momentum 14 6;\
    center_of_mass 14 7;to_center_of_mass_frame 14 7;leapfrog_kdk 24 12;leapfrog_dkd 24 12;\
    yoshida4 24 12;triple_jump6 24 12;triple_jump8 24 12;to_jacobi 15 8;from_jacobi 15 8;\
    closest_pair 10 3;linear_closest_approach 15 6;min_free_fall_time 15 6;\
    min_crossing_time 15 8;hill_radius 14 7;virial_ratio 29 12";

/// Given every fixture case, when C and core run on the same inputs, then they agree.
#[test]
fn replay_through_c() -> Result<(), String> {
    let mut diffs: Vec<String> = Vec::new();
    let mut err = std::io::stderr();
    let runs: [Run; 2] = [run_f64, run_f32];
    for ((name, text), run) in [("cases.tsv", F64), ("cases_f32.tsv", F32)]
        .into_iter()
        .zip(runs)
    {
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
        let listed: Vec<String> = counts
            .iter()
            .map(|(f, n, e)| format!("{f} {n} {e}"))
            .collect();
        if listed.join(";") != COUNTS {
            diffs.push(format!("{name}: counts per function {listed:?}"));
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

#[derive(Clone, Debug)]
enum Probe {
    Replay,
    Survey,
    Null(String, bool),
    Length(String, usize),
    Overlap(String, String, usize),
}

impl Case {
    fn sized<T: Clone>(&self, name: &str, mut values: Vec<T>) -> Vec<T> {
        if let Probe::Length(field, len) = &self.probe {
            if field == name {
                if let Some(first) = values.first().cloned() {
                    values.resize(*len, first);
                }
            }
        }
        values
    }
}

/// Alters C arguments only; the core receives independently resized safe slices.
trait Argument: Sized {
    fn alter(self, name: &str, probe: &Probe, storage: *mut u64) -> Self;
}
impl<T> Argument for *const T {
    fn alter(self, name: &str, probe: &Probe, storage: *mut u64) -> Self {
        match probe {
            Probe::Null(field, _) if field == name => core::ptr::null(),
            Probe::Overlap(a, b, offset) if a == name || b == name => {
                // The later argument is a vector array: advance by one body.
                storage
                    .cast::<u8>()
                    .wrapping_add(if b == name {
                        *offset * size_of::<T>()
                    } else {
                        0
                    })
                    .cast()
            }
            _ => self,
        }
    }
}
impl<T> Argument for *mut T {
    fn alter(self, name: &str, probe: &Probe, storage: *mut u64) -> Self {
        self.cast_const().alter(name, probe, storage).cast_mut()
    }
}
impl Argument for usize {
    fn alter(self, name: &str, probe: &Probe, _: *mut u64) -> Self {
        if let Probe::Null(field, true) = probe {
            if name.strip_suffix("_len") == Some(field.as_str()) {
                return 0;
            }
        }
        self
    }
}
macro_rules! unchanged_argument {
    ($($t:ty),*) => {$(impl Argument for $t {
        fn alter(self, _: &str, _: &Probe, _: *mut u64) -> Self { self }
    })*};
}
unchanged_argument!(f32, f64, u32);

fn check_probe(probe: &Probe, names: &[&str], go: Go<'_>) -> Vec<String> {
    let (e, _, before) = go(None);
    let mut detail = filled(3, 9);
    let (_, code, after) = go(Some(&raw mut detail));
    let (kind, field, reason) = match probe {
        Probe::Null(field, _) => (3, field.as_str(), "the pointer is null"),
        Probe::Overlap(_, field, _) => (
            1,
            field.as_str(),
            "the array overlaps another array argument",
        ),
        Probe::Length(..) => (0, "", ""),
        _ => return vec!["unexpected probe".to_string()],
    };
    let expected = if kind == 0 {
        e.as_ref()
            .map_or_else(|| filled(0, 0), |e| fault_of(e, names).detail())
    } else {
        let k = names.iter().position(|n| *n == field).unwrap_or(usize::MAX);
        let mut value = filled(0, 0);
        value.code = kind + 256 * (i32::try_from(k).unwrap_or(-1) + 1);
        for (out, byte) in value.field.iter_mut().zip(field.bytes()) {
            *out = i8::from_ne_bytes([byte]);
        }
        for (out, byte) in value.reason.iter_mut().zip(reason.bytes()) {
            *out = i8::from_ne_bytes([byte]);
        }
        value
    };
    assert_eq!(code, expected.code, "{probe:?}");
    assert_eq!(detail, expected, "{probe:?}");
    assert_eq!(
        rm_nbody_error_kind(code),
        if kind == 0 { code & 255 } else { kind }
    );
    assert_eq!(after, before, "arrays or output changed: {probe:?}");
    let (_, without, again) = go(Some(core::ptr::null_mut()));
    assert_eq!(without, code, "null detail: {probe:?}");
    assert_eq!(again, after, "null detail arrays: {probe:?}");
    Vec::new()
}

fn input_checks(c: &Case, names: &[&str]) -> Vec<String> {
    let mut probes = Vec::new();
    let pointers: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| {
            !n.ends_with("_len")
                && ![
                    "softening",
                    "dt",
                    "steps",
                    "a",
                    "e",
                    "mu_body",
                    "mu_central",
                ]
                .contains(n)
        })
        .collect();
    for name in &pointers {
        for zero in [false, true] {
            probes.push(Probe::Null((*name).to_string(), zero));
        }
        if names.contains(&format!("{name}_len").as_str()) {
            for len in [3, 5] {
                probes.push(Probe::Length((*name).to_string(), len));
            }
        }
    }
    let changed: &[&str] = match c.function.as_str() {
        "accelerations" => &["acc"],
        "to_center_of_mass_frame" => &["pos", "vel"],
        "leapfrog_kdk" | "leapfrog_dkd" | "yoshida4" | "triple_jump6" | "triple_jump8" => {
            &["pos", "vel", "acc"]
        }
        "to_jacobi" | "from_jacobi" => &["out_pos", "out_vel"],
        _ => &[],
    };
    for (i, a) in pointers.iter().enumerate() {
        for b in pointers.iter().skip(i + 1) {
            if changed.contains(a) || changed.contains(b) {
                for offset in [0, 1] {
                    probes.push(Probe::Overlap((*a).to_string(), (*b).to_string(), offset));
                }
            }
        }
    }
    let calls = probes.len() * 2;
    for probe in probes {
        let mut case = c.clone();
        case.probe = probe;
        let bad = (c.runner)(&case).unwrap_or_default();
        assert!(bad.is_empty(), "{}: {bad:?}", c.function);
    }
    vec![calls.to_string()]
}

/// Given planets, when each C pointer, length and mutable overlap is checked, then
/// codes, detail, arrays and output markers follow the C contract for both types.
#[test]
fn c_input_checks() -> Result<(), String> {
    let mut calls = 0;
    let runs: [Run; 2] = [run_f64, run_f32];
    for run in runs {
        for function in FUNCTIONS {
            let c = Case {
                probe: Probe::Survey,
                runner: run,
                function: (*function).to_string(),
                label: String::new(),
                args: vec![0.01, 0.001, 1.0, 1.0],
                error: "-".to_string(),
                bodies: bodies("planets")?,
            };
            assert_eq!(c.bodies.len(), 4);
            let count = run(&c)
                .and_then(|v| v.first().and_then(|n| n.parse::<usize>().ok()))
                .ok_or("missing count")?;
            calls += count;
        }
    }
    writeln!(std::io::stderr(), "C input checks: {calls} calls").map_err(|e| e.to_string())
}
