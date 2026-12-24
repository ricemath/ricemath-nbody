# Convert body and Jacobi coordinates

Convert N-body positions in `L` and velocities in `L/t` to Jacobi coordinates and back with `to_jacobi` and `from_jacobi`.
Entry 0 is the whole-system center of mass; each later entry is relative to the center of mass of all earlier bodies in slice order.

## Transform coordinates and recover the bodies

This example uses metres and seconds, with gravitational parameters `mu = G m` in `m³/s²`.

```rust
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
```

## Supply valid inputs

| Input                | Unit       | Valid range                                     | Outside range                |
| -------------------- | ---------- | ----------------------------------------------- | ---------------------------- |
| `mu`                 | `L³/t²`    | Nonempty; finite values ≥ 0; first value > 0    | `InvalidInput`               |
| `pos`, `vel`         | `L`, `L/t` | One finite 3-vector per body                    | `InvalidInput`               |
| `out_pos`, `out_vel` | `L`, `L/t` | One 3-vector per body; initial contents ignored | Wrong length: `InvalidInput` |

For the inverse, `pos` and `vel` hold Jacobi coordinates. The output holds body coordinates.

## Handle errors

Correct the first argument named by `Error::InvalidInput { name, reason }` before retrying.
`Error::NoValue` reports a nonfinite coordinate or total mass from arithmetic; rescale inputs or use a wider type.
After an arithmetic error, discard both output slices. Input checks happen before either is written.
The example propagates errors with `?`.

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives worst oracle errors in units of `epsilon × scale`:

| Function      | `f64`    | `f32`    |
| ------------- | -------- | -------- |
| `to_jacobi`   | 4.576e-1 | 4.468e-1 |
| `from_jacobi` | 9.153e-1 | 3.688e-1 |

These are fixture results, not uniform relative-error bounds; each row has its own scale and `k` ([PLAN N13](../../PLAN.md#design-points)). General round trips can incur rounding.
Keep masses and body order unchanged between transforms. A test particle may appear later, but cannot be first.
Do not treat Jacobi entry 0 as body 0. Transforming coordinates does not advance time or change units.
Large absolute coordinates can already have lost small separations in `f32`; a transform cannot recover them.
See the [Jacobi spec](../../spec/jacobi.yaml) for the running center-of-mass definitions and validation routes.

## Related

[Use one center-of-mass frame](momentum-and-center-of-mass-frame.md) when all bodies need a shared origin.
[Compute forces and energy](gravitational-accelerations-and-energy.md) or [integrate orbits](leapfrog-and-yoshida-orbits.md) using body coordinates.
