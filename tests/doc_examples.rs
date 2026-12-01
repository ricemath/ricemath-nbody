//! Executable README and guide examples, with checks that published bodies stay in sync.

// Given the README quick start, when run through the public API, then it computes a bound system.
#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::{accelerations, energy};
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut acc)?;
    let scaled_energy = energy(&mu, &pos, &vel, 0.0)?;
    assert_eq!(acc[1][0].to_bits(), (-1.0_f64).to_bits());
    assert!(scaled_energy < 0.0);
    Ok::<(), ricemath_nbody::Error>(())
}

// Given published Rust blocks, when compared with this file, then each has a tested body.
#[test]
fn readme_rust_blocks_match_test_bodies() {
    let source = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    let readme = include_str!("../README.md");
    let mut blocks = 0;
    for section in readme.split("```rust\n").skip(1) {
        let body = section.split("```").next().unwrap_or_default().trim();
        assert_ne!(body, "");
        assert!(
            source.contains(body),
            "README Rust block needs a matching test"
        );
        blocks += 1;
    }
    assert!(blocks > 0);
}

// Given the four guide pages, when their Rust blocks are checked, then each has a tested body.
#[test]
fn guide_rust_blocks_match_test_bodies() {
    let source = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for guide in [
        include_str!("../docs/guide/gravitational-accelerations-and-energy.md"),
        include_str!("../docs/guide/momentum-and-center-of-mass-frame.md"),
        include_str!("../docs/guide/leapfrog-and-yoshida-orbits.md"),
        include_str!("../docs/guide/body-and-jacobi-coordinates.md"),
    ] {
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
        assert_eq!(blocks, 1, "each guide has one complete example");
    }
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
