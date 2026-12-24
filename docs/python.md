# Python package

## Install

```sh
pip install pyrmathnbody
```

```python
import pyrmathnbody
```

The package needs Python 3.11 or later. `.github/workflows/wheels.yml` builds the wheels with maturin for
Linux (x86_64 and aarch64, manylinux and musllinux), macOS (x86_64 and arm64) and Windows (x64).
A wheel has no runtime dependency.

To build from source, install maturin and run `cd python && maturin build --release --locked --out ../target/wheels`.

The wheel uses the compiled pyo3 module `pyrmathnbody._native_pyo3` (one abi3 module for
CPython 3.11 and later); it needs no compiler and no other package. `import pyrmathnbody` uses
that module when it is present. Without it (for example `PYTHONPATH=python` in the repository),
the package uses the ctypes layer over the C library. Both layers give the same public names,
signatures, error classes and result bits; `pyrmathnbody.BACKEND` is the layer in use.

## pyo3 module and ctypes layer

The pyo3 module (`python/pyo3`) calls the Rust core directly and has a smaller call overhead.
The ctypes layer uses only the standard library and loads the C library of
[docs/c-api.md](c-api.md). Every result has the bits of the Rust core in both layers.

## Setup

1. Build the C library: `cargo build --release -p ricemath-nbody-capi`.
2. Make the package importable: `PYTHONPATH=python`.
3. Without the pyo3 module, the ctypes layer loads, in this order: the full path in `RICEMATH_NBODY_LIB`, the library in
   `_lib/` next to `_native.py` (installed wheel), then `target/release/libricemath_nbody_capi.so`
   (`.dylib` or `.dll` on other systems).
4. Build a wheel (maturin, abi3 pyo3 module and the ctypes layer):
   `cd python && maturin build --release --locked --out ../target/wheels`.

## API

Every function exists in f64 and f32; the f32 name has the suffix `_f32`
(for example `energy_f32`). Body arrays are sequences of three-value sequences.
Writable arrays are updated in place and the function returns `None`.

| Function                       | C function                              | Result                                |
| ------------------------------ | --------------------------------------- | ------------------------------------- |
| `accelerations`                | `rm_nbody_accelerations`                | in place (`acc`)                      |
| `energy`                       | `rm_nbody_energy`                       | float                                 |
| `closest_pair`                 | `rm_nbody_closest_pair`                 | `(i, j, distance)`                    |
| `linear_closest_approach`      | `rm_nbody_linear_closest_approach`      | `[time, distance]`                    |
| `kick`                         | `rm_nbody_kick`                         | in place (`vel`)                      |
| `drift`                        | `rm_nbody_drift`                        | in place (`pos`)                      |
| `add`                          | `rm_nbody_add`                          | 3 floats                              |
| `sub`                          | `rm_nbody_sub`                          | 3 floats                              |
| `scale`                        | `rm_nbody_scale`                        | 3 floats                              |
| `dot`                          | `rm_nbody_dot`                          | float                                 |
| `cross`                        | `rm_nbody_cross`                        | 3 floats                              |
| `norm`                         | `rm_nbody_norm`                         | float                                 |
| `linear_collision_time`        | `rm_nbody_linear_collision_time`        | float, or `None`                      |
| `merge_pair`                   | `rm_nbody_merge_pair`                   | `(mu, pos, vel)`                      |
| `changeover_weight`            | `rm_nbody_changeover_weight`            | float                                 |
| `changeover_weight_derivative` | `rm_nbody_changeover_weight_derivative` | float                                 |
| `mutual_hill_radius`           | `rm_nbody_mutual_hill_radius`           | float                                 |
| `suzuki4`                      | `rm_nbody_suzuki4`                      | in place                              |
| `suzuki6`                      | `rm_nbody_suzuki6`                      | in place                              |
| `yoshida4`                     | `rm_nbody_yoshida4`                     | in place                              |
| `triple_jump6`                 | `rm_nbody_triple_jump6`                 | in place                              |
| `triple_jump8`                 | `rm_nbody_triple_jump8`                 | in place                              |
| `momentum`                     | `rm_nbody_momentum`                     | 3 floats                              |
| `angular_momentum`             | `rm_nbody_angular_momentum`             | 3 floats                              |
| `center_of_mass`               | `rm_nbody_center_of_mass`               | `[position, velocity]`                |
| `to_center_of_mass_frame`      | `rm_nbody_to_center_of_mass_frame`      | in place                              |
| `moment_of_inertia`            | `rm_nbody_moment_of_inertia`            | float                                 |
| `moment_of_inertia_rate`       | `rm_nbody_moment_of_inertia_rate`       | float                                 |
| `inertia_tensor`               | `rm_nbody_inertia_tensor`               | 3 rows of 3 floats                    |
| `to_jacobi`                    | `rm_nbody_to_jacobi`                    | in place (`out_pos`, `out_vel`)       |
| `from_jacobi`                  | `rm_nbody_from_jacobi`                  | in place (`out_pos`, `out_vel`)       |
| `kepler_drift`                 | `rm_nbody_kepler_drift`                 | `[position, velocity]`                |
| `wisdom_holman`                | `rm_nbody_wisdom_holman`                | in place                              |
| `leapfrog_kdk`                 | `rm_nbody_leapfrog_kdk`                 | in place                              |
| `leapfrog_dkd`                 | `rm_nbody_leapfrog_dkd`                 | in place                              |
| `leapfrog_kdk_compensated`     | `rm_nbody_leapfrog_kdk_compensated`     | in place (`corr` is `(pos_c, vel_c)`) |
| `min_free_fall_time`           | `rm_nbody_min_free_fall_time`           | float                                 |
| `min_crossing_time`            | `rm_nbody_min_crossing_time`            | float                                 |
| `hill_radius`                  | `rm_nbody_hill_radius`                  | float                                 |
| `virial_ratio`                 | `rm_nbody_virial_ratio`                 | float                                 |
| `pair_semi_major_axis`         | `rm_nbody_pair_semi_major_axis`         | float                                 |
| `pair_eccentricity`            | `rm_nbody_pair_eccentricity`            | float                                 |
| `min_pair_period`              | `rm_nbody_min_pair_period`              | float                                 |

