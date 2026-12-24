# Integrate orbits with leapfrog and Yoshida methods

Integrate gravitational N-body orbits with fixed time steps using second-order leapfrog (kick-drift-kick, velocity Verlet, or drift-kick-drift), Yoshida fourth order, or sixth- and eighth-order triple-jump compositions. Positions use `L`, velocities `L/t`, and steps `t`; the caller supplies scratch memory.

## Advance positions and velocities

This example uses metres and seconds. It prints energy before and after each run with matching softening.

```rust
use ricemath_nbody::{energy, leapfrog_kdk, yoshida4};
use std::io::Write as _;
let mut out = std::io::stdout();
let mu = [1.0_f64, 1e-3]; // m³/s²
let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]; // m
let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]; // m/s
let mut acc = [[0.0; 3]; 2]; // scratch, m/s²
let softening = 0.0; // m
let dt = 0.01; // s per step; an example, not a recommended bound
let before = energy(&mu, &pos, &vel, softening)?;
leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, softening, dt, 100)?;
let after_leapfrog = energy(&mu, &pos, &vel, softening)?;
yoshida4(&mu, &mut pos, &mut vel, &mut acc, softening, dt, 100)?;
let after_yoshida = energy(&mu, &pos, &vel, softening)?;
let values = pos.iter().flatten().chain(vel.iter().flatten());
assert!(values.into_iter().all(|x| x.is_finite()));
writeln!(
    out,
    "G E: {before}, {after_leapfrog}, {after_yoshida} m⁵/s⁴"
)?;
writeln!(out, "positions = {pos:?} m; velocities = {vel:?} m/s")?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Supply valid inputs

| Input        | Unit       | Valid range                                       | Outside range                |
| ------------ | ---------- | ------------------------------------------------- | ---------------------------- |
| `mu`         | `L³/t²`    | Nonempty; finite values ≥ 0; 0 is a test particle | `InvalidInput`               |
| `pos`, `vel` | `L`, `L/t` | One finite 3-vector per body; updated in place    | `InvalidInput`               |
| `acc`        | `L/t²`     | One 3-vector per body; initial contents ignored   | Wrong length: `InvalidInput` |
| `softening`  | `L`        | Finite, ≥ 0                                       | `InvalidInput`               |
| `dt`         | `t`        | Any finite value, including zero and negative     | `InvalidInput`               |
| `steps`      | Count      | Any `u32`                                         | Enforced by the Rust type    |

## Handle errors and choose a method

Correct the first argument named by `Error::InvalidInput`. `Error::NoValue` propagates a force error for coincident unsoftened bodies, squared-distance underflow, or nonfinite acceleration.
An integration error can leave state and scratch partly advanced; keep a copy if you need to retry. The example propagates errors with `?`.
`leapfrog_dkd`, `triple_jump6`, and `triple_jump8` take the same arguments as the calls above.
KDK evaluates forces even for zero steps; DKD only checks inputs for zero steps. Zero `dt` preserves the state but does not bypass force errors.

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) gives worst oracle errors in units of `epsilon × scale`:

| Function       | `f64`   | `f32`   |
| -------------- | ------- | ------- |
| `leapfrog_kdk` | 2.067e6 | 4.748e2 |
| `leapfrog_dkd` | 1.425e6 | 8.896e2 |
| `yoshida4`     | 4.174e6 | 5.841e3 |
| `triple_jump6` | 2.956e6 | 7.937e3 |
| `triple_jump8` | 4.607e6 | 4.707e5 |

These compare the discrete method with its oracle, not with an exact orbit; each fixture has its own scale and `k` ([PLAN N13](../../PLAN.md#design-points)). Long-run energy conservation is not measured by this report.
Use consistent `mu = G m` and units. Check convergence with smaller steps for your system; higher order alone does not set a safe step.
Triple jumps contain negative substeps; near encounters and large absolute coordinates can amplify rounding, especially in `f32`. These fixed-step functions do not adapt the step or resolve collisions.
See the [leapfrog](../../spec/leapfrog.yaml) and [composition](../../spec/composition.yaml) specs for methods and validation.

## Related

[Compute forces and energy](gravitational-accelerations-and-energy.md), [remove bulk motion](momentum-and-center-of-mass-frame.md), or [convert Jacobi coordinates](body-and-jacobi-coordinates.md).
For `min_free_fall_time`, `min_crossing_time`, and encounter checks, see the [function index](../../README.md).
