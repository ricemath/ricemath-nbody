# ricemath-nbody

Gravitational N-body integration in Rust for `f32` and `f64`: the accelerations of point masses by the
direct pair sum (with Plummer softening) and the total energy; momentum, angular momentum and the center
of mass; the symplectic leapfrog (kick-drift-kick and drift-kick-drift), the fourth-order composition of
Yoshida and the sixth- and eighth-order triple jumps; Jacobi coordinates; close-encounter checks and the
time scales of a system. `no_std`, no allocation (the caller owns the arrays), no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 rows are implemented and validated. The owner performs the first publish using
[the release checklist](docs/release-checklist-0.1.md). Nothing is on crates.io yet; the crate keeps
`publish = false`.

Every function is checked against an mpmath oracle at 60 digits of its stated operations and a second,
independent mpmath route, against numpy or `scipy.integrate.solve_ivp` in float64, and by properties
(Newton's third law, translation, time reversal, round trips). Each tolerance comes from a float model
of the stated operation order (`PLAN.md`, design point N13). There is no comparison with another N-body
package.

```rust
use ricemath_nbody::{accelerations, energy};

let mu = [1.0_f64, 1e-3]; // G m of a star and a planet
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
accelerations(&mu, &pos, 0.0, &mut acc).unwrap(); // acc[1] = [-1.0, 0.0, 0.0]
let e = energy(&mu, &pos, &vel, 0.0).unwrap(); // G E = -0.0005
```

A circular equal-mass binary, advanced by 100 kick-drift-kick steps:

```rust
use ricemath_nbody::{energy, leapfrog_kdk};

let mu = [1.0_f64; 2];
let mut pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let mut vel = [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]];
let mut acc = [[0.0; 3]; 2]; // Caller-owned work memory; no initial force calculation needed.
let initial_energy = energy(&mu, &pos, &vel, 0.0).unwrap();
leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100).unwrap();
let final_energy = energy(&mu, &pos, &vel, 0.0).unwrap();
let relative_energy_error = ((final_energy - initial_energy) / initial_energy).abs();
println!("relative energy error after 100 steps: {relative_energy_error:.3e}");
assert!(relative_energy_error < 1e-8);
```

The crate is unit-neutral: give lengths in one unit `L` and times in one unit `t`; `mu = G m` is then in
`L^3 / t^2`. Energy and momentum functions give `G` times the quantity.

## Functions

The 19 release functions below use summaries and ranges from [`spec/`](spec/). All input slices
have one entry per body unless stated otherwise. “Masses” means nonempty, finite `mu >= 0`.
“Gravity inputs” adds finite positions and finite softening >= 0; unresolved coincident bodies with
zero softening (including underflow), or overflow, give `NoValue`. “Integrator inputs” adds finite
velocities, an acceleration work slice, finite `dt` (zero and negative allowed), and any `u32` steps.
See each spec and module for full input checks and errors, including time-scale pair qualification.

Errors are the largest route O values (`worst`) in [`docs/validation-report.json`](docs/validation-report.json),
in units of `eps * scale`, **not relative errors**. Here `eps` is the type's machine epsilon and
`scale` is fixture-row specific. The acceptance bound is `k * eps * scale`; large values in sensitive
integrator cases are discussed in [`PLAN.md`](PLAN.md). These measure agreement with the stated
operations, not trajectory accuracy or long-run energy conservation.

| Function | What it gives | Stated range (short form) | Route O f64 | Route O f32 |
|---|---|---|---:|---:|
| `accelerations` | Accelerations by direct pair sum with Plummer softening | Gravity inputs | 1.009e0 | 8.679e-1 |
| `energy` | G times the total energy | Gravity inputs; finite velocities | 1.159e0 | 3.809e-1 |
| `momentum` | G times the momentum | Masses and finite velocities | 4.883e-1 | 6.322e-1 |
| `angular_momentum` | G times the angular momentum | Masses and finite positions/velocities | 8.505e-1 | 7.596e-1 |
| `center_of_mass` | Center-of-mass position and velocity | Masses and finite positions/velocities; total mass > 0 | 1.105e0 | 1.076e0 |
| `to_center_of_mass_frame` | Move to the center-of-mass frame | Masses and finite positions/velocities; total mass > 0 | 1.105e0 | 1.076e0 |
| `leapfrog_kdk` | Second-order symplectic leapfrog, kick-drift-kick | Integrator inputs | 2.067e6 | 4.748e2 |
| `leapfrog_dkd` | Second-order symplectic leapfrog, drift-kick-drift | Integrator inputs | 1.425e6 | 8.896e2 |
| `yoshida4` | Fourth-order symplectic composition of DKD leapfrog | Integrator inputs | 4.174e6 | 5.841e3 |
| `triple_jump6` | Sixth-order symplectic triple jump of DKD leapfrog | Integrator inputs | 2.956e6 | 7.937e3 |
| `triple_jump8` | Eighth-order symplectic triple jump of DKD leapfrog | Integrator inputs | 4.607e6 | 4.707e5 |
| `to_jacobi` | Jacobi positions and velocities | Masses with mu[0] > 0; one position/velocity and output slot per body | 4.576e-1 | 4.468e-1 |
| `from_jacobi` | Map Jacobi coordinates back to body coordinates | Masses with mu[0] > 0; one position/velocity and output slot per body | 9.153e-1 | 3.688e-1 |
| `closest_pair` | Closest pair of bodies | Finite positions; at least 2 bodies | 0.000e0 | 6.545e-2 |
| `linear_closest_approach` | Closest approach on straight lines over a step | Finite vectors; finite dt >= 0 | 3.500e-1 | 1.486e-1 |
| `min_free_fall_time` | Shortest pair free-fall time | Masses and finite positions; NoValue if no pair qualifies | 5.002e-1 | 7.109e-1 |
| `min_crossing_time` | Shortest pair crossing time | Finite positions/velocities; NoValue if no pair qualifies | 6.250e-1 | 4.655e-1 |
| `hill_radius` | Hill radius at periapsis | Finite a > 0, 0 <= e < 1, mu_body >= 0, mu_central > 0 | 7.106e-1 | 6.558e-1 |
| `virial_ratio` | Virial ratio 2K/abs(W) | Gravity inputs and finite velocities; NoValue if potential is 0 | 1.351e0 | 6.400e-1 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
