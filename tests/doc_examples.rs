//! Executable README and guide examples, with checks that published bodies stay in sync.

// Given each README example, when compiled and run, then stdout matches its next block.
#[test]
fn readme_examples_print_the_published_results() -> Result<(), Box<dyn core::error::Error>> {
    let (source, expected) = readme_program()?;
    run_readme_program(&source, &expected)
}

fn readme_program() -> Result<(String, Vec<&'static str>), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;
    let readme = include_str!("../README.md");
    let mut source = String::new();
    let mut expected = Vec::new();
    for (index, section) in readme.split("```rust\n").skip(1).enumerate() {
        let (body, rest) = section.split_once("```").ok_or("unclosed Rust block")?;
        let output = rest
            .trim_start()
            .strip_prefix("```text\n")
            .and_then(|text| text.split_once("```"))
            .ok_or("each example needs a following output block")?
            .0;
        expected.push(output);
        writeln!(
            source,
            "fn example_{index}() -> Result<(), ricemath_nbody::Error> {{\n{body}"
        )?;
        if body.contains("fn main() -> Result") {
            source.push_str("main()?;\n");
        } else if body.contains("fn main()") {
            source.push_str("main();\n");
        }
        source.push_str("Ok(())\n}\n");
    }
    assert_eq!(expected.len(), 45, "two programs and 43 function examples");
    source.push_str("fn main() { match std::env::args().nth(1).unwrap().as_str() {\n");
    for index in 0..expected.len() {
        writeln!(source, "\"{index}\" => example_{index}().unwrap(),")?;
    }
    source.push_str("_ => panic!(\"unknown example\") } }\n");
    Ok((source, expected))
}

fn run_readme_program(source: &str, expected: &[&str]) -> Result<(), Box<dyn core::error::Error>> {
    let dir = std::env::temp_dir().join(format!("ricemath-readme-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let input = dir.join("examples.rs");
    let binary = dir.join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&input, source)?;
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "debug" || name == "release")
        })
        .ok_or("cannot find Cargo build directory")?;
    let mut libraries = Vec::new();
    collect_libraries(profile, &mut libraries)?;
    let library = libraries
        .iter()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("libricemath_nbody-"))
        })
        .ok_or("crate library is missing")?;
    let mut command = std::process::Command::new("rustc");
    command
        .arg("--edition=2024")
        .arg(&input)
        .arg("--extern")
        .arg(format!("ricemath_nbody={}", library.display()))
        .arg("-o")
        .arg(&binary);
    for library in &libraries {
        if let Some(parent) = library.parent() {
            command
                .arg("-L")
                .arg(format!("dependency={}", parent.display()));
        }
    }
    let compiled = command.output()?;
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    for (index, output) in expected.iter().enumerate() {
        let actual = std::process::Command::new(&binary)
            .arg(index.to_string())
            .output()?;
        assert!(
            actual.status.success(),
            "example {index}: {}",
            String::from_utf8_lossy(&actual.stderr)
        );
        assert_eq!(
            String::from_utf8(actual.stdout)?.trim_end(),
            output.trim_end(),
            "example {index}"
        );
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

fn collect_libraries(
    dir: &std::path::Path,
    libraries: &mut Vec<std::path::PathBuf>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            if entry.file_name() != "incremental" {
                collect_libraries(&path, libraries)?;
            }
        } else if path.extension().is_some_and(|ext| ext == "rlib") {
            libraries.push(path);
        }
    }
    Ok(())
}

// Given the guide pages, when their Rust blocks are checked, then each has a tested body.
#[test]
fn guide_rust_blocks_match_test_bodies() {
    let source = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for path in guide_paths() {
        let guide = std::fs::read_to_string(&path).unwrap_or_default();
        let mut blocks = 0;
        for section in guide.split("```rust\n").skip(1) {
            let body = section
                .split("```")
                .next()
                .unwrap_or_default()
                .trim()
                .lines()
                .map(str::trim)
                .collect::<Vec<_>>()
                .join("\n");
            assert_ne!(body, "");
            assert!(
                source.contains(&body),
                "guide Rust block needs a matching test"
            );
            blocks += 1;
        }
        if path.file_name().is_some_and(|name| name == "index.md") {
            assert_eq!(blocks, 0, "the index only links to examples");
        } else {
            assert_eq!(blocks, 1, "each guide has one complete example");
        }
    }
}

