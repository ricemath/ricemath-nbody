//! Prints the native results of the tree, tiled and unit functions for `wasm/tests/x13.mjs`, as
//! tab-separated rows: kind number, float type, argument bits, result bits.

use ricemath_nbody_wasm::x13::call_x13;
use std::io::Write as _;

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn main() -> std::io::Result<()> {
    // Three bodies: mu, pos, vel.
    let mu = [1.0, 0.5, 0.25];
    let pos = [0.0, 0.0, 0.0, 1.0, 0.1, 0.0, -0.4, 0.9, 0.2];
    let vel = [0.0, 0.0, 0.0, 0.0, 0.9, 0.1, 0.5, 0.1, 0.0];
    let cases = [
        (0_u32, [&[3.0, 0.01, 2.0][..], &mu, &pos].concat()),
        (1, [&[3.0, 0.01, 0.5][..], &mu, &pos].concat()),
        (2, vec![2.0, 3.0, 1.5]),
        (3, [&[3.0][..], &mu, &pos, &vel].concat()),
        (4, [&[3.0, 2.0, 3.0, 1.5][..], &pos, &vel].concat()),
        (5, [&[3.0, 2.0, 3.0, 1.5][..], &pos, &vel].concat()),
    ];
    let mut stdout = std::io::stdout().lock();
    for (kind, args) in cases {
        for ty in ["f64", "f32"] {
            let mut out = Vec::new();
            let result = if ty == "f64" {
                call_x13::<f64>(kind, &args, &mut out)
            } else {
                call_x13::<f32>(kind, &args, &mut out)
            };
            result.map_err(|e| std::io::Error::other(format!("{e:?}")))?;
            writeln!(stdout, "{kind}\t{ty}\t{}\t{}", hex(&args), hex(&out))?;
        }
    }
    Ok(())
}
