//! Executable README and guide examples, with checks that published bodies stay in sync.

use core::cell::RefCell;

const BLOB: &str = "https://github.com/ricemath/ricemath-nbody/blob/main/";

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

// The README examples print with `println!`. In this file the macro keeps the text, so that a test
// can compare it with the text that the README shows.
macro_rules! println {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        $crate::PRINTED.with(|text| {
            let mut text = text.borrow_mut();
            text.push_str(&line);
            text.push('\n');
        });
    }};
}

// The text block that follows the first Rust block in the README section with this heading.
fn readme_printed(heading: &str) -> String {
    let readme = include_str!("../README.md");
    let start = format!("\n{heading}\n");
    let section = readme
        .split_once(start.as_str())
        .map_or("", |(_, rest)| rest);
    let section = section.split("\n### ").next().unwrap_or_default();
    let section = section.split("\n## ").next().unwrap_or_default();
    let after = section.split_once("```rust\n").map_or("", |(_, rest)| rest);
    let after = after.split_once("```\n").map_or("", |(_, rest)| rest);
    let text = after.split_once("```text\n").map_or("", |(_, rest)| rest);
    text.split_once("```")
        .map_or("", |(text, _)| text)
        .to_string()
}

fn check_printed(heading: &str) {
    let actual = PRINTED.take();
    assert_eq!(
        actual,
        readme_printed(heading),
        "README output of {heading}"
    );
}

mod quick_start_result {
    use ricemath_nbody::{Error, accelerations, energy};

    fn main() -> Result<(), Error> {
        let mu = [1.0_f64, 1e-3];
        let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let mut acc = [[0.0; 3]; 2];
        accelerations(&mu, &pos, 0.0, &mut acc)?;
        println!("acceleration of the planet: {:?}", acc[1]);
        println!("scaled energy: {:?}", energy(&mu, &pos, &vel, 0.0)?);
        Ok(())
    }

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod quick_start_error {
    use ricemath_nbody::accelerations;

    fn main() {
        let mu = [1.0_f64, 1e-3];
        let pos = [[0.0, 0.0, 0.0]];
        let mut acc = [[0.0; 3]; 2];
        match accelerations(&mu, &pos, 0.0, &mut acc) {
            Ok(()) => println!("done"),
            Err(error) => println!("{error}"),
        }
    }

    pub(crate) fn run() {
        main();
    }
}

// Given the README example of `suzuki4`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_suzuki4() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::suzuki4;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    suzuki4(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `suzuki4`");
    Ok(())
}

// Given the README example of `suzuki6`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_suzuki6() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::suzuki6;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    suzuki6(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `suzuki6`");
    Ok(())
}

// Given the README example of `triple_jump6`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_triple_jump6() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::triple_jump6;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    triple_jump6(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `triple_jump6`");
    Ok(())
}

// Given the README example of `triple_jump8`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_triple_jump8() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::triple_jump8;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    triple_jump8(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `triple_jump8`");
    Ok(())
}

// Given the README example of `yoshida4`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_yoshida4() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::yoshida4;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    yoshida4(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `yoshida4`");
    Ok(())
}

// Given the README example of `changeover_weight`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_changeover_weight() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::changeover_weight;
    let weight = changeover_weight(0.5_f64, 1.0)?;
    println!("{:?}", weight);
    check_printed("### `changeover_weight`");
    Ok(())
}

// Given the README example of `changeover_weight_derivative`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_changeover_weight_derivative() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::changeover_weight_derivative;
    let slope = changeover_weight_derivative(0.5_f64, 1.0)?;
    println!("{:?}", slope);
    check_printed("### `changeover_weight_derivative`");
    Ok(())
}

// Given the README example of `closest_pair`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_closest_pair() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::closest_pair;
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.5, 0.0, 0.0]];
    println!("{:?}", closest_pair(&pos)?);
    check_printed("### `closest_pair`");
    Ok(())
}

