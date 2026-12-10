# ricemath-nbody

This crate calculates gravitational N-body accelerations and orbits in Rust.
It is for engineers and scientists.
It uses Newtonian direct pair sums, Plummer softening, and leapfrog and Yoshida symplectic integration.
You use consistent length and time units.

- `no_std` without the default feature `std`.
- No allocation: you supply the state, output and work slices.
- No unsafe code.
- `f32` and `f64`.
- The same bits on every platform: transcendental operations use `libm`.

## Install

Run this command:

```sh
cargo add ricemath-nbody
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-nbody = "0.1"
```

For `no_std`, disable the default `std` feature:

```toml
[dependencies]
ricemath-nbody = { version = "0.1", default-features = false }
```

## Example

This example calculates the acceleration and energy of a star and a small orbiting body.
Put it in a function that returns `Result<(), ricemath_nbody::Error>`.

```rust
use ricemath_nbody::{accelerations, energy};
let mu = [1.0_f64, 1e-3];
let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
let mut acc = [[0.0; 3]; 2];
accelerations(&mu, &pos, 0.0, &mut acc)?;
let scaled_energy = energy(&mu, &pos, &vel, 0.0)?;
assert_eq!(acc[1][0].to_bits(), (-1.0_f64).to_bits());
assert!(scaled_energy < 0.0);
Ok::<(), ricemath_nbody::Error>(())
```

The test file [`tests/doc_examples.rs`](tests/doc_examples.rs) compiles and runs this example.

## What you can calculate

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation.

### What you can compute

- [Compute gravitational accelerations and energy](docs/guide/gravitational-accelerations-and-energy.md): direct pair sums with Plummer softening.
- [Compute momentum and the center-of-mass frame](docs/guide/momentum-and-center-of-mass-frame.md): linear and angular momentum, frame shifts.
- [Integrate orbits with leapfrog and Yoshida methods](docs/guide/leapfrog-and-yoshida-orbits.md): fixed-step symplectic orders 2, 4, 6 and 8.
- [Convert body and Jacobi coordinates](docs/guide/body-and-jacobi-coordinates.md): positions and velocities in both directions.
- [Detect close encounters](docs/guide/close-encounter-detection.md): nearest pairs and straight-line closest approaches.
- [Compute time scales, Hill radius and virial ratio](docs/guide/time-scales-hill-radius-and-virial-ratio.md): pair time scales and system diagnostics.

## Find a function by quantity and units

The crate root re-exports 35 functions; see [`src/lib.rs`](src/lib.rs).
The table lists 19 of them.
The other 16 functions are:

- Integrators: `suzuki4`, `suzuki6`, `leapfrog_kdk_compensated`, `wisdom_holman`, `kepler_drift`.
- Encounters: `changeover_weight`, `changeover_weight_derivative`, `linear_collision_time`, `merge_pair`, `mutual_hill_radius`.
- Inertia: `inertia_tensor`, `moment_of_inertia`, `moment_of_inertia_rate`.
- Pairs: `min_pair_period`, `pair_eccentricity`, `pair_semi_major_axis`.

The modules `stages` and `vector` contain more public helper functions.
Every function in this list and in the table returns `Result<_, Error>`.
“Writes” means that the function writes into your slices and returns `()` on success.

Use one length unit `L` and one time unit `t`.
Positions, distances, semimajor axis `a` and softening have units `L`.
Velocities have units `L/t`.
`mu = G m` has units `L³/t²`.
The crate does not convert units.
Divide scaled energy or momentum by your `G` to get the physical quantity.

