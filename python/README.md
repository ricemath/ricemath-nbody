# pyrmathnbody

This package calculates gravitational N-body accelerations, energies and orbits.
It is for Python users who do engineering and scientific calculations.
It uses Newtonian direct pair sums, Plummer softening, and leapfrog and Yoshida symplectic integration.
You use consistent length and time units.
Float functions work at f64 and at f32 (the `_f32` names).

## Install

```sh
pip install pyrmathnbody
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64, manylinux and musllinux), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python-notes.md).

## Example

This example finds the energy and the closest pair of two bodies.
Each body has a `mu` value (`G m`), a position and a velocity.

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(f"energy {nb.energy(mu, pos, vel, 0.0):.15g}")
i, j, distance = nb.closest_pair(pos)
print(f"closest_pair {i} {j} {distance:.15g}")
```

The program prints these lines:

```text
energy -0.0525
closest_pair 0 1 1
```

## What you can calculate

Each name has an `_f32` form.
A body array is a sequence of three-value sequences.

- Forces and energy: `accelerations`, `energy`, `momentum`, `angular_momentum`, `virial_ratio`.
- Symplectic steps: `leapfrog_kdk`, `leapfrog_dkd`, `leapfrog_kdk_compensated`, `kick`, `drift`, `yoshida4`, `suzuki4`, `suzuki6`, `triple_jump6`, `triple_jump8`.
- Kepler and Wisdom-Holman steps: `kepler_drift`, `wisdom_holman`.
- Jacobi coordinates: `to_jacobi`, `from_jacobi`.
- Centre of mass and inertia: `center_of_mass`, `to_center_of_mass_frame`, `moment_of_inertia`, `moment_of_inertia_rate`, `inertia_tensor`.
- Encounters and time steps: `closest_pair`, `linear_closest_approach`, `linear_collision_time`, `merge_pair`, `changeover_weight`, `changeover_weight_derivative`, `min_free_fall_time`, `min_crossing_time`, `min_pair_period`.
- Pair orbits: `hill_radius`, `mutual_hill_radius`, `pair_semi_major_axis`, `pair_eccentricity`.
- Vector helpers: `add`, `sub`, `scale`, `dot`, `cross`, `norm`.

A writable array is updated in place, and the function returns `None`.

## Errors and number types

A failed call raises a subclass of `NbodyError`.

- `InvalidInputError` (also a `ValueError`): an argument is not valid.
- `NoValueError`, `NullPointerError`, `PanicError` and `UnknownError`: these follow the status kinds of the C library.
- `LibraryNotFoundError`: the import cannot load the library.

An error has the fields `status`, `position`, `name`, `reason` and `detail`.
A vector of the wrong size raises `ValueError` before the call.
Arguments are Python floats and integers.

## Accuracy

The validation report checks each function at f64 and at f32.
Route O compares the results with mpmath at 60 digits, and route S checks the mathematics of route O independently.
Route X is a coarse trajectory check with numpy or SciPy.
Each row accepts `k * eps * scale`.
The checks measure agreement with the specified operations, not long-run energy conservation or speed.
Read the [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-nbody` (https://crates.io/crates/ricemath-nbody).
The [Python guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
