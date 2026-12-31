//! Plain API compatibility baseline, independent of the numerical accuracy oracles.
//!
//! Regenerate deliberately: `python3 -I tools/oracle/gen_plain_api.py`.
//! The generator captures `emit_plain_snapshot`; this test only reads files and emits stdout.
//! Existing pins must remain present and equal; additional public functions are permitted.

use core::error::Error;
use ricemath_nbody::{Float, units::henon_units_hm86, *};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

type Records = BTreeMap<String, String>;
type TestResult = Result<(), Box<dyn Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<String>()
}

fn rust_signatures(source: &str, module: &str, records: &mut Records) {
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim();
        let declaration = line.starts_with("pub fn ") || line.starts_with("pub const fn ");
        let trait_method = module == "float" && line.starts_with("fn ") && line.ends_with(';');
        if declaration || trait_method {
            let mut signature = line.to_owned();
            if declaration {
                while !signature.contains('{') {
                    let Some(next) = lines.next() else { break };
                    signature.push_str(next.trim());
                }
            }
            let signature = signature.split('{').next().unwrap_or(&signature).trim();
            if let Some((_, tail)) = signature.split_once("fn ") {
                let name: String = tail
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                let owner = if trait_method {
                    "Float::"
                } else if module == "units"
                    && ["to_physical", "from_physical"].contains(&name.as_str())
                {
                    "UnitSystem::"
                } else {
                    ""
                };
                records.insert(
                    format!("rust:{module}::{owner}{name}"),
                    normalized(signature),
                );
            }
        } else if line.starts_with("pub use ") {
            let mut declaration = line.to_owned();
            while !declaration.ends_with(';') {
                let Some(next) = lines.next() else { break };
                declaration.push_str(next.trim());
            }
            let declaration = normalized(&declaration);
            // Pin individual export paths so adding an export to a group is allowed.
            if let Some((prefix, names)) = declaration.split_once('{') {
                for name in names
                    .trim_end_matches("};")
                    .split(',')
                    .filter(|s| !s.is_empty())
                {
                    let export = format!("{prefix}{name};");
                    records.insert(format!("export:{module}:{export}"), export);
                }
            } else {
                records.insert(format!("export:{module}:{declaration}"), declaration);
            }
        }
    }
}

fn source_records(dir: &Path, records: &mut Records) -> TestResult {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            // Generated forms follow the signatures of their plain functions.
            if path
                .file_name()
                .is_some_and(|name| name != "simd" && name != "generated")
            {
                source_records(&path, records)?;
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let relative = path.strip_prefix(root().join("src"))?;
            let module = relative
                .with_extension("")
                .to_string_lossy()
                .replace('/', "::");
            rust_signatures(&fs::read_to_string(&path)?, &module, records);
        }
    }
    Ok(())
}

fn c_signatures(source: &str, records: &mut Records) {
    let mut declaration = String::new();
    for line in source.lines().map(str::trim) {
        if declaration.is_empty() && !(line.contains("rm_nbody_") && line.contains('(')) {
            continue;
        }
        if line.starts_with("/*") || line.starts_with('*') {
            continue;
        }
        declaration.push_str(line);
        if declaration.ends_with(';') {
            if let Some(start) = declaration.find("rm_nbody_") {
                let tail = declaration.get(start..).unwrap_or_default();
                let name = tail.split('(').next().unwrap_or_default().trim();
                records.insert(format!("c:{name}"), normalized(&declaration));
            }
            declaration.clear();
        }
    }
}

