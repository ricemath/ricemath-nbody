# Compute time scales, Hill radius and virial ratio

Compute pair free-fall and crossing times in `t`, the Hill radius at periapsis (pericenter) in `L`, and the dimensionless virial ratio `2K/|W|` for an N-body system.
Use `min_free_fall_time`, `min_crossing_time`, `hill_radius`, and `virial_ratio` with consistent length and time units.

## Measure time scales and system diagnostics

This example uses metres, seconds, and `mu = G m` in `m³/s²`.
The velocities have no bulk motion, so the virial ratio measures internal motion.

```rust
use ricemath_nbody::{hill_radius, min_crossing_time, min_free_fall_time, virial_ratio};
use std::io::Write as _;
let mut out = std::io::stdout();
let mu = [1.0_f64; 2]; // m³/s²
let pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]]; // m
let vel = [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]]; // m/s
let free_fall = min_free_fall_time(&mu, &pos)?;
let crossing = min_crossing_time(&pos, &vel)?;
let radius = hill_radius(2.0_f64, 0.5, 3.0, 1e3)?; // separate orbit: a in m, mu in m³/s²
let ratio = virial_ratio(&mu, &pos, &vel, 0.0)?; // zero softening, m
assert!(free_fall > 0.0 && crossing > 0.0 && radius > 0.0);
assert_eq!(ratio.to_bits(), 1.0_f64.to_bits());
writeln!(
    out,
    "free-fall scale = {free_fall} s; crossing scale = {crossing} s"
)?;
writeln!(
    out,
    "Hill radius at periapsis = {radius} m; virial ratio = {ratio}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Supply valid inputs

| Input                     | Unit          | Valid range                                            | Outside range  |
| ------------------------- | ------------- | ------------------------------------------------------ | -------------- |
| `mu` (free-fall, virial)  | `L³/t²`       | Nonempty; finite values ≥ 0; 0 denotes a test particle | `InvalidInput` |
| `pos`                     | `L`           | Nonempty; one finite 3-vector per body                 | `InvalidInput` |
| `vel` (crossing, virial)  | `L/t`         | Same length as `pos`; finite 3-vectors                 | `InvalidInput` |
| `softening` (virial only) | `L`           | Finite, ≥ 0                                            | `InvalidInput` |
| `a` (Hill semimajor axis) | `L`           | Finite, > 0                                            | `InvalidInput` |
| `e` (eccentricity)        | Dimensionless | Finite, 0 ≤ `e` < 1                                    | `InvalidInput` |
| `mu_body` (Hill)          | `L³/t²`       | Finite, ≥ 0                                            | `InvalidInput` |
| `mu_central` (Hill)       | `L³/t²`       | Finite, > 0                                            | `InvalidInput` |

The free-fall scale is the minimum `r sqrt(r / (mu_i + mu_j))` over positive-total-mass pairs.
The crossing scale is the minimum `sqrt(dr·dr / dv·dv)` over pairs with positive squared relative speed.
The Hill formula is `a (1 - e) cbrt(mu_body / (3 mu_central))`.
The virial ratio divides `sum mu_i |v_i|²` by `sum mu_i mu_j / sqrt(r_ij² + softening²)`.

## Handle errors

Correct the first argument named by `Error::InvalidInput { name, reason }` before retrying.
`Error::NoValue` means no positive-total-mass pair for free-fall, or no pair with positive squared relative speed for crossing.
This includes single-body systems; all-test-particle systems have no free-fall scale, and equal velocities have no crossing scale.
A NaN pair time or nonfinite minimum also gives `NoValue`.
The virial ratio gives `NoValue` for zero potential magnitude, unresolved unsoftened coincidence, or a nonfinite ratio.
A nonfinite Hill radius gives `NoValue`. Rescale overflow-prone inputs; the example propagates errors with `?`.

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives worst oracle errors in units of `epsilon × scale`:

| Function             | `f64`    | `f32`    |
| -------------------- | -------- | -------- |
| `min_free_fall_time` | 5.002e-1 | 7.109e-1 |
| `min_crossing_time`  | 6.250e-1 | 4.655e-1 |
| `hill_radius`        | 7.106e-1 | 6.558e-1 |
| `virial_ratio`       | 1.351e0  | 6.400e-1 |

These are fixture results, not uniform relative-error bounds; each row has its own scale and `k` ([PLAN N13](../../PLAN.md#design-points)).
Time scales help choose a step but do not guarantee an integration error bound. Check convergence with smaller steps.
Coincident bodies can give zero time scales; zero is not a usable positive step size.
Neither time-scale function takes softening. The virial ratio does; use the same Plummer length as your force model.
Use semimajor axis for `a`, not periapsis distance: the Hill formula already applies `1 - e`.
A massless body has zero Hill radius; parabolic and hyperbolic eccentricities are outside the input domain.
The virial ratio includes bulk velocity; [remove bulk motion](momentum-and-center-of-mass-frame.md) first for an internal-motion diagnostic.
It is a kinetic-to-potential diagnostic, not total energy.
See the [time-scale spec](../../spec/timescales.yaml) for definitions and validation routes.

## Related

[Detect close encounters](close-encounter-detection.md), [choose a fixed-step integrator](leapfrog-and-yoshida-orbits.md), or [compute total energy](gravitational-accelerations-and-energy.md).
Browse the [guide index](index.md) to choose another function.