Error classes: `NbodyError` is the base class. `InvalidInputError` (also a `ValueError`),
`NoValueError`, `NullPointerError`, `PanicError` and `UnknownError` follow the status
kind of the C library. `LibraryNotFoundError` is raised at import when the library
cannot be loaded. Fields of an error: `status` (the C code), `position` (the zero-based
C argument, or `None`), `name` (the argument name, or an empty string), `reason`, and
`detail` (the C record with `code`, `field`, `reason` and the other fields).
Wrong vector sizes raise `ValueError` before the C call.

## Threads

Calls from several threads are safe. The C library keeps no state, each call makes its
own detail struct and its own buffers, and `ctypes` releases the interpreter lock during
the C call. `python/tests/test_threads.py` runs every function from 8 threads and compares
with the serial run.

## Equal bits

The package copies each argument into a C buffer and returns the C result without any
other arithmetic, so the bits equal those of the Rust core. `python/tests/test_replay.py`
replays every row of the native fixture run and compares result bits, status and detail field.

## Example

`python/examples/example.py` prints the same lines as the C example. The test
`python/tests/test_example.py` runs it and compares its output with this block, and this
block with the C example block of [docs/c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->

```text
energy -0.0525
angular_momentum 0 0 0.3
min_free_fall_time 1
energy_after -0.0524999999393931 relative_change -1.154e-09
closest_pair 0 1 1.23409370978601
energy_f32 -0.0525
hill_radius code 513 kind 1 invalid_input input 1 field e
```

## Numbers with an uncertainty

Plain calls do not change. `hill_radius`, `mutual_hill_radius`, `changeover_weight` and
`changeover_weight_derivative` also accept any object with the attributes `nominal` and `std_dev`
in any argument, mixed with plain numbers. The package does not import such a package.

```python
nb.hill_radius(1.0, 0.1, 1e-3, 1.0)                    # plain call
nb.hill_radius(U(1.0, 0.01), U(0.1, 0.01), 1e-3, 1.0)  # uncertain call, U(value, std_dev)
```

The result is made with the operators of your objects, so the correlation of inputs that you use
in several calls is kept. An input within 2 standard deviations of its limit gives the result and
a `NearLimitWarning` that names the input. A negative, infinite or NaN `std_dev` raises
`InvalidInputError`. Array inputs of the batch functions do not take uncertain numbers.
