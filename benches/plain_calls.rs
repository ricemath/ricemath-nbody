//! Dependency-free plain-call timings; explicit release runs only.

use core::error::Error;
use core::hint::black_box;
use ricemath_nbody::{
    Float, changeover_weight, changeover_weight_derivative, pair_semi_major_axis,
};
use std::io::{self, Write};
use std::time::Instant;

fn measure<T: Float>(kind: &str) -> Result<(), Box<dyn Error>> {
    let points: Vec<_> = (0..101_u16)
        .map(|i| T::from_f64(0.15 + 0.8 * f64::from(i) / 100.0))
        .collect();
    for function in [
        "changeover_weight",
        "changeover_weight_derivative",
        "pair_semi_major_axis",
    ] {
        let operation = |r: T| match function {
            "changeover_weight" => changeover_weight(black_box(r), black_box(T::ONE)),
            "changeover_weight_derivative" => {
                changeover_weight_derivative(black_box(r), black_box(T::ONE))
            }
            _ => pair_semi_major_axis(
                black_box(T::ONE),
                black_box([r, T::ONE, T::ZERO]),
                black_box([T::ZERO, T::from_f64(0.3), T::from_f64(0.1)]),
            ),
        };
        for &point in &points {
            black_box(operation(point))?;
        }
        let mut samples = [0.0; 5];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..10_000 {
                for &point in &points {
                    black_box(operation(point))?;
                }
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / 1_010_000.0;
        }
        samples.sort_by(f64::total_cmp);
        let [_, _, median, _, _] = samples;
        writeln!(io::stdout().lock(), "{function}\t{kind}\t{median:.3}")?;
    }
    Ok(())
}

#[test]
#[ignore = "manual release benchmark; --ignored --nocapture"]
fn plain_call_measurements() -> Result<(), Box<dyn Error>> {
    measure::<f32>("f32")?;
    measure::<f64>("f64")
}
