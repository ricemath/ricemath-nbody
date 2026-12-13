# C library of ricemath-nbody, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

The C library is a thin layer over the Rust crate. It has no formula of its own: each result has the bits of the Rust result for the same inputs and precision. It keeps no state and allocates no memory. The caller supplies all arrays. The header also works in C++: it has an `extern "C"` block.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout of the repository. You need a Rust toolchain and a C compiler.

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

- The header is `capi/include/ricemath_nbody.h`. Include it with `#include "ricemath_nbody.h"`.
- The library needs a C99 compiler. The tests run it on Linux.
- The library is version 0.1.1.

## Quick start

This program makes a result. Build it as shown in the section Install.

```c
#include "ricemath_nbody.h"
#include <stdio.h>

int main(void) {
    const double mu[2] = {1, 0.1};
    const double pos[6] = {0, 0, 0, 1, 0, 0};
    const double vel[6] = {0, 0, 0, 0, 1, 0};
    double energy = 0;
    double angular[3] = {0};
    if (rm_nbody_energy(mu, 2, pos, 2, vel, 2, 0, &energy, NULL) != 0) { return 1; }
    if (rm_nbody_angular_momentum(mu, 2, pos, 2, vel, 2, angular, NULL) != 0) { return 1; }
    printf("energy %.15g\n", energy);
    printf("angular_momentum %.15g %.15g %.15g\n", angular[0], angular[1], angular[2]);
    return 0;
}
```

It prints:

```text
energy -0.05
angular_momentum 0 0 0.1
```

This program shows an error:

```c
#include "ricemath_nbody.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    double radius = 0;
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_hill_radius(1, 1, 0.1, 1, &radius, &detail);
    printf("code %" PRId32 " kind %" PRId32 " %s input %" PRId32 " field %s\n",
           code, rm_nbody_error_kind(code), rm_nbody_error_kind_name(code), code / 256 - 1, detail.field);
    return 0;
}
```

It prints:

```text
code 513 kind 1 invalid_input input 1 field e
```

## Functions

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

Use one consistent unit set, : length `L`, time `t`,
`mu = G m` in `L³/t²`, position and softening in `L`, velocity in `L/t` and
acceleration in `L/t²`. Energy, momentum and angular momentum are `G` times the
physical quantities, in `L⁵/t⁴`, `L⁴/t³` and `L⁵/t³` respectively. Divide by your
`G` to recover physical quantities. Eccentricity and virial ratio are dimensionless.
The library does not convert units.

Each function has the name `rm_nbody_<function>` for `double` and `rm_nbody_<function>_f32` for `float`. Each function returns an `int32_t` status code. Each example below runs in `main`, and each starts from these values:

```c
double mu[2] = {1, 0.1};                  /* two bodies: mass times G */
double pos[6] = {0, 0, 0, 1, 0, 0};       /* body 0 at the origin, body 1 at x = 1 */
double vel[6] = {0, 0, 0, 0, 1, 0};       /* body 1 moves along y */
double acc[6] = {0, 0, 0, 0, 0, 0};
double out[9] = {0};
double out_pos[6] = {0}, out_vel[6] = {0};
double jpos[6] = {0}, jvel[6] = {0}, pos_c[6] = {0}, vel_c[6] = {0};
double a[3] = {1, 2, 3}, b[3] = {4, 5, 6};
double r1[3] = {0, 0, 0}, v1[3] = {1, 0, 0}, r2[3] = {5, 0, 0}, v2[3] = {-1, 0, 0};
double dr[3] = {1, 0, 0}, dv[3] = {0, 1, 0};
double kpos[3] = {1, 0, 0}, kvel[3] = {0, 1, 0};
double dist = 0;
size_t i = 0, j = 0, present = 0;
int32_t code = 0;
```