// Given the README example of `linear_closest_approach`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_linear_closest_approach() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::linear_closest_approach;
    let (r1, v1) = ([0.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (r2, v2) = ([10.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    let pass = linear_closest_approach(r1, v1, r2, v2, 20.0)?;
    println!("{:?}", pass);
    check_printed("### `linear_closest_approach`");
    Ok(())
}

// Given the README example of `linear_collision_time`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_linear_collision_time() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::linear_collision_time;
    let (r1, v1) = ([0.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (r2, v2) = ([10.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let touch = linear_collision_time(r1, v1, r2, v2, 1.0, 20.0)?;
    println!("{:?}", touch);
    check_printed("### `linear_collision_time`");
    Ok(())
}

// Given the README example of `merge_pair`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_merge_pair() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::merge_pair;
    let (mu1, r1, v1) = (1.0_f64, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
    let (mu2, r2, v2) = (1e-3, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let merged = merge_pair(mu1, r1, v1, mu2, r2, v2)?;
    println!("{:?}", merged);
    check_printed("### `merge_pair`");
    Ok(())
}

// Given the README example of `mutual_hill_radius`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_mutual_hill_radius() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::mutual_hill_radius;
    let radius = mutual_hill_radius(1.0_f64, 1.5, 1e-3, 1e-3, 1.0)?;
    println!("{:?}", radius);
    check_printed("### `mutual_hill_radius`");
    Ok(())
}

// Given the README example of `accelerations`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_accelerations() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::accelerations;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut acc)?;
    println!("{:?}", acc);
    check_printed("### `accelerations`");
    Ok(())
}

// Given the README example of `energy`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_energy() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::energy;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", energy(&mu, &pos, &vel, 0.0)?);
    check_printed("### `energy`");
    Ok(())
}

// Given the README example of `angular_momentum`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_angular_momentum() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::angular_momentum;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", angular_momentum(&mu, &pos, &vel)?);
    check_printed("### `angular_momentum`");
    Ok(())
}

// Given the README example of `center_of_mass`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_center_of_mass() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::center_of_mass;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", center_of_mass(&mu, &pos, &vel)?);
    check_printed("### `center_of_mass`");
    Ok(())
}

// Given the README example of `inertia_tensor`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_inertia_tensor() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::inertia_tensor;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    println!("{:?}", inertia_tensor(&mu, &pos)?);
    check_printed("### `inertia_tensor`");
    Ok(())
}

// Given the README example of `moment_of_inertia`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_moment_of_inertia() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::moment_of_inertia;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    println!("{:?}", moment_of_inertia(&mu, &pos)?);
    check_printed("### `moment_of_inertia`");
    Ok(())
}

// Given the README example of `moment_of_inertia_rate`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_moment_of_inertia_rate() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::moment_of_inertia_rate;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", moment_of_inertia_rate(&mu, &pos, &vel)?);
    check_printed("### `moment_of_inertia_rate`");
    Ok(())
}

// Given the README example of `momentum`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_momentum() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::momentum;
    let mu = [1.0_f64, 1e-3];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", momentum(&mu, &vel)?);
    check_printed("### `momentum`");
    Ok(())
}

// Given the README example of `to_center_of_mass_frame`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_to_center_of_mass_frame() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::to_center_of_mass_frame;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    to_center_of_mass_frame(&mu, &mut pos, &mut vel)?;
    println!("{:?}", pos);
    println!("{:?}", vel);
    check_printed("### `to_center_of_mass_frame`");
    Ok(())
}

// Given the README example of `from_jacobi`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_from_jacobi() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::{from_jacobi, to_jacobi};
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut jpos = [[0.0; 3]; 2];
    let mut jvel = [[0.0; 3]; 2];
    to_jacobi(&mu, &pos, &vel, &mut jpos, &mut jvel)?;
    let mut back_pos = [[0.0; 3]; 2];
    let mut back_vel = [[0.0; 3]; 2];
    from_jacobi(&mu, &jpos, &jvel, &mut back_pos, &mut back_vel)?;
    println!("{:?}", back_pos);
    println!("{:?}", back_vel);
    check_printed("### `from_jacobi`");
    Ok(())
}

// Given the README example of `kepler_drift`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_kepler_drift() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::kepler_drift;
    let state = kepler_drift(1.0_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5)?;
    println!("{:?}", state);
    check_printed("### `kepler_drift`");
    Ok(())
}

