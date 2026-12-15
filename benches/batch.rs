//! Dependency-free batch timings and checks of the published benchmark table.

use std::error::Error;
use std::fs;

const FUNCTIONS: [&str; 3] = [
    "changeover_weight_batch",
    "changeover_weight_derivative_batch",
    "pair_semi_major_axis_batch",
];
const COUNTS: [u32; 3] = [64, 1_000, 100_000];

#[test]
fn document_has_all_measurements_and_commands() -> Result<(), Box<dyn Error>> {
    // Given the document, when parsed, then every function, type and size has three timings.
    let doc = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))?;
    let header = "| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |";
    assert!(doc.lines().any(|line| line == header));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 18);
    for function in FUNCTIONS {
        for kind in ["f32", "f64"] {
            for count in COUNTS {
                let prefix = format!("| `{function}` | {kind} | {count} |");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "missing or repeated {prefix}");
                for row in matches {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    assert_eq!(cells.len(), 8);
                    for value in cells.iter().skip(4).take(3) {
                        let value: f64 = value.parse()?;
                        assert!(value.is_finite() && value > 0.0);
                    }
                }
            }
        }
    }
    assert!(doc.contains("RICEMATH_NBODY_FORCE_SCALAR=1"));
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd"));
    assert!(doc.contains("--ignored --nocapture"));
    Ok(())
}

#[test]
fn readme_explains_simd_and_equal_bits() -> Result<(), Box<dyn Error>> {
    // Given the README, when read, then it shows the feature and the bit equality contract.
    let readme = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}
