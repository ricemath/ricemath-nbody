//! Executable README examples and checks that their published bodies stay in sync.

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
        assert!(!body.is_empty());
        assert!(
            source.contains(body),
            "README Rust block needs a matching test"
        );
        blocks += 1;
    }
    assert!(blocks > 0);
}
