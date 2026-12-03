# C library

`capi/` is a thin layer over the Rust crate. It has no formula of its own:
each result has the bits of the Rust result for the same inputs and precision.
It keeps no state and allocates no memory; the caller supplies all arrays.
The C library is not published.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-nbody-capi
```

For a C program `prog.c`, include `ricemath_nbody.h`. On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm
./a.out
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_nbody_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

For a microcontroller with the Rust target installed, build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-nbody-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link it with your firmware and target runtime. This freestanding library contains a
panic handler that loops. Link only one Rust static library into the final image.

The header [capi/include/ricemath_nbody.h](../capi/include/ricemath_nbody.h) is generated
from the C exports, including the error-detail layout:

```sh
python3 -I tools/gen_capi.py
```

The gate checks that the committed header equals the generated header.

## Names, arrays and units

`rm_nbody_<function>` uses `double` (`f64`); append `_f32` for `float` (`f32`).
Arguments follow the Rust function's order. Each body array is followed by its
`size_t` length in bodies, including work and Jacobi output arrays. Fixed vectors
and scalar outputs have no length argument. Rust return values become output
pointers; every fallible function ends with an optional `rm_nbody_error_detail *`.
Use the generated header for the complete declarations.

`mu` has one value per body. Positions, velocities, accelerations and Jacobi arrays
have three consecutive values per body in `x y z` order. For example, two positions
occupy six values and use `pos_len = 2`. System arrays must be nonempty and have
matching body counts. The caller owns every array and must provide aligned pointers
valid for the stated sizes. A changed array may not overlap another array of the
same call. Read-only inputs may overlap. Arrays changed in place retain what the
Rust function left in them, including after an error.

Use one consistent unit set, as in [PLAN.md](../PLAN.md): length `L`, time `t`,
`mu = G m` in `L³/t²`, position and softening in `L`, velocity in `L/t` and
acceleration in `L/t²`. Energy, momentum and angular momentum are `G` times the
physical quantities, in `L⁵/t⁴`, `L⁴/t³` and `L⁵/t³` respectively. Divide by your
`G` to recover physical quantities. Eccentricity and virial ratio are dimensionless.
The library does not convert units.

## Functions

The table and additional exports below cover all 34 functions by Rust module. Names omit `rm_nbody_` and the
optional `_f32`. Body-array lengths are implicit in this table only. Every row
also takes the final `detail` pointer and returns an `int32_t` status code.
`out` denotes caller-owned output storage, not a returned pointer.

| Module | Function | Arguments before detail | Outputs on success |
|---|---|---|---|
| gravity | `accelerations` | mu, pos, softening, acc | acc: one acceleration vector per body |
| gravity | `energy` | mu, pos, vel, softening, out | out: scaled total energy |
| invariants | `momentum` | mu, vel, out | out: three scaled momentum components |
| invariants | `angular_momentum` | mu, pos, vel, out | out: three scaled angular momentum components |
| invariants | `center_of_mass` | mu, pos, vel, out_pos, out_vel | Two three-component vectors |
| invariants | `to_center_of_mass_frame` | mu, pos, vel | pos and vel shifted in place |
| leapfrog | `leapfrog_kdk` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc is work storage |
| leapfrog | `leapfrog_dkd` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc is work storage |
| composition | `yoshida4` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc is work storage |
| composition | `triple_jump6` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc is work storage |
| composition | `triple_jump8` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc is work storage |
| jacobi | `to_jacobi` | mu, pos, vel, out_pos, out_vel | Jacobi position and velocity arrays |
| jacobi | `from_jacobi` | mu, pos, vel, out_pos, out_vel | Body position and velocity arrays |
| encounter | `closest_pair` | pos, out_i, out_j, out_distance | Two size_t indices and a distance |
| encounter | `linear_closest_approach` | r1, v1, r2, v2, dt, out | out: two values, time then distance |
| timescales | `min_free_fall_time` | mu, pos, out | out: minimum pair free-fall time |
| timescales | `min_crossing_time` | pos, vel, out | out: minimum pair crossing time |
| timescales | `hill_radius` | a, e, mu_body, mu_central, out | out: Hill radius at periapsis |
| timescales | `virial_ratio` | mu, pos, vel, softening, out | out: virial ratio |

The seven integrators take a `uint32_t steps` and a finite `dt` (zero or negative
is allowed). `acc` has one vector per body. Jacobi outputs have one vector per
body; center-of-mass outputs each have only three values. The four inputs of
`linear_closest_approach` each have three values; its `dt` must be nonnegative.
See the [Rust function guide](guide/index.md) for domains and methods.

## Status codes and outputs

A return code is `kind + 256 * (k + 1)` when an input is identified, where `k` is
its zero-based position in the C argument list. Each length argument counts.
When no input is identified, the code is just `kind`.

| Kind | Constant | Stable name | Meaning |
|---|---|---|---|
| 0 | `RM_NBODY_OK` | `ok` | Success |
| 1 | `RM_NBODY_INVALID_INPUT` | `invalid_input` | Invalid core input or overlapping changed array |
| 2 | `RM_NBODY_NO_VALUE` | `no_value` | Valid inputs have no finite result |
| 3 | `RM_NBODY_NULL_POINTER` | `null_pointer` | Required pointer is null |
| 4 | `RM_NBODY_PANIC` | `panic` | A core panic was caught with std enabled |
| 5 | `RM_NBODY_UNKNOWN_ERROR` | `unknown_error` | A core error variant unknown to this version |

`rm_nbody_error_kind(code)` extracts the kind; `rm_nbody_error_kind_name(code)`
returns its static name (or `unknown` for an unrecognized kind). Kind numbers and
names are stable for bindings in other languages. For example, `hill_radius` with
`e = 1` gives 513: kind 1 at position 1. Length arguments mean that `acc` in
`accelerations` is position 5, so an error identifying it gives 1537.

Scalar and fixed-vector outputs are written only on success. Arrays changed in
place, including work arrays, can be partly changed on error. Null pointers are
rejected even at length zero, except for `detail`. Changed-array overlaps give
`invalid_input`; invalid addresses, alignment and buffer sizes are the caller's
responsibility. Validation checks null pointers, then overlaps, then makes slices
and calls the core. Successful outputs precede the detail write and return code.
With `std`, a caught core panic becomes kind 4; without it there is no panic
recovery, and the freestanding panic handler loops.

There is no global or thread-local error state. Calls with separate mutable arrays
and separate detail structs may run concurrently. `rm_nbody_version()` returns a
static, NUL-terminated version string. Version and kind-name strings must not be
freed. These three helper functions take no detail pointer.

## Error details

The final argument of every fallible function is caller-owned
`rm_nbody_error_detail *detail`; `NULL` is allowed. It has size 208 bytes on every
target, with this layout:

| Member | C type | Byte offset |
|---|---|---|
| code | int32_t | 0 |
| set | uint32_t | 4 |
| expected | uint64_t | 8 |
| found | uint64_t | 16 |
| index | uint64_t | 24 |
| expected_value | double | 32 |
| found_value | double | 40 |
| field | char[32] | 48 |
| reason | char[128] | 80 |

`code` equals the returned code. `set` indicates which numeric fields are valid:

| Bit constant | Value | Numeric field |
|---|---|---|
| `RM_NBODY_DETAIL_EXPECTED` | 1 | expected |
| `RM_NBODY_DETAIL_FOUND` | 2 | found |
| `RM_NBODY_DETAIL_INDEX` | 4 | index |
| `RM_NBODY_DETAIL_EXPECTED_VALUE` | 8 | expected_value |
| `RM_NBODY_DETAIL_FOUND_VALUE` | 16 | found_value |

This version sets none of these bits, so `set` and all numeric context fields are
zero, also on error. `field` is the core field name; the status code identifies
the C argument position. `reason` holds the core error text. For C validation it
is `the pointer is null` or `the array overlaps another array argument`; for a
caught panic it is `the library had an internal error`. A reason or field can be
empty when unavailable. Both strings are NUL-terminated UTF-8, truncated at a
character boundary if needed, with the remaining bytes zero-filled.

On success the entire struct is zero. Use one struct for each call in progress.
It must be aligned, writable and must not overlap another argument; this detail
overlap is not checked.

## Example

Source: [capi/examples/example.c](../capi/examples/example.c). It uses the `binary`
system in `tests/fixtures/systems.tsv`, integrates 100 steps with `dt = 0.01`, and
prints a separate f32 energy calculation of the initial state. The relative energy
change is `(energy_after - energy_before) / energy_before`. The gate builds it
with both static and shared linking and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
energy -0.0525
angular_momentum 0 0 0.3
min_free_fall_time 1
energy_after -0.0524999999393931 relative_change -1.154e-09
closest_pair 0 1 1.23409370978601
energy_f32 -0.0525
hill_radius code 513 kind 1 invalid_input input 1 field e
```