// Given the README example of `to_jacobi`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_to_jacobi() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::to_jacobi;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut jpos = [[0.0; 3]; 2];
    let mut jvel = [[0.0; 3]; 2];
    to_jacobi(&mu, &pos, &vel, &mut jpos, &mut jvel)?;
    println!("{:?}", jpos);
    println!("{:?}", jvel);
    check_printed("### `to_jacobi`");
    Ok(())
}

// Given the README example of `wisdom_holman`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_wisdom_holman() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::wisdom_holman;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    let mut jpos = [[0.0; 3]; 2];
    let mut jvel = [[0.0; 3]; 2];
    wisdom_holman(
        &mu, &mut pos, &mut vel, &mut acc, &mut jpos, &mut jvel, 0.1, 100,
    )?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `wisdom_holman`");
    Ok(())
}

// Given the README example of `leapfrog_dkd`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_leapfrog_dkd() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::leapfrog_dkd;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    leapfrog_dkd(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `leapfrog_dkd`");
    Ok(())
}

// Given the README example of `leapfrog_kdk`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_leapfrog_kdk() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::leapfrog_kdk;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `leapfrog_kdk`");
    Ok(())
}

// Given the README example of `leapfrog_kdk_compensated`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_leapfrog_kdk_compensated() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::leapfrog_kdk_compensated;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    let mut corr_pos = [[0.0; 3]; 2];
    let mut corr_vel = [[0.0; 3]; 2];
    let corr = (&mut corr_pos[..], &mut corr_vel[..]);
    leapfrog_kdk_compensated(&mu, &mut pos, &mut vel, &mut acc, corr, 0.0, 0.01, 100)?;
    println!("{:?}", pos[1]);
    println!("{:?}", vel[1]);
    check_printed("### `leapfrog_kdk_compensated`");
    Ok(())
}

// Given the README example of `hill_radius`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_hill_radius() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::hill_radius;
    let radius = hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
    println!("{:?}", radius);
    check_printed("### `hill_radius`");
    Ok(())
}

// Given the README example of `min_crossing_time`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_min_crossing_time() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::min_crossing_time;
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.5, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.8, 0.0]];
    println!("{:?}", min_crossing_time(&pos, &vel)?);
    check_printed("### `min_crossing_time`");
    Ok(())
}

// Given the README example of `min_free_fall_time`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_min_free_fall_time() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::min_free_fall_time;
    let mu = [1.0_f64, 1e-3, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.5, 0.0, 0.0]];
    println!("{:?}", min_free_fall_time(&mu, &pos)?);
    check_printed("### `min_free_fall_time`");
    Ok(())
}

// Given the README example of `min_pair_period`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_min_pair_period() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::min_pair_period;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", min_pair_period(&mu, &pos, &vel)?);
    check_printed("### `min_pair_period`");
    Ok(())
}

// Given the README example of `pair_eccentricity`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_pair_eccentricity() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::pair_eccentricity;
    let shape = pair_eccentricity(1.001_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?;
    println!("{:?}", shape);
    check_printed("### `pair_eccentricity`");
    Ok(())
}

// Given the README example of `pair_semi_major_axis`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_pair_semi_major_axis() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::pair_semi_major_axis;
    let axis = pair_semi_major_axis(1.001_f64, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])?;
    println!("{:?}", axis);
    check_printed("### `pair_semi_major_axis`");
    Ok(())
}

// Given the README example of `virial_ratio`, when it runs, then it prints the text that the README shows.
#[test]
fn readme_example_virial_ratio() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::virial_ratio;
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    println!("{:?}", virial_ratio(&mu, &pos, &vel, 0.0)?);
    check_printed("### `virial_ratio`");
    Ok(())
}

// Given the README quick start, when its programs run, then each prints the text that the README shows.
#[test]
fn readme_quick_start_programs() -> Result<(), ricemath_nbody::Error> {
    quick_start_result::run()?;
    check_printed("### A program that gets a result");
    quick_start_error::run();
    check_printed("### A program that shows an error");
    Ok(())
}

