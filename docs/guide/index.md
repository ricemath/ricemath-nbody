# Choose an N-body calculation

Find Rust N-body guides for Newtonian gravity, symplectic orbit integration, barycentric and Jacobi coordinates, close encounters, time scales, Hill radius, and virial ratio in consistent length `L` and time `t` units.
Pass gravitational parameters `mu = G m` in `L³/t²`; the crate does not convert units.

## What you can compute

These task groups follow the [README](../../README.md#what-you-can-compute) in the same order.
Each page includes a runnable example, input units and domains, errors, and measured fixture results.

- [Compute gravitational accelerations and energy](gravitational-accelerations-and-energy.md): evaluate Newtonian direct pair sums with Plummer softening and total energy times `G`.
- [Compute momentum and the center-of-mass frame](momentum-and-center-of-mass-frame.md): measure linear and angular momentum times `G`, locate the barycenter, and remove bulk motion.
- [Integrate orbits with leapfrog and Yoshida methods](leapfrog-and-yoshida-orbits.md): advance positions and velocities with fixed-step symplectic compositions of orders 2, 4, 6, and 8.
- [Convert body and Jacobi coordinates](body-and-jacobi-coordinates.md): transform positions and velocities to Jacobi coordinates and recover body coordinates.
- [Detect close encounters](close-encounter-detection.md): find the nearest pair now or predict a pair's straight-line closest approach.
- [Compute time scales, Hill radius and virial ratio](time-scales-hill-radius-and-virial-ratio.md): calculate free-fall and crossing scales, a periapsis length scale, and `2K/|W|`.

## Which function do I need?

| Question or search terms                                                                                  | Public function                                            | Guide                                                                      |
| --------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- | -------------------------------------------------------------------------- |
| What is each body's gravitational acceleration? Newtonian field, Plummer softening                        | `accelerations`                                            | [Accelerations and energy](gravitational-accelerations-and-energy.md)      |
| What is the total kinetic plus potential energy? Binding energy                                           | `energy` (returns `G` times energy)                        | [Accelerations and energy](gravitational-accelerations-and-energy.md)      |
| What is the total linear or angular momentum? Conserved quantities                                        | `momentum`, `angular_momentum` (return `G` times momentum) | [Momentum and frame](momentum-and-center-of-mass-frame.md)                 |
| Where is the barycenter? Center of mass, centre of mass, rest frame, remove bulk motion                   | `center_of_mass`, `to_center_of_mass_frame`                | [Momentum and frame](momentum-and-center-of-mass-frame.md)                 |
| How do I advance an orbit? Leapfrog KDK, velocity Verlet, DKD                                             | `leapfrog_kdk`, `leapfrog_dkd`                             | [Leapfrog and Yoshida](leapfrog-and-yoshida-orbits.md)                     |
| How do I use higher-order symplectic integration? Yoshida fourth order, triple jump sixth or eighth order | `yoshida4`, `triple_jump6`, `triple_jump8`                 | [Leapfrog and Yoshida](leapfrog-and-yoshida-orbits.md)                     |
| How do I transform hierarchical coordinates? Jacobi coordinates, inverse transform, body coordinates      | `to_jacobi`, `from_jacobi`                                 | [Body and Jacobi coordinates](body-and-jacobi-coordinates.md)              |
| Which bodies are nearest now? Minimum separation, closest pair                                            | `closest_pair`                                             | [Close encounters](close-encounter-detection.md)                           |
| When will two straight paths pass closest? Near miss, closest approach                                    | `linear_closest_approach`                                  | [Close encounters](close-encounter-detection.md)                           |
| Which time scales help choose a step? Gravitational free-fall time, crossing time                         | `min_free_fall_time`, `min_crossing_time`                  | [Time scales and diagnostics](time-scales-hill-radius-and-virial-ratio.md) |
| What is the Hill radius at periapsis or pericenter?                                                       | `hill_radius`                                              | [Time scales and diagnostics](time-scales-hill-radius-and-virial-ratio.md) |
| What is the kinetic-to-potential ratio? Virial ratio, `2K/abs(W)`                                         | `virial_ratio`                                             | [Time scales and diagnostics](time-scales-hill-radius-and-virial-ratio.md) |

## Numbers with an uncertainty

If an input is a measurement, read [Numbers with an uncertainty](numbers-with-an-uncertainty.md). Plain calls do not change.

## Check units, errors and validation

Use the [README function table](../../README.md#find-a-function-by-quantity-and-units) for result units and the [error and type notes](../../README.md#handle-errors-and-choose-f32-f64-or-no_std) for `f32`, `f64`, and `no_std`.
The [validation report](../validation-report.json) measures fixture agreement; [PLAN.md](../../PLAN.md#sources-and-validation-routes) explains the independent routes and limits.
The [specifications](../../spec/) define the methods and record citation read states.
All README task groups have guide pages; no pages remain to write for those groups.