- [`accelerations`](#accelerations): Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are.
- [`energy`](#energy): Tells you the total energy of the system: the motion energy plus the pull energy.
- [`momentum`](#momentum): Tells you the total push of the system in each direction.
- [`angular_momentum`](#angular_momentum): Tells you how much the system spins about the origin.
- [`center_of_mass`](#center_of_mass): Tells you the balance point of the system and how fast it moves.
- [`to_center_of_mass_frame`](#to_center_of_mass_frame): Moves the system so that its balance point sits at the origin and does not move.
- [`min_free_fall_time`](#min_free_fall_time): Tells you the shortest time in which two bodies would fall together.
- [`min_crossing_time`](#min_crossing_time): Tells you the shortest time in which two bodies would reach each other at their present speeds.
- [`hill_radius`](#hill_radius): Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- [`virial_ratio`](#virial_ratio): Tells you whether a system is in balance.
- [`leapfrog_kdk`](#leapfrog_kdk): Moves the bodies forward in time with a simple, steady method.
- [`leapfrog_dkd`](#leapfrog_dkd): Moves the bodies forward in time with a simple, steady method.
- [`yoshida4`](#yoshida4): Moves the bodies forward with a more exact method.
- [`triple_jump6`](#triple_jump6): Moves the bodies forward with a still more exact method, at more work for each step.
- [`triple_jump8`](#triple_jump8): Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- [`to_jacobi`](#to_jacobi): Describes each body relative to the group of bodies before it.
- [`from_jacobi`](#from_jacobi): Turns the Jacobi coordinates back into the position and velocity of each body.
- [`closest_pair`](#closest_pair): Tells you which two bodies are nearest to each other.
- [`linear_closest_approach`](#linear_closest_approach): Tells you when two bodies pass closest, when you let them fly straight.
- [`kick`](#kick): Changes each velocity by the pull times a time span.
- [`drift`](#drift): Moves each body by its velocity times a time span.
- [`add`](#add): Adds two vectors of three parts.
- [`sub`](#sub): Subtracts one vector of three parts from another.
- [`scale`](#scale): Multiplies a vector of three parts by a number.
- [`dot`](#dot): Gives the dot product of two vectors of three parts.
- [`cross`](#cross): Gives the cross product of two vectors of three parts.
- [`norm`](#norm): Gives the length of a vector of three parts.
- [`linear_collision_time`](#linear_collision_time): Tells you when two balls first touch, when you let them fly straight.
- [`merge_pair`](#merge_pair): Joins two bodies into one and keeps the total mass and the total push.
- [`changeover_weight`](#changeover_weight): Tells you how much of a force to treat as a close force and how much as a far force.
- [`changeover_weight_derivative`](#changeover_weight_derivative): Tells you how fast `changeover_weight` changes with distance.
- [`mutual_hill_radius`](#mutual_hill_radius): Tells you how close two planets must be before their pull on each other matters more than the star.
- [`suzuki4`](#suzuki4): Moves the bodies forward with a fourth-order method of another family.
- [`suzuki6`](#suzuki6): Moves the bodies forward with a sixth-order method of the Suzuki family.
- [`moment_of_inertia`](#moment_of_inertia): Tells you how spread out the mass is around the balance point.
- [`moment_of_inertia_rate`](#moment_of_inertia_rate): Tells you how fast the spread of the mass changes.
- [`inertia_tensor`](#inertia_tensor): Tells you the shape of the mass cloud as a 3 by 3 table.
- [`kepler_drift`](#kepler_drift): Tells you where two bodies are after some time, when only their own pull counts.
- [`wisdom_holman`](#wisdom_holman): Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps.
- [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated): Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs.
- [`pair_semi_major_axis`](#pair_semi_major_axis): Tells you the size of the orbit of two bodies.
- [`pair_eccentricity`](#pair_eccentricity): Tells you how stretched the orbit of two bodies is.
- [`min_pair_period`](#min_pair_period): Tells you the shortest orbit time among the bound pairs.

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:**

```c
int32_t rm_nbody_accelerations(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double softening, double *acc, size_t acc_len, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The pull on each body, written into `acc`, in length per time². The values go to: `acc` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_accelerations_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_accelerations(mu, 2, pos, 2, 0, acc, 2, NULL);
printf("code %d\n", (int)code);
printf("acc %.15g %.15g %.15g %.15g %.15g %.15g\n", acc[0], acc[1], acc[2], acc[3], acc[4], acc[5]);
```

```text
code 0
acc 0.1 0 0 -1 0 0
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:**

```c
int32_t rm_nbody_energy(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double softening, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_energy_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_energy(mu, 2, pos, 2, vel, 2, 0, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out -0.05
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:**

```c
int32_t rm_nbody_momentum(const double *mu, size_t mu_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³. The values go to: `out` (3 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_momentum_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_momentum(mu, 2, vel, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
code 0
out 0 0.1 0
```

- **Method:** Adds the mass times the velocity of every body.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:**

```c
int32_t rm_nbody_angular_momentum(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³. The values go to: `out` (3 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_angular_momentum_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_angular_momentum(mu, 2, pos, 2, vel, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
code 0
out 0 0 0.1
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:**

```c
int32_t rm_nbody_center_of_mass(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out_pos, double *out_vel, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out_pos` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_vel` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Two triples: the balance point, then its velocity. The values go to: `out_pos` (3 values), `out_vel` (3 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_center_of_mass_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_center_of_mass(mu, 2, pos, 2, vel, 2, out_pos, out_vel, NULL);
printf("code %d\n", (int)code);
printf("out_pos %.15g %.15g %.15g\n", out_pos[0], out_pos[1], out_pos[2]);
printf("out_vel %.15g %.15g %.15g\n", out_vel[0], out_vel[1], out_vel[2]);
```

```text
code 0
out_pos 0.0909090909090909 0 0
out_vel 0 0.0909090909090909 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:**

```c
int32_t rm_nbody_to_center_of_mass_frame(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the shifted values. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_to_center_of_mass_frame_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_to_center_of_mass_frame(mu, 2, pos, 2, vel, 2, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos -0.0909090909090909 0 0 0.909090909090909 0 0
vel 0 -0.0909090909090909 0 0 0.909090909090909 0
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:**

```c
int32_t rm_nbody_min_free_fall_time(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One time. It is 0 when two bodies sit at the same place. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_min_free_fall_time_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_min_free_fall_time(mu, 2, pos, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.953462589245592
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:**

```c
int32_t rm_nbody_min_crossing_time(const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list holds at least one body. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `pos`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One time. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_min_crossing_time_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_min_crossing_time(pos, 2, vel, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 1
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:**

```c
int32_t rm_nbody_hill_radius(double a, double e, double mu_body, double mu_central, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | none | the orbit size (semi-major axis) | It is finite and above 0. |
| `e` | `double` | none | the orbit shape (eccentricity) | It is finite, at least 0 and below 1. |
| `mu_body` | `double` | none | the body mass times `G` | It is finite and at least 0. |
| `mu_central` | `double` | none | the central mass times `G` | It is finite and above 0. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One length. It is 0 for a body with no mass. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, or one is outside its range. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_hill_radius_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_hill_radius(1, 0.1, 0.1, 1, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.289646815381689
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
- **Call:**

```c
int32_t rm_nbody_virial_ratio(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double softening, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number without unit. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_virial_ratio_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_virial_ratio(mu, 2, pos, 2, vel, 2, 0, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 1
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:**

```c
int32_t rm_nbody_leapfrog_kdk(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_leapfrog_kdk_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_leapfrog_kdk(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499669828062429 1.64986565457944e-05 0 0.995003301719376 0.0998350134345421 0
vel 0.0099865901090858 0.000499924533586297 0 -0.099865901090858 0.995000754664137 0
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:**

```c
int32_t rm_nbody_leapfrog_dkd(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_leapfrog_dkd_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_leapfrog_dkd(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499651113287473 1.67476993346234e-05 0 0.995003488867125 0.0998325230066538 0
vel 0.00998641693556648 0.000499898358161282 0 -0.0998641693556648 0.995001016418387 0
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:**

```c
int32_t rm_nbody_yoshida4(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_yoshida4_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_yoshida4(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.00049966652726567 1.66650044730988e-05 0 0.995003334727343 0.099833349955269 0
vel 0.00998665844723784 0.000499916318632876 0 -0.0998665844723784 0.995000836813671 0
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:**

```c
int32_t rm_nbody_triple_jump6(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_triple_jump6_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_triple_jump6(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499666530609504 1.66649950797317e-05 0 0.995003334693905 0.0998333500492027 0
vel 0.00998665850439793 0.00049991632206371 0 -0.0998665850439793 0.995000836779363 0
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:**

```c
int32_t rm_nbody_triple_jump8(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_triple_jump8_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_triple_jump8(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499666530610806 1.66649950776188e-05 0 0.995003334693893 0.0998333500492238 0
vel 0.0099866585044219 0.000499916322065047 0 -0.099866585044219 0.995000836779349 0
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:**

```c
int32_t rm_nbody_to_jacobi(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out_pos, size_t out_pos_len, double *out_vel, size_t out_vel_len, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out_pos` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_pos_len` | `size_t` | bodies | the number of bodies in `out_pos` | at least 1; the same for all arrays |
| `out_vel` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_vel_len` | `size_t` | bodies | the number of bodies in `out_vel` | at least 1; the same for all arrays |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system. The values go to: `out_pos` (6 values), `out_vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_to_jacobi_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_to_jacobi(mu, 2, pos, 2, vel, 2, out_pos, 2, out_vel, 2, NULL);
printf("code %d\n", (int)code);
printf("out_pos %.15g %.15g %.15g %.15g %.15g %.15g\n", out_pos[0], out_pos[1], out_pos[2], out_pos[3], out_pos[4], out_pos[5]);
printf("out_vel %.15g %.15g %.15g %.15g %.15g %.15g\n", out_vel[0], out_vel[1], out_vel[2], out_vel[3], out_vel[4], out_vel[5]);
```

```text
code 0
out_pos 0.0909090909090909 0 0 1 0 0
out_vel 0 0.0909090909090909 0 0 1 0
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:**

```c
int32_t rm_nbody_from_jacobi(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out_pos, size_t out_pos_len, double *out_vel, size_t out_vel_len, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | none | the Jacobi positions from `to_jacobi` | Not null. The caller owns it. `vel`: the Jacobi velocities. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | none | vel | Not null. The caller owns it. finite |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out_pos` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_pos_len` | `size_t` | bodies | the number of bodies in `out_pos` | at least 1; the same for all arrays |
| `out_vel` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_vel_len` | `size_t` | bodies | the number of bodies in `out_vel` | at least 1; the same for all arrays |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `out_pos` and `out_vel` hold the body coordinates. The values go to: `out_pos` (6 values), `out_vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_from_jacobi_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_from_jacobi(mu, 2, pos, 2, vel, 2, out_pos, 2, out_vel, 2, NULL);
printf("code %d\n", (int)code);
printf("out_pos %.15g %.15g %.15g %.15g %.15g %.15g\n", out_pos[0], out_pos[1], out_pos[2], out_pos[3], out_pos[4], out_pos[5]);
printf("out_vel %.15g %.15g %.15g %.15g %.15g %.15g\n", out_vel[0], out_vel[1], out_vel[2], out_vel[3], out_vel[4], out_vel[5]);
```

```text
code 0
out_pos -0.0909090909090909 0 0 0.909090909090909 0 0
out_vel 0 -0.0909090909090909 0 0 0.909090909090909 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:**

```c
int32_t rm_nbody_closest_pair(const double *pos, size_t pos_len, size_t *out_i, size_t *out_j, double *out_distance, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list holds at least two bodies. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `out_i` | `size_t *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_j` | `size_t *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out_distance` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie. The values go to: `out_i`, `out_j` (`size_t` indices) and `out_distance`.
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, or there are fewer than two bodies, or the distance is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_closest_pair_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_closest_pair(pos, 2, &i, &j, &dist, NULL);
printf("code %d\n", (int)code);
printf("pair %zu %zu %.15g\n", i, j, dist);
```

```text
code 0
pair 0 1 1
```

- **Method:** Compares the squared distance of every pair.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
- **Call:**

```c
int32_t rm_nbody_linear_closest_approach(const double *r1, const double *v1, const double *r2, const double *v2, double dt, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `const double *` | none | the positions of the two bodies | Not null. The caller owns it. Each is finite. |
| `v1` | `const double *` | none | their velocities | Not null. The caller owns it. Each is finite. |
| `r2` | `const double *` | none | the positions of the two bodies | Not null. The caller owns it. Each is finite. |
| `v2` | `const double *` | none | their velocities | Not null. The caller owns it. Each is finite. |
| `dt` | `double` | none | the length of time to look at | It is finite and at least 0. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Two numbers: the time of the closest pass, and the distance then. The values go to: `out` (2 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, `dt` is below 0, or the result is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_linear_closest_approach_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_linear_closest_approach(r1, v1, r2, v2, 10, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g\n", out[0], out[1]);
```

```text
code 0
out 2.5 0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `kick`

- **In plain words:** Changes each velocity by the pull times a time span.
- **Call:**

```c
int32_t rm_nbody_kick(double *vel, size_t vel_len, const double *acc, size_t acc_len, double h, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vel` | `double *` | none | vel | Not null. The caller owns it. The function changes it. finite |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `const double *` | as `pos` | a work list, one `[x, y, z]` triple for each body | Not null. The caller owns it. as long as `pos` |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `h` | `double` | time | the time span | finite |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The new velocity of each body. The values go to: `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list is too short, or a value is not a number. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_kick_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_kick(vel, 2, acc, 2, 0.1, NULL);
printf("code %d\n", (int)code);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
vel 0 0 0 0 1 0
```

- **Method:** Adds `acc * h` to each velocity.

### `drift`

- **In plain words:** Moves each body by its velocity times a time span.
- **Call:**

```c
int32_t rm_nbody_drift(double *pos, size_t pos_len, const double *vel, size_t vel_len, double h, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pos` | `double *` | none | pos | Not null. The caller owns it. The function changes it. finite |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | none | vel | Not null. The caller owns it. finite |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `h` | `double` | time | the time span | finite |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The new position of each body. The values go to: `pos` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list is too short, or a value is not a number. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_drift_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_drift(pos, 2, vel, 2, 0.1, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
```

```text
code 0
pos 0 0 0 1 0.1 0
```

- **Method:** Adds `vel * h` to each position.

### `add`

- **In plain words:** Adds two vectors of three parts.
- **Call:**

```c
int32_t rm_nbody_add(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | none | the vector | Not null. The caller owns it. three parts, finite |
| `b` | `const double *` | none | the second vector | Not null. The caller owns it. three parts, finite |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The sum, three parts. The values go to: `out` (3 values).
- **Errors:** returns a status code that is not 0. Cause: A list does not have three parts. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_add_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_add(a, b, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
code 0
out 5 7 9
```

- **Method:** Adds the parts one by one.

### `sub`

- **In plain words:** Subtracts one vector of three parts from another.
- **Call:**

```c
int32_t rm_nbody_sub(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | none | the vector | Not null. The caller owns it. three parts, finite |
| `b` | `const double *` | none | the second vector | Not null. The caller owns it. three parts, finite |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The difference, three parts. The values go to: `out` (3 values).
- **Errors:** returns a status code that is not 0. Cause: A list does not have three parts. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_sub_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_sub(a, b, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
code 0
out -3 -3 -3
```

- **Method:** Subtracts the parts one by one.

### `scale`

- **In plain words:** Multiplies a vector of three parts by a number.
- **Call:**

```c
int32_t rm_nbody_scale(double s, const double *a, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` | none | the factor | finite |
| `a` | `const double *` | none | the vector | Not null. The caller owns it. three parts, finite |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The scaled vector, three parts. The values go to: `out` (3 values).
- **Errors:** returns a status code that is not 0. Cause: A list does not have three parts. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_scale_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_scale(2, a, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
code 0
out 2 4 6
```

- **Method:** Multiplies each part by `s`.

### `dot`

- **In plain words:** Gives the dot product of two vectors of three parts.
- **Call:**

```c
int32_t rm_nbody_dot(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | none | the vector | Not null. The caller owns it. three parts, finite |
| `b` | `const double *` | none | the second vector | Not null. The caller owns it. three parts, finite |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A list does not have three parts. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_dot_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_dot(a, b, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 32
```

- **Method:** Adds the products of the parts.

### `cross`

- **In plain words:** Gives the cross product of two vectors of three parts.
- **Call:**

```c
int32_t rm_nbody_cross(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | none | the vector | Not null. The caller owns it. three parts, finite |
| `b` | `const double *` | none | the second vector | Not null. The caller owns it. three parts, finite |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). A vector of three parts, at right angles to both inputs. The values go to: `out` (3 values).
- **Errors:** returns a status code that is not 0. Cause: A list does not have three parts. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_cross_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_cross(a, b, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g\n", out[0], out[1], out[2]);
```

```text
code 0
out -3 6 -3
```

- **Method:** Uses the standard cross product formula.

### `norm`

- **In plain words:** Gives the length of a vector of three parts.
- **Call:**

```c
int32_t rm_nbody_norm(const double *a, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const double *` | none | the vector | Not null. The caller owns it. three parts, finite |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number, at least 0. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A list does not have three parts. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_norm_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_norm(a, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 3.74165738677394
```

- **Method:** Takes the square root of the dot product of the vector with itself.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:**

```c
int32_t rm_nbody_linear_collision_time(const double *r1, const double *v1, const double *r2, const double *v2, double radius_sum, double dt, size_t *out_present, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `const double *` | none | the positions of the centres | Not null. The caller owns it. Each is finite. |
| `v1` | `const double *` | none | their velocities | Not null. The caller owns it. Each is finite. |
| `r2` | `const double *` | none | the positions of the centres | Not null. The caller owns it. Each is finite. |
| `v2` | `const double *` | none | their velocities | Not null. The caller owns it. Each is finite. |
| `radius_sum` | `double` | none | the sum of the two radii | It is finite and at least 0. |
| `dt` | `double` | none | the length of time to look at | It is finite and at least 0. |
| `out_present` | `size_t *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). The time of the first touch, or no value (`None`) when they do not touch within `dt`. The values go to: `out_present` (1 or 0) and `out` (the time, 0 when absent).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_linear_collision_time_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_linear_collision_time(r1, v1, r2, v2, 1, 10, &present, out, NULL);
printf("code %d\n", (int)code);
printf("present %zu time %.15g\n", present, out[0]);
```

```text
code 0
present 1 time 2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:**

```c
int32_t rm_nbody_merge_pair(double mu1, const double *r1, const double *v1, double mu2, const double *r2, const double *v2, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu1` | `double` | none | the mass of each body times `G` | Each is finite and at least 0. At least one is above 0. |
| `r1` | `const double *` | none | the positions | Not null. The caller owns it. Each is finite. |
| `v1` | `const double *` | none | the velocities | Not null. The caller owns it. Each is finite. |
| `mu2` | `double` | none | the mass of each body times `G` | Each is finite and at least 0. At least one is above 0. |
| `r2` | `const double *` | none | the positions | Not null. The caller owns it. Each is finite. |
| `v2` | `const double *` | none | the velocities | Not null. The caller owns it. Each is finite. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Three values: the joined mass times `G`, the new position and the new velocity. The values go to: `out` (7 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, a mass is below 0, or both masses are 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_merge_pair_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_merge_pair(1, r1, v1, 0.1, r2, v2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g %.15g %.15g %.15g %.15g\n", out[0], out[1], out[2], out[3], out[4], out[5], out[6]);
```

```text
code 0
out 1.1 0.454545454545455 0 0 0.818181818181818 0 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:**

```c
int32_t rm_nbody_changeover_weight(double r, double r_crit, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | none | the distance between the bodies | It is finite and at least 0. |
| `r_crit` | `double` | none | the distance where the weight reaches 1 | It is finite and above 0. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, `r` is below 0, or `r_crit` is not above 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_changeover_weight_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_changeover_weight(1.5, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.865048519026571
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
- **Call:**

```c
int32_t rm_nbody_changeover_weight_derivative(double r, double r_crit, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `double` | none | the distance between the bodies | It is finite and at least 0. |
| `r_crit` | `double` | none | the distance where the weight reaches 1 | It is finite and above 0. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number: the slope, per length unit. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_changeover_weight_derivative_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_changeover_weight_derivative(1.5, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.670788243662044
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
- **Call:**

```c
int32_t rm_nbody_mutual_hill_radius(double a1, double a2, double mu1, double mu2, double mu_central, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `double` | none | the orbit sizes (semi-major axes) of the two bodies | Each is finite and above 0. |
| `a2` | `double` | none | the orbit sizes (semi-major axes) of the two bodies | Each is finite and above 0. |
| `mu1` | `double` | none | the mass of each body times `G` | Each is finite and at least 0. |
| `mu2` | `double` | none | the mass of each body times `G` | Each is finite and at least 0. |
| `mu_central` | `double` | none | the mass of the central body times `G` | It is finite and above 0. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One length. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_mutual_hill_radius_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_mutual_hill_radius(1, 2, 0.1, 0.1, 1, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.60822019955734
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:**

```c
int32_t rm_nbody_suzuki4(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_suzuki4_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_suzuki4(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499666530544167 1.66649954675815e-05 0 0.995003334694558 0.0998333500453242 0
vel 0.00998665850341588 0.000499916321987637 0 -0.0998665850341587 0.995000836780124 0
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:**

```c
int32_t rm_nbody_suzuki6(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_suzuki6_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_suzuki6(mu, 2, pos, 2, vel, 2, acc, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499666530610806 1.66649950776185e-05 0 0.995003334693892 0.0998333500492238 0
vel 0.00998665850442192 0.000499916322065049 0 -0.0998665850442192 0.99500083677935 0
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:**

```c
int32_t rm_nbody_moment_of_inertia(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number, in length⁵ per time². The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_moment_of_inertia_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_moment_of_inertia(mu, 2, pos, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.0909090909090909
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:**

```c
int32_t rm_nbody_moment_of_inertia_rate(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number, in length⁵ per time³. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_moment_of_inertia_rate_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_moment_of_inertia_rate(mu, 2, pos, 2, vel, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:**

```c
int32_t rm_nbody_inertia_tensor(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). A 3 by 3 table, in length⁵ per time². The values go to: `out` (9 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_inertia_tensor_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_inertia_tensor(mu, 2, pos, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g %.15g %.15g %.15g %.15g %.15g %.15g\n", out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7], out[8]);
```

```text
code 0
out 0 0 0 0 0.0909090909090909 0 0 0 0.0909090909090909
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:**

```c
int32_t rm_nbody_kepler_drift(double gm, const double *pos, const double *vel, double dt, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gm` | `double` | none | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `pos` | `const double *` | none | the start position of one body relative to the other | Not null. The caller owns it. It is finite and not all zero. |
| `vel` | `const double *` | none | the start relative velocity | Not null. The caller owns it. It is finite. |
| `dt` | `double` | time units | the time to move on | It is finite. It may be negative. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Two triples: the new relative position and the new relative velocity. The values go to: `out` (6 values).
- **Errors:** returns a status code that is not 0. Cause: `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_kepler_drift_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_kepler_drift(1, kpos, kvel, 0.5, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g %.15g %.15g %.15g %.15g %.15g\n", out[0], out[1], out[2], out[3], out[4], out[5]);
```

```text
code 0
out 0.877582561890373 0.479425538604203 0 -0.479425538604203 0.877582561890373 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:**

```c
int32_t rm_nbody_wisdom_holman(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double *jpos, size_t jpos_len, double *jvel, size_t jvel_len, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `jpos` | `double *` | none | work lists for Jacobi positions and velocities, one triple for each body | Not null. The caller owns it. The function changes it. |
| `jpos_len` | `size_t` | bodies | the number of bodies in `jpos` | at least 1; the same for all arrays |
| `jvel` | `double *` | none | work lists for Jacobi positions and velocities, one triple for each body | Not null. The caller owns it. The function changes it. |
| `jvel_len` | `size_t` | bodies | the number of bodies in `jvel` | at least 1; the same for all arrays |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos` and `vel` hold the state after the steps. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_wisdom_holman_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_wisdom_holman(mu, 2, pos, 2, vel, 2, acc, 2, jpos, 2, jvel, 2, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499666530610787 1.66649950776188e-05 0 0.995003334693892 0.0998333500492238 0
vel 0.00998665850442192 0.00049991632206503 0 -0.0998665850442192 0.99500083677935 0
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:**

```c
int32_t rm_nbody_leapfrog_kdk_compensated(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double *pos_c, size_t pos_c_len, double *vel_c, size_t vel_c_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `acc` | `double *` | none | a work list of one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. The function writes into it. Its start values do not matter. |
| `acc_len` | `size_t` | bodies | the number of bodies in `acc` | at least 1; the same for all arrays |
| `pos_c` | `double *` | as `pos` | a work list, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. as long as `pos` |
| `pos_c_len` | `size_t` | bodies | the number of bodies in `pos_c` | at least 1; the same for all arrays |
| `vel_c` | `double *` | as `pos` | a work list, one `[x, y, z]` triple for each body | Not null. The caller owns it. The function changes it. as long as `pos` |
| `vel_c_len` | `size_t` | bodies | the number of bodies in `vel_c` | at least 1; the same for all arrays |
| `softening` | `double` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `double` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `uint32_t` | none | how many steps to take, a whole number from 0 up | none |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). Nothing is returned. `pos`, `vel` and `corr` hold the new state. The values go to: `pos` (6 values), `vel` (6 values).
- **Errors:** returns a status code that is not 0. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_leapfrog_kdk_compensated_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_leapfrog_kdk_compensated(mu, 2, pos, 2, vel, 2, acc, 2, pos_c, 2, vel_c, 2, 0, 0.01, 10, NULL);
printf("code %d\n", (int)code);
printf("pos %.15g %.15g %.15g %.15g %.15g %.15g\n", pos[0], pos[1], pos[2], pos[3], pos[4], pos[5]);
printf("vel %.15g %.15g %.15g %.15g %.15g %.15g\n", vel[0], vel[1], vel[2], vel[3], vel[4], vel[5]);
```

```text
code 0
pos 0.000499669828062429 1.64986565457944e-05 0 0.995003301719376 0.0998350134345421 0
vel 0.0099865901090858 0.000499924533586297 0 -0.099865901090858 0.995000754664137 0
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:**

```c
int32_t rm_nbody_pair_semi_major_axis(double mu_pair, const double *dr, const double *dv, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `double` | none | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dr` | `const double *` | none | the relative position of the two bodies | Not null. The caller owns it. It is finite and not all zero. |
| `dv` | `const double *` | none | the relative velocity | Not null. The caller owns it. It is finite. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One length. It is positive for a bound pair and negative for a free pair. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_pair_semi_major_axis_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_pair_semi_major_axis(1.1, dr, dv, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.916666666666667
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:**

```c
int32_t rm_nbody_pair_eccentricity(double mu_pair, const double *dr, const double *dv, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `double` | none | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dr` | `const double *` | none | the relative position of the two bodies | Not null. The caller owns it. It is finite and not all zero. |
| `dv` | `const double *` | none | the relative velocity | Not null. The caller owns it. It is finite. |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One number without unit. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_pair_eccentricity_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_pair_eccentricity(1.1, dr, dv, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 0.090909090909091
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:**

```c
int32_t rm_nbody_min_pair_period(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `const double *` | length³ per time² | the mass of each body times the gravity constant `G` | Not null. The caller owns it. Each value is finite and at least 0. The list holds at least one body. |
| `mu_len` | `size_t` | bodies | the number of bodies in `mu` | at least 1; the same for all arrays |
| `pos` | `const double *` | length units | the position of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `pos_len` | `size_t` | bodies | the number of bodies in `pos` | at least 1; the same for all arrays |
| `vel` | `const double *` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Not null. The caller owns it. Each part is finite. The list is as long as `mu`. |
| `vel_len` | `size_t` | bodies | the number of bodies in `vel` | at least 1; the same for all arrays |
| `out` | `double *` | see Result | output storage | Not null. The caller owns it. Written on success. |
| `detail` | `rm_nbody_error_detail *` | none | where the error detail goes | May be null. The caller owns it. |

- **Result:** an `int32_t` status code (0 is success). One time. The values go to: `out` (1 values).
- **Errors:** returns a status code that is not 0. Cause: Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Fix: use `rm_nbody_error_kind(code)` for the kind, `code / 256 - 1` for the position of the argument, and read `detail->field` and `detail->reason`.
- **Single precision:** `rm_nbody_min_pair_period_f32` takes the same arguments with `float` in place of `double`.
- **Example:** it uses the values of the block under the heading Functions.

```c
code = rm_nbody_min_pair_period(mu, 2, pos, 2, vel, 2, out, NULL);
printf("code %d\n", (int)code);
printf("out %.15g\n", out[0]);
```

```text
code 0
out 5.25775910875002
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Errors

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

## Number types

- `double` for the `f64` functions and `float` for the `_f32` functions. Do not mix them in one call.
- `size_t` for the number of bodies, `uint32_t` for `steps`, `int32_t` for status codes.
- Each pointer must be aligned and valid for its size. Null pointers are not allowed, except `detail`.

## Accuracy

The tests compare the results with high-precision reference values (60 digits) and with simple checks in 64-bit floats. The error is measured in units of `eps * scale`: `eps` is the size of one rounding step of the number type, and `scale` is the size of the values in that case. The largest error in the validation report is 4.607e+06 units of `eps * scale`. It is the largest of 38 groups of cases. High-order steps can have large rounding errors in sensitive systems. The tests do not measure speed or the energy over a very long run. The C library gives the same bits as the Rust library for the same inputs.

## Example program

Source: [capi/examples/example.c](https://github.com/ricemath/ricemath-nbody/blob/main/capi/examples/example.c). It uses the `binary`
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

## Release notes

- **Unreleased**: the C library is in this repository. It is in no package registry. It has all the functions of this page, in `double` and `float`.
- **0.1.0** (2026-12-08): the first release of the Rust library that the C library calls.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The header is generated from the C exports with `python3 -I tools/gen_capi.py`. The gate checks that the committed header equals the generated header.
