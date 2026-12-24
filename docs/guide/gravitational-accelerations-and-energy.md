# Compute gravitational accelerations and energy

Compute Newtonian gravitational acceleration in `L/t²` and `G` times total energy in `L⁵/t⁴` with direct pair sums and optional Plummer softening.
Choose one length unit `L` and one time unit `t` throughout. Pass `mu = G m`, not mass.

## Compute the field and total energy

This example uses metres and seconds, so `mu` is in `m³/s²`.

```rust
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
```

## Supply valid inputs

| Input          | Unit    | Valid range                                       | Outside range                |
| -------------- | ------- | ------------------------------------------------- | ---------------------------- |
| `mu`           | `L³/t²` | Nonempty; finite values ≥ 0; 0 is a test particle | `InvalidInput`               |
| `pos`          | `L`     | One finite 3-vector per body                      | `InvalidInput`               |
| `vel` (energy) | `L/t`   | One finite 3-vector per body                      | `InvalidInput`               |
| `softening`    | `L`     | Finite, ≥ 0                                       | `InvalidInput`               |
| `acc` (output) | `L/t²`  | One 3-vector per body; initial contents ignored   | Wrong length: `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first bad argument; correct it before retrying.
`Error::NoValue` reports coincident unsoftened bodies, squared-distance underflow to zero, or nonfinite results.
Separate coincident bodies or choose positive softening if that matches the model; rescale overflow-prone inputs.
After an arithmetic error, discard `acc`. The example propagates errors with `?`.

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives these worst oracle errors in units of `epsilon × scale`:

| Function        | `f64`   | `f32`    |
| --------------- | ------- | -------- |
| `accelerations` | 1.009e0 | 8.679e-1 |
| `energy`        | 1.159e0 | 3.809e-1 |

These are observed fixture results, not uniform relative-error bounds. Each row has its own scale and bound `k × epsilon × scale`; see [PLAN N13](../../PLAN.md#design-points).
Use the same softening for forces and energy; changing it changes the potential.
Divide the energy result by `G` in the chosen units to obtain physical energy.
Test particles contribute no energy but still cannot coincide without softening.
Large absolute coordinates lose small separations, especially in `f32`; see [hard cases](../../PLAN.md#sources-and-validation-routes).
The [gravity spec](../../spec/gravity.yaml) defines the formulas and domains.

## Related

[Integrate orbits](leapfrog-and-yoshida-orbits.md) with these forces.
[Move to the center-of-mass frame](momentum-and-center-of-mass-frame.md) or [convert Jacobi coordinates](body-and-jacobi-coordinates.md).
For `virial_ratio`, see the [function index](../../README.md).