## Additional stage, vector and encounter exports

The f64 and f32 exports also cover `kick(vel, acc, h)`, `drift(pos, vel, h)`,
`add(a, b)`, `sub(a, b)`, `scale(s, a)`, `dot(a, b)`, `cross(a, b)`, and `norm(a)`.
Stages update paired entries up to the shorter length; vectors have three components. Neither checks finite values.
Pointer and overlap checks still apply. Vector results use three-component `out`; dot and norm use scalar `out`.

`suzuki4` and `suzuki6` use the same arguments and output rules as the other integrators.
`changeover_weight(r, r_crit)`, `changeover_weight_derivative(r, r_crit)` and
`mutual_hill_radius(a1, a2, mu1, mu2, mu_central)` write one scalar `out`.
`linear_collision_time(r1, v1, r2, v2, radius_sum, dt)` writes `size_t out_present`
(0 or 1) followed by scalar `out` (zero when absent).
`merge_pair(mu1, r1, v1, mu2, r2, v2)` writes seven components to `out`: combined mu,
then three-component position and velocity. All these exports finish with caller-owned `detail`.

The inertia and pair-element functions also have both precisions. `inertia_tensor`
writes nine row-major values; `kepler_drift` writes position followed by velocity
(six values). `wisdom_holman` accepts separate `acc`, `jpos` and `jvel` work arrays.
`leapfrog_kdk_compensated` accepts separate `pos_c` and `vel_c` correction arrays,
each followed by its body count. They retain the core state on failure.