fn guide_paths() -> Vec<std::path::PathBuf> {
    std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect()
}

fn markdown_links(markdown: &str) -> impl Iterator<Item = &str> {
    markdown
        .split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
}

// Given README task groups, when consulting the index, then every group has a linked guide.
#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    let groups = readme
        .split("## What you can compute")
        .nth(1)
        .and_then(|section| section.split("\n## ").next())
        .unwrap_or_default();
    let mut count = 0;
    for target in markdown_links(groups)
        .filter(|link| link.contains("/docs/guide/") && !link.ends_with("/docs/guide/index.md"))
    {
        let target =
            target.trim_start_matches("https://github.com/ricemath/ricemath-nbody/blob/main/");
        let page = target.trim_start_matches("docs/guide/");
        assert!(root.join(target).is_file(), "missing task guide: {target}");
        assert!(
            markdown_links(&index).any(|link| link == page),
            "missing index entry: {page}"
        );
        count += 1;
    }
    assert_eq!(count, 6, "all README task groups must remain covered");
    Ok(())
}

// Given README and guide links, when resolving them locally, then every target exists in this repo.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = guide_paths();
    pages.push(root.join("README.md"));
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let parent = page.parent().ok_or("page has no parent")?;
        for target in markdown_links(&text) {
            let target =
                target.trim_start_matches("https://github.com/ricemath/ricemath-nbody/blob/main/");
            if target.starts_with("https://") {
                continue;
            }
            let path = target.split('#').next().unwrap_or_default();
            assert!(!path.contains(':'), "expected repository link: {target}");
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                parent.join(path)
            };
            let resolved = resolved.canonicalize()?;
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
    Ok(())
}

// Given the guide inputs, when its public API example runs, then it returns and prints results.
#[test]
fn gravitational_accelerations_and_energy_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::{accelerations, energy};
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let mu = [1.0_f64, 1e-3]; // m³/s²
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]; // m
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]; // m/s
    let softening = 0.0; // m: exact point-mass field
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, softening, &mut acc)?;
    let ge = energy(&mu, &pos, &vel, softening)?;
    assert!(ge < 0.0);
    writeln!(out, "acc = {acc:?} m/s²; G E = {ge} m⁵/s⁴")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given the guide inputs, when its public API example runs, then it returns and prints results.
#[test]
fn momentum_and_center_of_mass_frame_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::{angular_momentum, center_of_mass, momentum, to_center_of_mass_frame};
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let mu = [1.0_f64, 1.0]; // m³/s²
    let mut pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]]; // m
    let mut vel = [[0.0, 1.0, 0.0]; 2]; // m/s
    let gp = momentum(&mu, &vel)?;
    let gl = angular_momentum(&mu, &pos, &vel)?;
    let [r, v] = center_of_mass(&mu, &pos, &vel)?;
    to_center_of_mass_frame(&mu, &mut pos, &mut vel)?;
    let gp_after = momentum(&mu, &vel)?;
    assert_eq!(gp_after.map(f64::to_bits), [0.0_f64.to_bits(); 3]);
    writeln!(out, "G P = {gp:?} m⁴/s³; G L = {gl:?} m⁵/s³")?;
    writeln!(out, "center = {r:?} m, {v:?} m/s; pos = {pos:?} m")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given the guide inputs, when its public API example runs, then it returns and prints results.
