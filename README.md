# ricemath-nbody

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 19:03:43 UTC
Development branch: `dev-001`
Commits main..dev-001: 105
Commits to the 500 close: 395

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 105 | 3 | 1 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `NBODY-MUTANTS-4-FLOAT-JACOBI-TIMESCALES`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute gravitational N-body accelerations and orbits in Rust for engineers and scientists using Newtonian direct pair sums, Plummer softening, leapfrog and Yoshida symplectic integration in consistent length and time units.

## What you can compute

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation.

- [Compute gravitational accelerations and energy](docs/guide/gravitational-accelerations-and-energy.md): direct pair sums with Plummer softening.
- [Compute momentum and the center-of-mass frame](docs/guide/momentum-and-center-of-mass-frame.md): linear and angular momentum, frame shifts.
- [Integrate orbits with leapfrog and Yoshida methods](docs/guide/leapfrog-and-yoshida-orbits.md): fixed-step symplectic orders 2, 4, 6 and 8.
- [Convert body and Jacobi coordinates](docs/guide/body-and-jacobi-coordinates.md): positions and velocities in both directions.
- [Detect close encounters](docs/guide/close-encounter-detection.md): nearest pairs and straight-line closest approaches.
- [Compute time scales, Hill radius and virial ratio](docs/guide/time-scales-hill-radius-and-virial-ratio.md): pair time scales and system diagnostics.

## Install and compute gravitational acceleration

Release 0.1.0 is ready for the owner to publish. It is not yet on crates.io;
`publish = false` remains set. After publication, add this dependency:

```toml
[dependencies]
ricemath-nbody = "0.1.0"
```

Before publication, use a local checkout with `ricemath-nbody = { path = "../ricemath-nbody-rust" }`.
This quick start computes the acceleration and energy of a star and a small orbiting body:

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

The example body runs in a function returning `Result<(), ricemath_nbody::Error>`;
[`tests/doc_examples.rs`](tests/doc_examples.rs) compiles and runs it.

## Find a function by quantity and units

These are all 19 public functions re-exported by [`src/lib.rs`](src/lib.rs).
Every function returns `Result<_, Error>`. An output described as “writes” is caller-owned;
the function returns `()` on success.

Use one length unit `L` and one time unit `t`. Positions, distances, semimajor axis `a`
and softening have units `L`; velocities have units `L/t`; `mu = G m` has units `L³/t²`.
The crate does not convert units. Divide scaled energy or momentum by your `G` to recover physical quantities.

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

[`Error`](src/error.rs) is non-exhaustive and implements `Display` and `core::error::Error`.
All functions check inputs first, in argument order.
`Error::InvalidInput { name, reason }` identifies the first invalid argument:
non-finite values, an out-of-domain value or an incorrect slice length.
`Error::NoValue { reason }` means valid inputs have no finite result.

System slices are nonempty and have the same body count. Input vectors must be finite.
Gravitational parameters are finite and nonnegative; zero denotes a test particle.
Work and output slices have one slot per body; their initial contents need not be finite.
Softening is a finite, nonnegative Plummer length. Zero gives the unsoftened field.

| Functions | Additional input rules or `NoValue` cases |
|---|---|
| `accelerations`, `energy`, all five integrators, `virial_ratio` | Unresolved coincident bodies with zero softening, including squared-distance underflow, give `NoValue`. |
| `momentum`, `angular_momentum` | Finite velocities, and positions for angular momentum; non-finite computed sums give `NoValue`. |
| `center_of_mass`, `to_center_of_mass_frame` | Zero total mass gives `NoValue`. |
| `to_jacobi`, `from_jacobi` | `mu[0]` must be positive, otherwise `InvalidInput`. |
| All five integrators | Finite `dt` may be zero or negative; steps is any `u32`. Zero steps or zero `dt` preserves the state after input checks. |
| `closest_pair` | Fewer than two positions gives `InvalidInput`; a non-finite distance gives `NoValue`. |
| `linear_closest_approach` | `dt` must be finite and nonnegative; non-finite computed time or distance gives `NoValue`. |
| `min_free_fall_time` | No pair with positive total gravitational parameter gives `NoValue`. |
| `min_crossing_time` | No pair with positive squared relative speed gives `NoValue`. |
| `hill_radius` | Finite `a > 0`, `0 <= e < 1`, `mu_body >= 0`, `mu_central > 0`; violations give `InvalidInput`. |
| `virial_ratio` | Zero potential magnitude gives `NoValue`. |

Non-finite computed results also give `NoValue`. See [`spec/`](spec/) and the module rustdoc
for each check and its order. Mutating calls can leave partial output when computation fails;
keep a copy if you need to restore the original state.

Every function is generic over the sealed root `Float` trait, implemented only for `f32` and `f64`.
Choose the type through inputs such as `1.0_f32` or `1.0_f64`.
The crate allocates nothing: callers supply state, output and work slices.
Transcendental operations use `libm`. Disable the default `std` feature for `no_std`:

```toml
[dependencies]
ricemath-nbody = { version = "0.1.0", default-features = false }
```

Before publication, replace `version` with the local `path` as above.

## Interpret accuracy and validation

- The [validation report](docs/validation-report.json) covers 19 functions in both types: 1,638 rows per type, including 161 expected-error rows and 1,307 route X rows.
- Route O compares the stated operations with mpmath at 60 digits; route S independently checks the oracle mathematics, as described in [PLAN.md](PLAN.md).
- Route X uses numpy float64 forms or SciPy DOP853 integration as a coarse trajectory check. Route P tests properties such as time reversal and coordinate round trips; the report does not count P or S tests.
- Report `worst` values measure error in units of `eps * scale`, not relative error. Each fixture accepts `k * eps * scale` with its own scale and tolerance factor.
- These checks measure agreement with the specified operations. Long-run energy conservation and speed are not measured; high-order steps can have large rounding errors in sensitive systems (see PLAN.md).

## C library

The C library `capi/` exposes every function to C with the bits of the Rust result,
on caller-owned arrays, also without `std`. It uses `unsafe` only at the C boundary;
the Rust crate has no unsafe code. It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `nbody`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
Perl binding: `Math::RiceMath::Nbody` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).
MATLAB and Octave: the package `ricemath.nbody` calls the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## JavaScript and WebAssembly

The WebAssembly module exposes every function through a JavaScript wrapper for f64 and f32.
The package is private and not published; build and run it locally as shown in [docs/wasm.md](docs/wasm.md).

## Python

The package `pyrmathnbody` in `python/` calls the C library through `ctypes` (standard library only)
and returns the bits of the Rust core; see [docs/python.md](docs/python.md).
The PyPI package is `pyrmathnbody` (`pip install pyrmathnbody`, platform wheels with the C library inside).

## Check citations and licence

The [specifications](spec/) record these citations and read states;
[PROVENANCE.md](PROVENANCE.md) records permitted sources and their use.

- Newtonian point-mass relations and conserved quantities, as given in celestial-mechanics textbooks: `read: none`, `locator: missing`. No specific textbook text was read.
- H. Yoshida, *Construction of higher order symplectic integrators* (1990): `read: none`, `locator: missing`. Cited for the triple-jump construction.
- H. Rein and D. S. Spiegel, *IAS15* (2015): `read: none`, `locator: missing`. Named by the plan; IAS15 is not implemented in this release.
- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause): `read: none`. The recorded locator is route O/S values from mpmath and route X values from numpy and `scipy.integrate.solve_ivp`; packages were called for values, source was not read.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [NOTICE](NOTICE) for third-party material and the [release checklist](docs/release-checklist-0.1.md) for publication steps.