// Given published Rust blocks, when compared with this file, then each has a tested body.
// The README breaks long lines at 72 characters, so the compare ignores white space and a trailing comma.
#[test]
fn readme_rust_blocks_match_test_bodies() {
    let source = include_str!("doc_examples.rs")
        .lines()
        .flat_map(str::split_whitespace)
        .collect::<String>()
        .replace(",)", ")");
    let readme = include_str!("../README.md");
    let mut blocks = 0;
    for section in readme.split("```rust\n").skip(1) {
        let body = section
            .split("```")
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<String>()
            .replace(",)", ")");
        let body = body.as_str();
        assert_ne!(body, "");
        assert!(
            source.contains(body),
            "README Rust block needs a matching test"
        );
        blocks += 1;
    }
    assert!(blocks > 0);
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

// Given the guide on numbers with an uncertainty, when its public API example runs, then it returns and prints results.
#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_nbody::hill_radius;
    use ricemath_nbody::timescales::hill_radius_u;
    use ricemath_nbody::uncertain::Measured;
    use std::io::Write as _;
    let mut out = std::io::stdout();
    // Plain call.
    let plain = hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
    // Uncertain call: one Measured (value, std_dev) for each input, in the same order.
    let measured = hill_radius_u(
        Measured::new(1.0, 0.01)?,
        Measured::new(0.1, 0.01)?,
        Measured::exact(1e-3),
        Measured::exact(1.0),
    )?;
    writeln!(out, "{plain}")?;
    writeln!(out, "{} {}", measured.value, measured.std_dev)?;
    Ok::<(), Box<dyn core::error::Error>>(())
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
        .map(|link| link.strip_prefix(BLOB).unwrap_or(link))
        .filter(|link| link.starts_with("docs/guide/") && *link != "docs/guide/index.md")
    {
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
            if target.starts_with("https://") && !target.starts_with(BLOB) {
                continue;
            }
            let path = target.split('#').next().unwrap_or_default();
            let (base, path) = path
                .strip_prefix(BLOB)
                .map_or((parent, path), |rest| (root.as_path(), rest));
            assert!(!path.contains(':'), "expected repository link: {target}");
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                base.join(path)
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

fn check_worked_example(heading: &str) {
    let actual = PRINTED.take();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = root.join("docs/pages");
    if !pages.is_dir() {
        eprintln!("worked examples page folder is not in this crate package; skipped");
        return;
    }
    let page = std::fs::read_to_string(pages.join("examples.md"))
        .expect("worked examples page must be present");
    let marker = format!("\n{heading}\n");
    let section = page
        .split_once(marker.as_str())
        .map_or("", |(_, rest)| rest);
    let section = section.split("\n## ").next().unwrap_or_default();
    let output = section
        .rsplit_once("```text\n")
        .map_or("", |(_, rest)| rest)
        .split_once("```")
        .map_or("", |(text, _)| text);
    assert!(!output.is_empty(), "printed result missing for {heading}");
    assert_eq!(actual, output, "worked examples output of {heading}");
}

// Given the worked gravity example, when it runs, then its output matches the page.
#[test]
fn worked_example_gravity_and_energy() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::{accelerations, energy};
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut acc)?;
    println!("acceleration x = {:.6} L/t²", acc[1][0]);
    println!("scaled energy = {:.6} L⁵/t⁴", energy(&mu, &pos, &vel, 0.0)?);
    check_worked_example("## Find a body's pull and the system energy");
    Ok(())
}

// Given the worked orbit example, when it runs, then its output matches the page.
#[test]
fn worked_example_leapfrog_orbit() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::leapfrog_kdk;
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("planet position = ({:.6}, {:.6}) L", pos[1][0], pos[1][1]);
    check_worked_example("## Advance an orbit for one time unit");
    Ok(())
}

// Given the worked encounter example, when it runs, then its output matches the page.
#[test]
fn worked_example_close_pass() -> Result<(), ricemath_nbody::Error> {
    use ricemath_nbody::linear_closest_approach;
    let r1 = [0.0_f64, 0.0, 0.0];
    let r2 = [2.0, 1.0, 0.0];
    let v1 = [0.0, 0.0, 0.0];
    let v2 = [-1.0, 0.0, 0.0];
    let [time, distance] = linear_closest_approach(r1, v1, r2, v2, 4.0)?;
    println!("closest pass = {:.6} s, distance = {:.6} m", time, distance);
    check_worked_example("## Check a close pass");
    Ok(())
}
