//! Dependency-free batch timings and checks of the published benchmark table.

use core::error::Error;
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
    assert!(
        doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd")
    );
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

use core::hint::black_box;
use ricemath_nbody::batch::{
    batch_kernel, changeover_weight_batch, changeover_weight_derivative_batch,
    pair_semi_major_axis_batch,
};
use ricemath_nbody::{
    Float, changeover_weight, changeover_weight_derivative, pair_semi_major_axis,
};
use std::io::{self, Write};
use std::time::Instant;

fn time(mut operation: impl FnMut(), count: u32) -> f64 {
    let rounds = 2_000_000 / count;
    operation();
    let mut samples = [0.0; 5];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..rounds {
            operation();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(rounds * count);
    }
    samples.sort_by(f64::total_cmp);
    let [_, _, median, _, _] = samples;
    median
}

fn measure<T: Float>(kind: &str) -> Result<(), Box<dyn Error>> {
    for count in COUNTS {
        let n = usize::try_from(count)?;
        let radii: Vec<T> = (0..count)
            .map(|i| T::from_f64(0.15 + 0.8 * f64::from(i % 101) / 100.0))
            .collect();
        let critical = vec![T::ONE; n];
        let dr: Vec<_> = radii.iter().map(|&r| [r, T::ONE, T::ZERO]).collect();
        let dv = vec![[T::ZERO, T::from_f64(0.3), T::from_f64(0.1)]; n];
        let mut out = vec![Ok(T::ZERO); n];
        for function in FUNCTIONS {
            let scalar = time(
                || {
                    let radii = black_box(&radii);
                    let critical = black_box(&critical);
                    let dr = black_box(&dr);
                    let dv = black_box(&dv);
                    for ((((slot, &r), &c), &x), &v) in
                        out.iter_mut().zip(radii).zip(critical).zip(dr).zip(dv)
                    {
                        *slot = match function {
                            "changeover_weight_batch" => changeover_weight(r, c),
                            "changeover_weight_derivative_batch" => {
                                changeover_weight_derivative(r, c)
                            }
                            _ => pair_semi_major_axis(c, x, v),
                        };
                    }
                    black_box(&out);
                },
                count,
            );
            let batch = time(
                || {
                    let result = match function {
                        "changeover_weight_batch" => changeover_weight_batch(
                            black_box(&radii),
                            black_box(&critical),
                            &mut out,
                        ),
                        "changeover_weight_derivative_batch" => changeover_weight_derivative_batch(
                            black_box(&radii),
                            black_box(&critical),
                            &mut out,
                        ),
                        _ => pair_semi_major_axis_batch(
                            black_box(&critical),
                            black_box(&dr),
                            black_box(&dv),
                            &mut out,
                        ),
                    };
                    assert!(result.is_ok());
                    black_box(&out);
                },
                count,
            );
            writeln!(
                io::stdout().lock(),
                "| `{function}` | {kind} | {count} | {scalar:.3} | {batch:.3} | {} |",
                batch_kernel()
            )?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "manual release benchmark; run with --ignored --nocapture"]
fn measurements() -> Result<(), Box<dyn Error>> {
    measure::<f32>("f32")?;
    measure::<f64>("f64")
}