#[test]
fn leapfrog_and_yoshida_orbits_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::{energy, leapfrog_kdk, yoshida4};
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let mu = [1.0_f64, 1e-3]; // m³/s²
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]; // m
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]; // m/s
    let mut acc = [[0.0; 3]; 2]; // scratch, m/s²
    let softening = 0.0; // m
    let dt = 0.01; // s per step; an example, not a recommended bound
    let before = energy(&mu, &pos, &vel, softening)?;
    leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, softening, dt, 100)?;
    let after_leapfrog = energy(&mu, &pos, &vel, softening)?;
    yoshida4(&mu, &mut pos, &mut vel, &mut acc, softening, dt, 100)?;
    let after_yoshida = energy(&mu, &pos, &vel, softening)?;
    let values = pos.iter().flatten().chain(vel.iter().flatten());
    assert!(values.into_iter().all(|x| x.is_finite()));
    writeln!(
        out,
        "G E: {before}, {after_leapfrog}, {after_yoshida} m⁵/s⁴"
    )?;
    writeln!(out, "positions = {pos:?} m; velocities = {vel:?} m/s")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given the guide inputs, when its public API example runs, then it returns and prints results.
#[test]
fn body_and_jacobi_coordinates_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::{from_jacobi, to_jacobi};
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let mu = [1.0_f64, 1.0]; // m³/s²; first entry must be positive
    let pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]]; // m
    let vel = [[0.0, 1.0, 0.0]; 2]; // m/s
    let (mut jp, mut jv) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
    to_jacobi(&mu, &pos, &vel, &mut jp, &mut jv)?;
    let (mut recovered_pos, mut recovered_vel) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
    from_jacobi(&mu, &jp, &jv, &mut recovered_pos, &mut recovered_vel)?;
    assert_eq!(recovered_pos, pos); // These particular sums and differences are exact.
    assert_eq!(recovered_vel, vel);
    writeln!(out, "Jacobi positions = {jp:?} m; velocities = {jv:?} m/s")?;
    writeln!(out, "body = {recovered_pos:?} m, {recovered_vel:?} m/s")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given the guide inputs, when its public API example runs, then it returns and prints results.
#[test]
fn close_encounter_detection_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::{closest_pair, linear_closest_approach};
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let pos = [[0.0_f64; 3], [2.0, 1.0, 0.0]]; // m
    let vel = [[0.0; 3], [-1.0, 0.0, 0.0]]; // m/s
    let (i, j, separation) = closest_pair(&pos)?;
    let dt = 4.0; // s: prediction interval, not an integration step recommendation
    let [r1, r2] = pos;
    let [v1, v2] = vel;
    let [time, distance] = linear_closest_approach(r1, v1, r2, v2, dt)?;
    assert_eq!((i, j), (0, 1));
    assert_eq!(time.to_bits(), 2.0_f64.to_bits());
    assert_eq!(distance.to_bits(), 1.0_f64.to_bits());
    writeln!(
        out,
        "nearest pair = ({i}, {j}), separation = {separation} m"
    )?;
    writeln!(out, "closest approach = {time} s, distance = {distance} m")?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given the guide inputs, when its public API example runs, then it returns and prints results.
#[test]
fn time_scales_hill_radius_and_virial_ratio_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::{hill_radius, min_crossing_time, min_free_fall_time, virial_ratio};
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let mu = [1.0_f64; 2]; // m³/s²
    let pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]]; // m
    let vel = [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]]; // m/s
    let free_fall = min_free_fall_time(&mu, &pos)?;
    let crossing = min_crossing_time(&pos, &vel)?;
    let radius = hill_radius(2.0_f64, 0.5, 3.0, 1e3)?; // separate orbit: a in m, mu in m³/s²
    let ratio = virial_ratio(&mu, &pos, &vel, 0.0)?; // zero softening, m
    assert!(free_fall > 0.0 && crossing > 0.0 && radius > 0.0);
    assert_eq!(ratio.to_bits(), 1.0_f64.to_bits());
    writeln!(
        out,
        "free-fall scale = {free_fall} s; crossing scale = {crossing} s"
    )?;
    writeln!(
        out,
        "Hill radius at periapsis = {radius} m; virial ratio = {ratio}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}