trait Bits: Float {
    fn bits(self) -> String;
}
impl Bits for f64 {
    fn bits(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn bits(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn numeric_records<T: Bits>(kind: &str, records: &mut Records) -> TestResult {
    for point in 1_u16..=3 {
        let x = T::from(point) / T::from(5);
        let two = T::TWO;
        let zero = T::ZERO;
        let one = T::ONE;
        let mu = [one, two];
        let pos = [[zero; 3], [two + x, x, zero]];
        let vel = [[zero; 3], [zero, x, x]];
        let [origin, position] = pos;
        let [rest, velocity] = vel;
        let results = [
            ("encounter::changeover_weight", changeover_weight(x, one)?),
            (
                "encounter::changeover_weight_derivative",
                changeover_weight_derivative(x, one)?,
            ),
            (
                "encounter::mutual_hill_radius",
                mutual_hill_radius(one + x, two, x, x / two, T::from(100))?,
            ),
            (
                "timescales::hill_radius",
                hill_radius(two, x, one + x, T::from(100))?,
            ),
            ("gravity::energy", energy(&mu, &pos, &vel, x)?),
            (
                "timescales::min_free_fall_time",
                min_free_fall_time(&mu, &pos)?,
            ),
            (
                "timescales::min_crossing_time",
                min_crossing_time(&pos, &vel)?,
            ),
            (
                "timescales::virial_ratio",
                virial_ratio(&mu, &pos, &vel, x)?,
            ),
            (
                "timescales::pair_semi_major_axis",
                pair_semi_major_axis(two, position, velocity)?,
            ),
            (
                "timescales::pair_eccentricity",
                pair_eccentricity(two, position, velocity)?,
            ),
            (
                "timescales::min_pair_period",
                min_pair_period(&mu, &pos, &vel)?,
            ),
            (
                "invariants::moment_of_inertia",
                moment_of_inertia(&mu, &pos)?,
            ),
            (
                "invariants::moment_of_inertia_rate",
                moment_of_inertia_rate(&mu, &pos, &vel)?,
            ),
            ("vector::dot", vector::dot(position, velocity)),
            ("vector::norm", vector::norm(position)),
            (
                "encounter::linear_collision_time",
                linear_collision_time(
                    origin,
                    rest,
                    position,
                    vector::scale(-one, position),
                    x,
                    two,
                )?
                .ok_or("expected collision")?,
            ),
        ];
        for (name, value) in results {
            records.insert(format!("bits:{name}:{kind}:{point}"), value.bits());
        }
    }
    Ok(())
}

fn float_records<T: Bits>(kind: &str, records: &mut Records) -> TestResult {
    for point in 1_u16..=3 {
        let x = T::from(point) / T::from(5);
        let two = T::TWO;
        let one = T::ONE;
        let unit = henon_units_hm86(two + x, one + x, two)?;
        let results = [
            ("units::henon_units_hm86.length", unit.length),
            ("units::henon_units_hm86.mass", unit.mass),
            ("units::henon_units_hm86.time", unit.time),
            ("float::Float::from_f64", T::from_f64(x.to_f64())),
            ("float::Float::abs", x.abs()),
            ("float::Float::min", x.min(two)),
            ("float::Float::max", x.max(two)),
            ("float::Float::copysign", x.copysign(-one)),
            ("float::Float::round", x.round()),
            ("float::Float::sqrt", x.sqrt()),
            ("float::Float::cbrt", x.cbrt()),
            ("float::Float::hypot", x.hypot(two)),
            ("float::Float::exp", x.exp()),
            ("float::Float::exp_m1", x.exp_m1()),
            ("float::Float::ln", x.ln()),
            ("float::Float::ln_1p", x.ln_1p()),
            ("float::Float::sin", x.sin()),
            ("float::Float::cos", x.cos()),
            ("float::Float::tan", x.tan()),
            ("float::Float::asin", x.asin()),
            ("float::Float::acos", x.acos()),
            ("float::Float::atan", x.atan()),
            ("float::Float::atan2", x.atan2(two)),
            ("float::Float::sinh", x.sinh()),
            ("float::Float::cosh", x.cosh()),
            ("float::Float::tanh", x.tanh()),
            ("float::Float::asinh", x.asinh()),
            ("float::Float::atanh", x.atanh()),
        ];
        for (name, value) in results {
            records.insert(format!("bits:{name}:{kind}:{point}"), value.bits());
        }
        records.insert(
            format!("bits:float::Float::to_f64:{kind}:{point}"),
            x.to_f64().bits(),
        );
    }
    Ok(())
}

fn current_records() -> Result<Records, Box<dyn Error>> {
    let mut records = Records::new();
    source_records(&root().join("src"), &mut records)?;
    c_signatures(
        &fs::read_to_string(root().join("capi/include/ricemath_nbody.h"))?,
        &mut records,
    );
    numeric_records::<f32>("f32", &mut records)?;
    numeric_records::<f64>("f64", &mut records)?;
    float_records::<f32>("f32", &mut records)?;
    float_records::<f64>("f64", &mut records)?;
    Ok(records)
}

fn read_pins(text: &str) -> Result<Records, Box<dyn Error>> {
    let mut records = Records::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let (key, value) = line.split_once('\t').ok_or("pin needs key and value")?;
        if records.insert(key.to_owned(), value.to_owned()).is_some() {
            return Err(format!("duplicate pin {key}").into());
        }
    }
    if records.is_empty() {
        return Err("empty plain API baseline".into());
    }
    Ok(records)
}

fn verify(pins: &Records, current: &Records) -> Result<(), String> {
    for (name, value) in pins {
        match current.get(name) {
            None => return Err(format!("missing plain function or result: {name}")),
            Some(found) if found != value => {
                return Err(format!(
                    "changed plain function or result: {name}: {value} -> {found}"
                ));
            }
            Some(_) => (),
        }
    }
    Ok(())
}

#[test]
fn pinned_signatures_and_result_bits() -> TestResult {
    // Given the baseline, when plain calls and source signatures are read, then existing pins match.
    let pins = read_pins(&fs::read_to_string(
        root().join("tests/data/plain_api.txt"),
    )?)?;
    verify(&pins, &current_records()?)?;
    Ok(())
}

#[test]
fn libm_version_is_exact() -> TestResult {
    // Given Cargo.toml, when the line of libm is read, then the version is exactly 0.2.16.
    let manifest = fs::read_to_string(root().join("Cargo.toml"))?;
    let line = manifest
        .lines()
        .find(|line| line.starts_with("libm"))
        .ok_or("no libm line")?;
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(!line.contains("force-soft-floats"), "{line}");
    Ok(())
}

#[test]
fn changes_and_removals_name_the_function_but_additions_pass() -> TestResult {
    // Given changed or missing signatures and bits, when checked, then each failure names its function.
    let baseline = current_records()?;
    for (key, _) in baseline
        .iter()
        .filter(|(key, _)| !key.starts_with("export:"))
    {
        let mut changed = baseline.clone();
        changed.insert(key.clone(), "changed".to_owned());
        assert!(verify(&baseline, &changed).is_err_and(|error| error.contains(key)));
        changed.remove(key);
        assert!(verify(&baseline, &changed).is_err_and(|error| error.contains(key)));
    }
    let mut extended = baseline.clone();
    extended.insert(
        "rust:new_function".to_owned(),
        "pubfnnew_function()".to_owned(),
    );
    assert!(verify(&baseline, &extended).is_ok());
    Ok(())
}

#[test]
fn uncertainty_table_covers_public_functions() -> TestResult {
    // Given the scope table, when compared with public declarations, then each has a decision and reason.
    let doc = fs::read_to_string(root().join("docs/uncertainty-scope.md"))?;
    let records = current_records()?;
    for key in records.keys().filter_map(|key| key.strip_prefix("rust:")) {
        let prefix = format!("| `{key}` |");
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(
            rows.len(),
            1,
            "scope decision missing or repeated for {key}"
        );
        for row in rows {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            assert!(
                cells
                    .get(2)
                    .is_some_and(|cell| ["In scope", "Not in scope"].contains(cell)),
                "no scope decision for {key}"
            );
            assert!(
                cells.get(3).is_some_and(|cell| !cell.is_empty()),
                "no reason or domain for {key}"
            );
        }
    }
    Ok(())
}

#[test]
fn signature_reader_ignores_documentation_and_keeps_exports() {
    let mut records = Records::new();
    rust_signatures(
        "//! pub fn fake() {}\n// pub fn also_fake() {}\npub fn real<T: Float>(\n x: T,\n) -> T { x }\npub use module::{real, added};",
        "sample",
        &mut records,
    );
    assert_eq!(
        records.get("rust:sample::real").map(String::as_str),
        Some("pubfnreal<T:Float>(x:T,)->T")
    );
    assert_eq!(records.len(), 3);
    c_signatures(
        "/* rm_nbody_fake() */\nint32_t rm_nbody_real(\n double x);",
        &mut records,
    );
    assert_eq!(
        records.get("c:rm_nbody_real").map(String::as_str),
        Some("int32_trm_nbody_real(doublex);")
    );
}

#[test]
#[ignore = "baseline emitter; only tools/oracle/gen_plain_api.py writes the data file"]
fn emit_plain_snapshot() -> TestResult {
    let mut out = io::stdout().lock();
    for (key, value) in current_records()? {
        writeln!(out, "PIN\t{key}\t{value}")?;
    }
    Ok(())
}