| Function | Result or written output (units) | Main inputs (units) | Method or input note |
|---|---|---|---|
| `accelerations` | Writes accelerations (`L/t²`) | `mu` (`L³/t²`), positions and softening (`L`), output slice | Newtonian direct pair sum; Plummer softening. |
| `energy` | `G` times total energy (`L⁵/t⁴`) | `mu` (`L³/t²`), positions and softening (`L`), velocities (`L/t`) | Kinetic plus softened potential energy. |
| `momentum` | `G` times linear momentum (`L⁴/t³`) | `mu` (`L³/t²`), velocities (`L/t`) | Sum in body order. |
| `angular_momentum` | `G` times angular momentum (`L⁵/t³`) | `mu` (`L³/t²`), positions (`L`), velocities (`L/t`) | About the coordinate origin. |
| `center_of_mass` | `[position, velocity]` (`L`, `L/t`) | `mu` (`L³/t²`), positions (`L`), velocities (`L/t`) | Requires positive total mass. |
| `to_center_of_mass_frame` | Writes shifted positions (`L`) and velocities (`L/t`) | `mu` (`L³/t²`), mutable positions (`L`) and velocities (`L/t`) | Subtracts center-of-mass position and velocity. |
| `leapfrog_kdk` | Writes positions (`L`) and velocities (`L/t`) | `mu` (`L³/t²`), state (`L`, `L/t`), work (`L/t²`), softening (`L`), `dt` (`t`), steps (count) | Second-order kick-drift-kick. |
| `leapfrog_dkd` | Writes positions (`L`) and velocities (`L/t`) | Same integrator inputs as `leapfrog_kdk` | Second-order drift-kick-drift. |
| `yoshida4` | Writes positions (`L`) and velocities (`L/t`) | Same integrator inputs as `leapfrog_kdk` | Fourth-order Yoshida composition of DKD leapfrog. |
| `triple_jump6` | Writes positions (`L`) and velocities (`L/t`) | Same integrator inputs as `leapfrog_kdk` | Sixth-order triple-jump composition. |
| `triple_jump8` | Writes positions (`L`) and velocities (`L/t`) | Same integrator inputs as `leapfrog_kdk` | Eighth-order triple-jump composition. |
| `to_jacobi` | Writes Jacobi positions (`L`) and velocities (`L/t`) | `mu` (`L³/t²`), body state (`L`, `L/t`), two output slices | Entry zero is the center of mass; `mu[0] > 0`. |
| `from_jacobi` | Writes body positions (`L`) and velocities (`L/t`) | `mu` (`L³/t²`), Jacobi state (`L`, `L/t`), two output slices | Inverse map; `mu[0] > 0`. |
| `closest_pair` | `(i, j, distance)` (indices, `L`) | Positions (`L`) | At least two bodies; first pair wins ties. |
| `linear_closest_approach` | `[time, distance]` (`t`, `L`) | Two positions (`L`), two velocities (`L/t`), `dt` (`t`) | Straight paths over `[0, dt]`; `dt >= 0`. |
| `min_free_fall_time` | Minimum pair time (`t`) | `mu` (`L³/t²`), positions (`L`) | `r sqrt(r / (mu_i + mu_j))`; needs a positive-mass pair. |
| `min_crossing_time` | Minimum pair time (`t`) | Positions (`L`), velocities (`L/t`) | Separation divided by relative speed; needs a moving pair. |
| `hill_radius` | Hill radius at periapsis (`L`) | `a` (`L`), eccentricity (dimensionless), body and central `mu` (`L³/t²`) | `a (1 - e) cbrt(mu_body / (3 mu_central))`. |
| `virial_ratio` | `2K/abs(W)` (dimensionless) | `mu` (`L³/t²`), positions and softening (`L`), velocities (`L/t`) | Requires nonzero potential magnitude. |

## Handle errors and choose f32, f64 or no_std

[`Error`](src/error.rs) is non-exhaustive.
It implements `Display` and `core::error::Error`.
All functions check inputs first, in argument order.
`Error::InvalidInput { name, reason }` identifies the first invalid argument.
The cause is a non-finite value, a value out of its domain or an incorrect slice length.
`Error::NoValue { reason }` means that valid inputs have no finite result.

The next rules apply to the functions in the table:

- System slices are nonempty and have the same body count.
- Input vectors must be finite.
- Gravitational parameters are finite and nonnegative. Zero denotes a test particle.
- Work and output slices have one slot for each body. Their initial contents need not be finite.
- Softening is a finite, nonnegative Plummer length. Zero gives the unsoftened field.

