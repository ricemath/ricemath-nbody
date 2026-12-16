//! Prints the native results of the hybrid integrators for `wasm/tests/hybrid.mjs`, as
//! tab-separated rows: method, float type, argument bits, result bits.

use ricemath_nbody_wasm::hybrid::call_hybrid;
use std::io::Write as _;

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn main() -> std::io::Result<()> {
    // One close pair: n dt steps, the method settings, then mu pos vel r_crit.
    let state = [
        1.0, 1e-5, 1e-5, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.02, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        0.0, -0.03, 0.99, 0.0, 0.08, 0.08, 0.08,
    ];
    let c99 = [&[3.0, 0.1, 20.0, 8.0][..], &state].concat();
    let dll98 = [&[3.0, 0.1, 20.0, 3.0, 3.0, 0.5][..], &state].concat();
    let mut stdout = std::io::stdout().lock();
    for (method, nested, args) in [("c99", false, c99), ("dll98", true, dll98)] {
        for kind in ["f64", "f32"] {
            let mut out = Vec::new();
            let result = if kind == "f64" {
                call_hybrid::<f64>(nested, &args, &mut out)
            } else {
                call_hybrid::<f32>(nested, &args, &mut out)
            };
            result.map_err(|e| std::io::Error::other(format!("{e:?}")))?;
            writeln!(stdout, "{method}\t{kind}\t{}\t{}", hex(&args), hex(&out))?;
        }
    }
    Ok(())
}
