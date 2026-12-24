# Compute momentum and the center-of-mass frame

Compute linear momentum times `G` in `L⁴/t³`, angular momentum times `G` in `L⁵/t³`, and the center-of-mass (barycentric) position and velocity in `L` and `L/t`.
Use `to_center_of_mass_frame` to subtract the bulk position and velocity from every body in place.

## Measure momentum and remove bulk motion

This example uses metres, seconds, and `mu = G m` in `m³/s²`.

```rust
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
```

## Supply valid inputs

| Input                       | Unit    | Valid range                  | Outside range       |
| --------------------------- | ------- | ---------------------------- | ------------------- |
| `mu`                        | `L³/t²` | Nonempty; finite values ≥ 0  | `InvalidInput`      |
| Total `mu` for center/frame | `L³/t²` | Positive                     | All zero: `NoValue` |
| `pos` (except `momentum`)   | `L`     | One finite 3-vector per body | `InvalidInput`      |
| `vel`                       | `L/t`   | One finite 3-vector per body | `InvalidInput`      |

`center_of_mass` returns `[position, velocity]`. The frame shift retains those units.

## Handle errors

Correct the argument named by `Error::InvalidInput { name, reason }` before retrying.
`Error::NoValue` means that an all-test-particle system has no center of mass; supply a positive mass if the model has one.
The frame function leaves both slices unchanged on a returned error. The example propagates errors with `?`.
Arithmetic overflow is not reported by these functions: keep weighted sums in range and check result finiteness when needed.

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives worst oracle errors in units of `epsilon × scale`:

| Function                  | `f64`    | `f32`    |
| ------------------------- | -------- | -------- |
| `momentum`                | 4.883e-1 | 6.322e-1 |
| `angular_momentum`        | 8.505e-1 | 7.596e-1 |
| `center_of_mass`          | 1.105e0  | 1.076e0  |
| `to_center_of_mass_frame` | 1.105e0  | 1.076e0  |

These are fixture measurements, not uniform relative-error bounds; each row uses its own scale and `k` ([PLAN N13](../../PLAN.md#design-points)).
Divide momentum results by `G` for physical momentum. The center has no factor `G`.
Angular momentum depends on the origin; choose the frame before comparing values.
Zero-mass test particles contribute no weight but receive the same frame shift.
Large offsets can hide small separations in `f32`; shifting already rounded inputs cannot recover lost bits.
See the [invariants spec](../../spec/invariants.yaml) for the weighted sums and validation routes.

## Related

[Compute forces and energy](gravitational-accelerations-and-energy.md), [integrate orbits](leapfrog-and-yoshida-orbits.md), or [use Jacobi coordinates](body-and-jacobi-coordinates.md) for a different origin per body.