| Functions | Additional input rules or `NoValue` cases |
|---|---|
| `accelerations`, `energy`, the five integrators in the table, `virial_ratio` | Unresolved coincident bodies with zero softening, including squared-distance underflow, give `NoValue`. |
| `momentum`, `angular_momentum` | Finite velocities, and positions for angular momentum; non-finite computed sums give `NoValue`. |
| `center_of_mass`, `to_center_of_mass_frame` | Zero total mass gives `NoValue`. |
| `to_jacobi`, `from_jacobi` | `mu[0]` must be positive, otherwise `InvalidInput`. |
| The five integrators in the table | Finite `dt` may be zero or negative; steps is any `u32`. Zero steps or zero `dt` preserves the state after input checks. |
| `closest_pair` | Fewer than two positions gives `InvalidInput`; a non-finite distance gives `NoValue`. |
| `linear_closest_approach` | `dt` must be finite and nonnegative; non-finite computed time or distance gives `NoValue`. |
| `min_free_fall_time` | No pair with positive total gravitational parameter gives `NoValue`. |
| `min_crossing_time` | No pair with positive squared relative speed gives `NoValue`. |
| `hill_radius` | Finite `a > 0`, `0 <= e < 1`, `mu_body >= 0`, `mu_central > 0`; violations give `InvalidInput`. |
| `virial_ratio` | Zero potential magnitude gives `NoValue`. |

Non-finite computed results also give `NoValue`.
See [`spec/`](spec/) and the module rustdoc for each check and its order.
A call that changes slices can leave partial output when the calculation fails.
Keep a copy if you must restore the original state.

Every function is generic over the sealed root `Float` trait.
Only `f32` and `f64` implement it.
Choose the type through inputs such as `1.0_f32` or `1.0_f64`.

## Accuracy and validation

- The [validation report](docs/validation-report.json) covers the 19 functions of the table in both types.
  Each type has 1,638 rows, with 161 expected-error rows and 1,307 route X rows.
- Route O compares the stated operations with mpmath at 60 digits.
- Route S independently checks the mathematics of the oracle, as [PLAN.md](PLAN.md) describes.
- Route X is a coarse trajectory check. It uses numpy float64 forms or SciPy DOP853 integration.
- Route P tests properties, such as time reversal and coordinate round trips.
- The report does not count the route P or route S tests.
- The report `worst` values give the error in units of `eps * scale`, not the relative error.
- Each fixture accepts `k * eps * scale`, with its own scale and tolerance factor.
- These checks measure agreement with the specified operations.
- They do not measure long-run energy conservation or speed.
- High-order steps can have large rounding errors in sensitive systems (see PLAN.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathnbody`). Status: complete, not yet published. See [docs/python.md](docs/python.md).
The package `pyrmathnbody` in `python/` calls the C library through `ctypes` (standard library only)
and returns the bits of the Rust core. The PyPI package is `pyrmathnbody` (`pip install pyrmathnbody`, platform wheels with the C library inside).

### C

The repository of this crate also contains a complete port for C (the library in `capi/` calls this crate). Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a complete port for WebAssembly and JavaScript (`f64` and `f32`). Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

Install the JavaScript package from npm:

```sh
npm install @ricemath/nbody
```

See [docs/wasm.md](docs/wasm.md) for the functions.

### Go

The repository of this crate also contains a complete port for Go (package `nbody`, `float32` and `float64`). Status: complete, not yet published. After the first tag `go/v0.1.1`, install it with `go get ricemath.com/nbody@latest`. The package documentation is at https://pkg.go.dev/ricemath.com/nbody. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Nbody`). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a complete port for Excel (an Office add-in over the WebAssembly module, `f64` only). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (an XLL add-in for 64-bit Windows). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (package `ricemath.nbody`). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these citations and read states.
[PROVENANCE.md](PROVENANCE.md) records the permitted sources and their use.

- Newtonian point-mass relations and conserved quantities, as given in celestial-mechanics textbooks: `read: none`, `locator: missing`. Nobody read a specific textbook text.
- H. Yoshida, *Construction of higher order symplectic integrators* (1990): `read: none`, `locator: missing`. Cited for the triple-jump construction.
- H. Rein and D. S. Spiegel, *IAS15* (2015): `read: none`, `locator: missing`. The plan names it. This release does not implement IAS15.
- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause): `read: none`. The locator is: route O and S values from mpmath; route X values from numpy and `scipy.integrate.solve_ivp`. The tools called these packages for values. Nobody read their source.

Licence: **MIT OR Apache-2.0**, as [Cargo.toml](Cargo.toml) declares.
See [NOTICE](NOTICE) for third-party material.
