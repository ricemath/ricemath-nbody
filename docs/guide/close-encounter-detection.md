# Detect close encounters

Find the nearest N-body pair in length units `L`, or predict the time (`t`) and distance (`L`) of a straight-line closest approach with `closest_pair` and `linear_closest_approach`.
Use the first function for the current separation and the second for constant-velocity encounter screening over a finite interval.

## Find the nearest pair and predict a near miss

This example uses metres and seconds. No masses or gravitational parameters are needed.

```rust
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
```

## Supply valid inputs

| Input                  | Unit  | Valid range                   | Outside range  |
| ---------------------- | ----- | ----------------------------- | -------------- |
| `pos` (`closest_pair`) | `L`   | At least two finite 3-vectors | `InvalidInput` |
| `r1`, `r2`             | `L`   | Finite 3-vectors              | `InvalidInput` |
| `v1`, `v2`             | `L/t` | Finite 3-vectors              | `InvalidInput` |
| `dt`                   | `t`   | Finite, ≥ 0                   | `InvalidInput` |

`closest_pair` returns `(i, j, distance)` with `i < j`; ties retain the first pair in body order.
`linear_closest_approach` returns `[time, distance]`, with time clamped to `[0, dt]`.
Equal velocities choose time zero. A zero interval measures the current separation.
Coincident positions are allowed and can give zero distance.

## Handle errors

Correct the argument named by `Error::InvalidInput { name, reason }` before retrying.
The linear check validates `r1`, `v1`, `r2`, `v2`, then `dt`.
`Error::NoValue` reports a nonfinite minimum distance, or a nonfinite closest-approach time or distance.
Rescale inputs that overflow intermediate arithmetic. The example propagates errors with `?`.

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives worst oracle errors in units of `epsilon × scale`:

| Function                  | `f64`    | `f32`    |
| ------------------------- | -------- | -------- |
| `closest_pair`            | 0.000e0  | 6.545e-2 |
| `linear_closest_approach` | 3.500e-1 | 1.486e-1 |

These are fixture measurements, not uniform relative-error bounds; each row has its own scale and `k` ([PLAN N13](../../PLAN.md#design-points)).
The zero observed error for `closest_pair` in `f64` does not promise exact distances for other inputs.
The linear method uses a cross product for an interior minimum to avoid subtracting nearly equal positions at a near miss.
It predicts straight paths, not accelerated gravitational trajectories.
The nearest pair now need not be the pair with the nearest future approach; screen other pairs when required.
Large absolute coordinates can lose small separations before the check, especially in `f32`.
See the [encounter spec](../../spec/encounter.yaml) for formulas and validation routes.

## Related

[Compute time scales and Hill radius](time-scales-hill-radius-and-virial-ratio.md) for encounter diagnostics.
[Integrate orbits](leapfrog-and-yoshida-orbits.md) or [compute gravitational accelerations](gravitational-accelerations-and-energy.md).
Browse the [guide index](index.md) to choose another function.
