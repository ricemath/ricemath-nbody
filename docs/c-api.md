# ricemath-nbody, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

This C library has no formula of its own. It calls the Rust core, and each result has the bits of the Rust result for the same inputs and precision. It keeps no state and allocates no memory: the caller supplies all arrays. The header `ricemath_nbody.h` also works in C++: it wraps its declarations in `extern "C"`.

## Install

Use a prebuilt archive from the releases page below.
The C library is in no package registry.
To build from source, run this command from the repository root:

```sh
cargo build --release -p ricemath-nbody-capi
```

- You need a Rust toolchain (Rust 1.85 or later) and a C compiler. The examples use a C99 compiler on Linux.
- The build makes a static library `target/release/libricemath_nbody_capi.a` and a shared library.
- Include line: `#include "ricemath_nbody.h"`. The header is `capi/include/ricemath_nbody.h`.

Link statically (Linux):

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm
./a.out
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_nbody_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

## Prebuilt archives

Download the archives from [GitHub Releases](https://github.com/ricemath/ricemath-nbody/releases).
The release workflow builds archives for these targets:

| Target                      | System                      | Format    |
| --------------------------- | --------------------------- | --------- |
| `x86_64-unknown-linux-gnu`  | Linux x86-64 (Ubuntu 24.04) | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux ARM64 (Ubuntu 24.04)  | `.tar.gz` |
| `x86_64-apple-darwin`       | macOS Intel                 | `.tar.gz` |
| `aarch64-apple-darwin`      | macOS Apple silicon         | `.tar.gz` |
| `x86_64-pc-windows-msvc`    | Windows x86-64 (MSVC)       | `.zip`    |

The name is `ricemath-nbody-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-nbody-capi-<version>-<target>.zip`.
Each archive has one folder with the same base name.
The folder contains `include/ricemath_nbody.h`, `include/ricemath_nbody_uncertain.h`, and `lib/`.
Include `ricemath_nbody.h` for plain calls, and add `ricemath_nbody_uncertain.h` only for calls that take numbers with an uncertainty.
The `lib/` folder contains the shared library and the static library.
On Windows, it contains the DLL and its `.dll.lib` import library.
It also contains the static `.lib` library when the build produces it.
Each archive includes `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

Download `SHA256SUMS.txt` and all five archives into one folder.
Run this command in that folder before extraction:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
For one downloaded archive, check only its checksum line:

```sh
grep 'ricemath-nbody-capi-<version>-<target>.tar.gz$' SHA256SUMS.txt | sha256sum -c -
```

Use `.zip` in that command for Windows.
Extract the archive for your target.
Use its `include/` folder and `lib/` folder with your C compiler.
The Linux libraries need glibc from Ubuntu 24.04 or a compatible system.
The Windows libraries use the MSVC runtime.

A push of a `v<version>` or `c-v<version>` tag can attach these files to a release.
The tag version must match both Cargo manifests.
A manual workflow run builds artifacts only.
It does not create or change a release.

## Quick start

A program that gets a result. It works out the total energy of two bodies and prints the status code and the energy.

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_energy(mu, 2, pos, 2, vel, 2, 0.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out -0.05
```

A program that shows an error. A body orbit with `e = 1` is not valid. The function returns a code. The program reads the kind, the kind name and the error detail.

```c
#include <stdio.h>
#include "ricemath_nbody.h"

int main(void) {
    double out = 0;
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_hill_radius(1.0, 1.0, 0.001, 1.0, &out, &detail);
    printf("code %d kind %d %s\n", (int)code, (int)rm_nbody_error_kind(code), rm_nbody_error_kind_name(code));
    printf("field %s reason %s\n", detail.field, detail.reason);
    return 0;
}
```

```text
code 513 kind 1 invalid_input
field e reason must be finite, at least 0 and below 1
```

### Larger program

Source: [capi/examples/example.c](https://github.com/ricemath/ricemath-nbody/blob/main/capi/examples/example.c). It uses a binary system (two bodies), integrates 100 steps with `dt = 0.01`, and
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

## Functions

Names are `rm_nbody_<function>` for `double` and `rm_nbody_<function>_f32` for `float`. Arguments follow the order of the Rust function. Each body array is followed by its `size_t` length in bodies. Fixed vectors and scalar outputs have no length argument. Rust return values become output pointers. Every fallible function ends with an optional `rm_nbody_error_detail *detail`. Every function returns an `int32_t` status code. The helpers `rm_nbody_error_kind(code)`, `rm_nbody_error_kind_name(code)` and `rm_nbody_version()` are described under Errors.

| Function                                                        | What it does                                                                                                                                                         |
| --------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`accelerations`](#accelerations)                               | Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything. |
| [`energy`](#energy)                                             | Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.                                  |
| [`momentum`](#momentum)                                         | Tells you the total push of the system in each direction. You need it to check that a run does not drift.                                                            |
| [`angular_momentum`](#angular_momentum)                         | Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.                                                                |
| [`center_of_mass`](#center_of_mass)                             | Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.                                                 |
| [`to_center_of_mass_frame`](#to_center_of_mass_frame)           | Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.                                                |
| [`moment_of_inertia`](#moment_of_inertia)                       | Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.                                                    |
| [`moment_of_inertia_rate`](#moment_of_inertia_rate)             | Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.                                                             |
| [`inertia_tensor`](#inertia_tensor)                             | Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.                                                       |
| [`leapfrog_kdk`](#leapfrog_kdk)                                 | Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.      |
| [`leapfrog_dkd`](#leapfrog_dkd)                                 | Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.                        |
| [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated)         | Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.                                     |
| [`yoshida4`](#yoshida4)                                         | Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.                                                        |
| [`triple_jump6`](#triple_jump6)                                 | Moves the bodies forward with a still more exact method, at more work for each step.                                                                                 |
| [`triple_jump8`](#triple_jump8)                                 | Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.                                                       |
| [`suzuki4`](#suzuki4)                                           | Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.                                               |
| [`suzuki6`](#suzuki6)                                           | Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.                                               |
| [`to_jacobi`](#to_jacobi)                                       | Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.                                                  |
| [`from_jacobi`](#from_jacobi)                                   | Turns the Jacobi coordinates back into the position and velocity of each body.                                                                                       |
| [`kepler_drift`](#kepler_drift)                                 | Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.                                                 |
| [`wisdom_holman`](#wisdom_holman)                               | Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.                        |
| [`closest_pair`](#closest_pair)                                 | Tells you which two bodies are nearest to each other. You need it to find a close meeting.                                                                           |
| [`linear_closest_approach`](#linear_closest_approach)           | Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.                                            |
| [`linear_collision_time`](#linear_collision_time)               | Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.                                                        |
| [`merge_pair`](#merge_pair)                                     | Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.                                                          |
| [`changeover_weight`](#changeover_weight)                       | Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.                            |
| [`changeover_weight_derivative`](#changeover_weight_derivative) | Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.                                   |
| [`mutual_hill_radius`](#mutual_hill_radius)                     | Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.                     |
| [`min_free_fall_time`](#min_free_fall_time)                     | Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.                                                         |
| [`min_crossing_time`](#min_crossing_time)                       | Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.                              |
| [`hill_radius`](#hill_radius)                                   | Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.                                            |
| [`virial_ratio`](#virial_ratio)                                 | Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.                                                          |
| [`pair_semi_major_axis`](#pair_semi_major_axis)                 | Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.                                                                            |
| [`pair_eccentricity`](#pair_eccentricity)                       | Tells you how stretched the orbit of two bodies is. 0 is a circle.                                                                                                   |
| [`min_pair_period`](#min_pair_period)                           | Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.                                                                          |
| [`kick`](#kick)                                                 | Changes the velocities by the pull times a time step. It is the kick half of a step.                                                                                 |
| [`drift`](#drift)                                               | Moves the positions by the velocity times a time step. It is the drift half of a step.                                                                               |
| [`add`](#add)                                                   | Adds two 3-part vectors.                                                                                                                                             |
| [`sub`](#sub)                                                   | Subtracts the second 3-part vector from the first.                                                                                                                   |
| [`scale`](#scale)                                               | Multiplies a 3-part vector by one number.                                                                                                                            |
| [`dot`](#dot)                                                   | Gives the dot product of two 3-part vectors.                                                                                                                         |
| [`cross`](#cross)                                               | Gives the cross product of two 3-part vectors.                                                                                                                       |
| [`norm`](#norm)                                                 | Gives the length of a 3-part vector.                                                                                                                                 |

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

- **Call:** `int32_t rm_nbody_accelerations(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double softening, double *acc, size_t acc_len, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_accelerations_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                          | Limits                                                                                                                                                                  |
| ----------- | ------------------------- | ----------------- | -------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²       | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.          |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                     | At least 1. Equal to the other body counts of the call.                                                                                                                 |
| `pos`       | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                               |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                    | At least 1. Equal to the other body counts of the call.                                                                                                                 |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                    | It is finite and at least 0. Use the same value for the whole run.                                                                                                      |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                              | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                    | At least 1. Equal to the other body counts of the call.                                                                                                                 |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The pull on each body, written into `acc`, in length per time². The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_accelerations(mu, 2, pos, 2, 0.0, acc, 2, &detail);
    printf("code %d\n", (int)code);
    show("acc", acc, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
acc 0.1 0 0 -1 0 0
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

- **Call:** `int32_t rm_nbody_energy(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double softening, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_energy_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`       | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`       | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                             |
| `out`       | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_energy(mu, 2, pos, 2, vel, 2, 0.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out -0.05
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

- **Call:** `int32_t rm_nbody_momentum(const double *mu, size_t mu_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_momentum_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`     | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len` | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_momentum(mu, 2, vel, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0 0.1 0
```

- **Method:** Adds the mass times the velocity of every body.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

- **Call:** `int32_t rm_nbody_angular_momentum(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_angular_momentum_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`     | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len` | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_angular_momentum(mu, 2, pos, 2, vel, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0 0 0.1
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

- **Call:** `int32_t rm_nbody_center_of_mass(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out_pos, double *out_vel, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_center_of_mass_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`     | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len` | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out_pos` | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `out_vel` | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Two triples: the balance point, then its velocity. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out_pos[3] = {0};
    double out_vel[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_center_of_mass(mu, 2, pos, 2, vel, 2, out_pos, out_vel, &detail);
    printf("code %d\n", (int)code);
    show("out_pos", out_pos, 3);
    show("out_vel", out_vel, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out_pos 0.0909090909090909 0 0
out_vel 0 0.0909090909090909 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

- **Call:** `int32_t rm_nbody_to_center_of_mass_frame(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_to_center_of_mass_frame_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`     | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`     | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len` | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the shifted values. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_to_center_of_mass_frame(mu, 2, pos, 2, vel, 2, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos -0.0909090909090909 0 0 0.909090909090909 0 0
vel 0 -0.0909090909090909 0 0 0.909090909090909 0
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

- **Call:** `int32_t rm_nbody_moment_of_inertia(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_moment_of_inertia_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                          | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²       | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                     | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                    | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                 | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number, in length⁵ per time². The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_moment_of_inertia(mu, 2, pos, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.0909090909090909
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

- **Call:** `int32_t rm_nbody_moment_of_inertia_rate(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_moment_of_inertia_rate_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`     | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len` | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number, in length⁵ per time³. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_moment_of_inertia_rate(mu, 2, pos, 2, vel, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

- **Call:** `int32_t rm_nbody_inertia_tensor(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_inertia_tensor_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                          | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²       | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                     | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                    | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                 | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. A 3 by 3 table, in length⁵ per time². The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    double out[9] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_inertia_tensor(mu, 2, pos, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 9);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0 0 0 0 0.0909090909090909 0 0 0 0.0909090909090909
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

- **Call:** `int32_t rm_nbody_leapfrog_kdk(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_leapfrog_kdk_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_leapfrog_kdk(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499669828062429 1.64986565457944e-05 0 0.995003301719376 0.0998350134345421 0
vel 0.0099865901090858 0.000499924533586297 0 -0.099865901090858 0.995000754664137 0
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

- **Call:** `int32_t rm_nbody_leapfrog_dkd(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_leapfrog_dkd_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_leapfrog_dkd(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499651113287473 1.67476993346234e-05 0 0.995003488867125 0.0998325230066538 0
vel 0.00998641693556648 0.000499898358161282 0 -0.0998641693556648 0.995001016418387 0
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

- **Call:** `int32_t rm_nbody_leapfrog_kdk_compensated(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double *pos_c, size_t pos_c_len, double *vel_c, size_t vel_c_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_leapfrog_kdk_compensated_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos_c`     | `double *`                | none              | a work list of one `[x, y, z]` triple for each body                                            | Not null. It holds the rounding correction of `pos`. Start it with zeros. The function changes it in place: it must not overlap another array. The caller owns the memory.            |
| `pos_c_len` | `size_t`                  | bodies            | the number of bodies in `pos_c`                                                                | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel_c`     | `double *`                | none              | a work list of one `[x, y, z]` triple for each body                                            | Not null. It holds the rounding correction of `vel`. Start it with zeros. The function changes it in place: it must not overlap another array. The caller owns the memory.            |
| `vel_c_len` | `size_t`                  | bodies            | the number of bodies in `vel_c`                                                                | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos`, `vel` and `corr` hold the new state. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    double pos_c[6] = {0};
    double vel_c[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_leapfrog_kdk_compensated(mu, 2, pos, 2, vel, 2, acc, 2, pos_c, 2, vel_c, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    show("pos_c", pos_c, 6);
    show("vel_c", vel_c, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499669828062429 1.64986565457944e-05 0 0.995003301719376 0.0998350134345421 0
vel 0.0099865901090858 0.000499924533586297 0 -0.099865901090858 0.995000754664137 0
pos_c 2.71050543121376e-20 -8.470329472543e-22 0 -3.53449908230274e-17 -1.73472347597681e-18 0
vel_c -2.16840434497101e-19 4.74338450462408e-20 0 8.67361737988404e-19 3.42607886505419e-17 0
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

- **Call:** `int32_t rm_nbody_yoshida4(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_yoshida4_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_yoshida4(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.00049966652726567 1.66650044730988e-05 0 0.995003334727343 0.099833349955269 0
vel 0.00998665844723784 0.000499916318632876 0 -0.0998665844723784 0.995000836813671 0
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

- **Call:** `int32_t rm_nbody_triple_jump6(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_triple_jump6_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_triple_jump6(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499666530609504 1.66649950797317e-05 0 0.995003334693905 0.0998333500492027 0
vel 0.00998665850439793 0.00049991632206371 0 -0.0998665850439793 0.995000836779363 0
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

- **Call:** `int32_t rm_nbody_triple_jump8(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_triple_jump8_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_triple_jump8(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499666530610806 1.66649950776188e-05 0 0.995003334693893 0.0998333500492238 0
vel 0.0099866585044219 0.000499916322065047 0 -0.099866585044219 0.995000836779349 0
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

- **Call:** `int32_t rm_nbody_suzuki4(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_suzuki4_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_suzuki4(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499666530544167 1.66649954675815e-05 0 0.995003334694558 0.0998333500453242 0
vel 0.00998665850341588 0.000499916321987637 0 -0.0998665850341587 0.995000836780124 0
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

- **Call:** `int32_t rm_nbody_suzuki6(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double softening, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_suzuki6_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory.                        |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `pos`       | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `vel`       | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `acc`       | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.               |
| `acc_len`   | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                               |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                                                    |
| `dt`        | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                |
| `steps`     | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                  |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                 |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_suzuki6(mu, 2, pos, 2, vel, 2, acc, 2, 0.0, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499666530610806 1.66649950776185e-05 0 0.995003334693892 0.0998333500492238 0
vel 0.00998665850442192 0.000499916322065049 0 -0.0998665850442192 0.99500083677935 0
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

- **Call:** `int32_t rm_nbody_to_jacobi(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out_pos, size_t out_pos_len, double *out_vel, size_t out_vel_len, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_to_jacobi_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name          | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                     |
| ------------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `mu`          | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. The first value is above 0. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`      | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `pos`         | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                                                  |
| `pos_len`     | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `vel`         | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                                                  |
| `vel_len`     | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `out_pos`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                                                  |
| `out_pos_len` | `size_t`                  | bodies            | the number of bodies in `out_pos`                                                              | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `out_vel`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                                                  |
| `out_vel_len` | `size_t`                  | bodies            | the number of bodies in `out_vel`                                                              | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `detail`      | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                      |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out_pos[6] = {0};
    double out_vel[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_to_jacobi(mu, 2, pos, 2, vel, 2, out_pos, 2, out_vel, 2, &detail);
    printf("code %d\n", (int)code);
    show("out_pos", out_pos, 6);
    show("out_vel", out_vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out_pos 0.0909090909090909 0 0 1 0 0
out_vel 0 0.0909090909090909 0 0 1 0
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

- **Call:** `int32_t rm_nbody_from_jacobi(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out_pos, size_t out_pos_len, double *out_vel, size_t out_vel_len, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_from_jacobi_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name          | Type                      | Unit              | Meaning                                                                    | Limits                                                                                                                                                                                     |
| ------------- | ------------------------- | ----------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `mu`          | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Not null. Each value is finite and at least 0. The list holds at least one body. The first value is above 0. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`      | `size_t`                  | bodies            | the number of bodies in `mu`                                               | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `pos`         | `const double *`          | length            | the Jacobi positions from `to_jacobi`                                      | Not null. `vel`: the Jacobi velocities. Read-only: it may overlap other read-only arrays. The caller owns the memory.                                                                      |
| `pos_len`     | `size_t`                  | bodies            | the number of bodies in `pos`                                              | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `vel`         | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body            | Not null. Each part is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory.                                                                               |
| `vel_len`     | `size_t`                  | bodies            | the number of bodies in `vel`                                              | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `out_pos`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success           | Not null. Valid for the values in Result. Must not overlap another array.                                                                                                                  |
| `out_pos_len` | `size_t`                  | bodies            | the number of bodies in `out_pos`                                          | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `out_vel`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success           | Not null. Valid for the values in Result. Must not overlap another array.                                                                                                                  |
| `out_vel_len` | `size_t`                  | bodies            | the number of bodies in `out_vel`                                          | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `detail`      | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                 | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                      |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out_pos[6] = {0};
    double out_vel[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_from_jacobi(mu, 2, pos, 2, vel, 2, out_pos, 2, out_vel, 2, &detail);
    printf("code %d\n", (int)code);
    show("out_pos", out_pos, 6);
    show("out_vel", out_vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out_pos -0.0909090909090909 0 0 0.909090909090909 0 0
out_vel 0 -0.0909090909090909 0 0 0.909090909090909 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

- **Call:** `int32_t rm_nbody_kepler_drift(double gm, const double *pos, const double *vel, double dt, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_kepler_drift_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit              | Meaning                                                          | Limits                                                                                                                 |
| -------- | ------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `gm`     | `double`                  | length³ per time² | the gravity constant times the sum of the two masses             | It is finite and above 0.                                                                                              |
| `pos`    | `const double *`          | length            | the start position of one body relative to the other             | Not null. It is finite and not all zero. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `vel`    | `const double *`          | length per time   | the start relative velocity                                      | Not null. It is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory.                  |
| `dt`     | `double`                  | time              | the time to move on, in time units                               | It is finite. It may be negative.                                                                                      |
| `out`    | `double *`                | see Result        | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                                              |
| `detail` | `rm_nbody_error_detail *` | none              | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                  |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Two triples: the new relative position and the new relative velocity. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double pos[] = {1, 0, 0};
    const double vel[] = {0, 1, 0};
    double out[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_kepler_drift(1.0, pos, vel, 0.5, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.877582561890373 0.479425538604203 0 -0.479425538604203 0.877582561890373 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

- **Call:** `int32_t rm_nbody_wisdom_holman(const double *mu, size_t mu_len, double *pos, size_t pos_len, double *vel, size_t vel_len, double *acc, size_t acc_len, double *jpos, size_t jpos_len, double *jvel, size_t jvel_len, double dt, uint32_t steps, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_wisdom_holman_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name       | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                                                     |
| ---------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `mu`       | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. The first value is above 0. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`   | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `pos`      | `double *`                | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory.      |
| `pos_len`  | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `vel`      | `double *`                | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. The function updates it. The function changes it in place: it must not overlap another array. The caller owns the memory.      |
| `vel_len`  | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `acc`      | `double *`                | length per time²  | a work list of one `[x, y, z]` triple for each body                                            | Not null. The function writes into it. Its start values do not matter. The function changes it in place: it must not overlap another array. The caller owns the memory.                    |
| `acc_len`  | `size_t`                  | bodies            | the number of bodies in `acc`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `jpos`     | `double *`                | length            | work lists for Jacobi positions and velocities, one triple for each body                       | Not null. The function changes it in place: it must not overlap another array. The caller owns the memory.                                                                                 |
| `jpos_len` | `size_t`                  | bodies            | the number of bodies in `jpos`                                                                 | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `jvel`     | `double *`                | length per time   | work lists for Jacobi positions and velocities, one triple for each body                       | Not null. The function changes it in place: it must not overlap another array. The caller owns the memory.                                                                                 |
| `jvel_len` | `size_t`                  | bodies            | the number of bodies in `jvel`                                                                 | At least 1. Equal to the other body counts of the call.                                                                                                                                    |
| `dt`       | `double`                  | time              | the length of one time step, in time units                                                     | It is finite. It may be 0 or negative.                                                                                                                                                     |
| `steps`    | `uint32_t`                | none              | how many steps to take, a whole number from 0 up                                               | none                                                                                                                                                                                       |
| `detail`   | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                                                      |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Nothing is returned. `pos` and `vel` hold the state after the steps. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    double pos[] = {0, 0, 0, 1, 0, 0};
    double vel[] = {0, 0, 0, 0, 1, 0};
    double acc[6] = {0};
    double jpos[6] = {0};
    double jvel[6] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_wisdom_holman(mu, 2, pos, 2, vel, 2, acc, 2, jpos, 2, jvel, 2, 0.01, 10u, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0.000499666530610787 1.66649950776188e-05 0 0.995003334693892 0.0998333500492238 0
vel 0.00998665850442192 0.00049991632206503 0 -0.0998665850442192 0.99500083677935 0
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

- **Call:** `int32_t rm_nbody_closest_pair(const double *pos, size_t pos_len, size_t *out_i, size_t *out_j, double *out_distance, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_closest_pair_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name           | Type                      | Unit       | Meaning                                                                          | Limits                                                                                                                                           |
| -------------- | ------------------------- | ---------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `pos`          | `const double *`          | length     | the position of each body, one `[x, y, z]` triple for each body, in length units | Not null. Each part is finite. The list holds at least two bodies. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `pos_len`      | `size_t`                  | bodies     | the number of bodies in `pos`                                                    | At least 1. Equal to the other body counts of the call.                                                                                          |
| `out_i`        | `size_t *`                | see Result | output: caller-owned storage that the function writes on success                 | Not null. Valid for the values in Result. Must not overlap another array.                                                                        |
| `out_j`        | `size_t *`                | see Result | output: caller-owned storage that the function writes on success                 | Not null. Valid for the values in Result. Must not overlap another array.                                                                        |
| `out_distance` | `double *`                | see Result | output: caller-owned storage that the function writes on success                 | Not null. Valid for the values in Result. Must not overlap another array.                                                                        |
| `detail`       | `rm_nbody_error_detail *` | none       | where the function writes the error detail                                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                            |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or there are fewer than two bodies, or the distance is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

int main(void) {
    const double pos[] = {0, 0, 0, 1, 0, 0};
    size_t out_i = 0;
    size_t out_j = 0;
    double out_distance = 0;
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_closest_pair(pos, 2, &out_i, &out_j, &out_distance, &detail);
    printf("code %d\n", (int)code);
    printf("out_i %zu\n", out_i);
    printf("out_j %zu\n", out_j);
    printf("out_distance %.15g\n", out_distance);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out_i 0
out_j 1
out_distance 1
```

- **Method:** Compares the squared distance of every pair.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

- **Call:** `int32_t rm_nbody_linear_closest_approach(const double *r1, const double *v1, const double *r2, const double *v2, double dt, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_linear_closest_approach_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `r1`     | `const double *`          | none       | the positions of the two bodies                                  | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `v1`     | `const double *`          | none       | their velocities                                                 | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `r2`     | `const double *`          | none       | the positions of the two bodies                                  | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `v2`     | `const double *`          | none       | their velocities                                                 | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `dt`     | `double`                  | time       | the length of time to look at                                    | It is finite and at least 0.                                                                            |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Two numbers: the time of the closest pass, and the distance then. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, `dt` is below 0, or the result is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double r1[] = {0, 0, 0};
    const double v1[] = {1, 0, 0};
    const double r2[] = {5, 0, 0};
    const double v2[] = {-1, 0, 0};
    double out[2] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_linear_closest_approach(r1, v1, r2, v2, 10.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 2);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 2.5 0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

- **Call:** `int32_t rm_nbody_linear_collision_time(const double *r1, const double *v1, const double *r2, const double *v2, double radius_sum, double dt, size_t *out_present, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_linear_collision_time_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name          | Type                      | Unit       | Meaning                                                          | Limits                                                                                                  |
| ------------- | ------------------------- | ---------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `r1`          | `const double *`          | none       | the positions of the centres                                     | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `v1`          | `const double *`          | none       | their velocities                                                 | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `r2`          | `const double *`          | none       | the positions of the centres                                     | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `v2`          | `const double *`          | none       | their velocities                                                 | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `radius_sum`  | `double`                  | length     | the sum of the two radii                                         | It is finite and at least 0.                                                                            |
| `dt`          | `double`                  | time       | the length of time to look at                                    | It is finite and at least 0.                                                                            |
| `out_present` | `size_t *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                               |
| `out`         | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                               |
| `detail`      | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The time of the first touch, or no value (`None`) when they do not touch within `dt`. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double r1[] = {0, 0, 0};
    const double v1[] = {1, 0, 0};
    const double r2[] = {5, 0, 0};
    const double v2[] = {-1, 0, 0};
    size_t out_present = 0;
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_linear_collision_time(r1, v1, r2, v2, 1.0, 10.0, &out_present, out, &detail);
    printf("code %d\n", (int)code);
    printf("out_present %zu\n", out_present);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out_present 1
out 2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

- **Call:** `int32_t rm_nbody_merge_pair(double mu1, const double *r1, const double *v1, double mu2, const double *r2, const double *v2, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_merge_pair_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit              | Meaning                                                          | Limits                                                                                                  |
| -------- | ------------------------- | ----------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `mu1`    | `double`                  | length³ per time² | the mass of each body times `G`                                  | Each is finite and at least 0. At least one is above 0.                                                 |
| `r1`     | `const double *`          | none              | the positions                                                    | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `v1`     | `const double *`          | none              | the velocities                                                   | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu2`    | `double`                  | length³ per time² | the mass of each body times `G`                                  | Each is finite and at least 0. At least one is above 0.                                                 |
| `r2`     | `const double *`          | none              | the positions                                                    | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `v2`     | `const double *`          | none              | the velocities                                                   | Not null. Each is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result        | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                               |
| `detail` | `rm_nbody_error_detail *` | none              | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. Three values: the joined mass times `G`, the new position and the new velocity. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, a mass is below 0, or both masses are 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double r1[] = {0, 0, 0};
    const double v1[] = {0, 0, 0};
    const double r2[] = {1, 0, 0};
    const double v2[] = {0, 1, 0};
    double out[7] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_merge_pair(1.0, r1, v1, 0.5, r2, v2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 7);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 1.5 0.333333333333333 0 0 0 0.333333333333333 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

- **Call:** `int32_t rm_nbody_changeover_weight(double r, double r_crit, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_changeover_weight_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `r`      | `double`                  | length     | the distance between the bodies                                  | It is finite and at least 0.                                                          |
| `r_crit` | `double`                  | length     | the distance where the weight reaches 1                          | It is finite and above 0.                                                             |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.             |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it. |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, `r` is below 0, or `r_crit` is not above 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_changeover_weight(0.5, 1.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.396687496824671
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

- **Call:** `int32_t rm_nbody_changeover_weight_derivative(double r, double r_crit, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_changeover_weight_derivative_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `r`      | `double`                  | length     | the distance between the bodies                                  | It is finite and at least 0.                                                          |
| `r_crit` | `double`                  | length     | the distance where the weight reaches 1                          | It is finite and above 0.                                                             |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.             |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it. |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number: the slope, per length unit. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_changeover_weight_derivative(0.5, 1.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 2.03221053701163
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

- **Call:** `int32_t rm_nbody_mutual_hill_radius(double a1, double a2, double mu1, double mu2, double mu_central, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_mutual_hill_radius_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name         | Type                      | Unit              | Meaning                                                          | Limits                                                                                |
| ------------ | ------------------------- | ----------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `a1`         | `double`                  | length            | the orbit sizes (semi-major axes) of the two bodies              | Each is finite and above 0.                                                           |
| `a2`         | `double`                  | length            | the orbit sizes (semi-major axes) of the two bodies              | Each is finite and above 0.                                                           |
| `mu1`        | `double`                  | length³ per time² | the mass of each body times `G`                                  | Each is finite and at least 0.                                                        |
| `mu2`        | `double`                  | length³ per time² | the mass of each body times `G`                                  | Each is finite and at least 0.                                                        |
| `mu_central` | `double`                  | length³ per time² | the mass of the central body times `G`                           | It is finite and above 0.                                                             |
| `out`        | `double *`                | see Result        | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.             |
| `detail`     | `rm_nbody_error_detail *` | none              | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it. |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One length. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_mutual_hill_radius(1.0, 1.5, 0.001, 0.002, 1.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.125
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

- **Call:** `int32_t rm_nbody_min_free_fall_time(const double *mu, size_t mu_len, const double *pos, size_t pos_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_min_free_fall_time_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                          | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²       | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                     | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                    | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                 | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One time. It is 0 when two bodies sit at the same place. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_min_free_fall_time(mu, 2, pos, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.953462589245592
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

- **Call:** `int32_t rm_nbody_min_crossing_time(const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_min_crossing_time_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit            | Meaning                                                                                        | Limits                                                                                                                                         |
| --------- | ------------------------- | --------------- | ---------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `pos`     | `const double *`          | length          | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `pos_len` | `size_t`                  | bodies          | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                        |
| `vel`     | `const double *`          | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `pos`. Read-only: it may overlap other read-only arrays. The caller owns the memory.     |
| `vel_len` | `size_t`                  | bodies          | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                        |
| `out`     | `double *`                | see Result      | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none            | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One time. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_min_crossing_time(pos, 2, vel, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 1
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

- **Call:** `int32_t rm_nbody_hill_radius(double a, double e, double mu_body, double mu_central, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_hill_radius_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name         | Type                      | Unit              | Meaning                                                          | Limits                                                                                |
| ------------ | ------------------------- | ----------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `a`          | `double`                  | length            | the orbit size (semi-major axis)                                 | It is finite and above 0.                                                             |
| `e`          | `double`                  | none              | the orbit shape (eccentricity)                                   | It is finite, at least 0 and below 1.                                                 |
| `mu_body`    | `double`                  | length³ per time² | the body mass times `G`                                          | It is finite and at least 0.                                                          |
| `mu_central` | `double`                  | length³ per time² | the central mass times `G`                                       | It is finite and above 0.                                                             |
| `out`        | `double *`                | see Result        | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.             |
| `detail`     | `rm_nbody_error_detail *` | none              | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it. |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One length. It is 0 for a body with no mass. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or one is outside its range. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_hill_radius(1.0, 0.1, 0.001, 1.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.0624025146915571
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

- **Call:** `int32_t rm_nbody_virial_ratio(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double softening, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_virial_ratio_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name        | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| ----------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`        | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`    | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`       | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len`   | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`       | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len`   | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `softening` | `double`                  | length            | a small length that keeps close pairs from giving huge forces                                  | It is finite and at least 0. Use the same value for the whole run.                                                                                             |
| `out`       | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`    | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number without unit. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_virial_ratio(mu, 2, pos, 2, vel, 2, 0.0, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 1
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

- **Call:** `int32_t rm_nbody_pair_semi_major_axis(double mu_pair, const double *dr, const double *dv, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_pair_semi_major_axis_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                          | Limits                                                                                                                 |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `mu_pair` | `double`                  | length³ per time² | the gravity constant times the sum of the two masses             | It is finite and above 0.                                                                                              |
| `dr`      | `const double *`          | none              | the relative position of the two bodies                          | Not null. It is finite and not all zero. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `dv`      | `const double *`          | none              | the relative velocity                                            | Not null. It is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory.                  |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                                              |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                  |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One length. It is positive for a bound pair and negative for a free pair. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null. Kind 2 (`RM_NBODY_NO_VALUE`) when the inputs are valid but no finite result exists.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double dr[] = {1, 0, 0};
    const double dv[] = {0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_pair_semi_major_axis(1.1, dr, dv, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.916666666666667
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

- **Call:** `int32_t rm_nbody_pair_eccentricity(double mu_pair, const double *dr, const double *dv, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_pair_eccentricity_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                          | Limits                                                                                                                 |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `mu_pair` | `double`                  | length³ per time² | the gravity constant times the sum of the two masses             | It is finite and above 0.                                                                                              |
| `dr`      | `const double *`          | none              | the relative position of the two bodies                          | Not null. It is finite and not all zero. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `dv`      | `const double *`          | none              | the relative velocity                                            | Not null. It is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory.                  |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.                                              |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                  |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number without unit. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, `mu_pair` is not above 0, or `dr` is zero. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double dr[] = {1, 0, 0};
    const double dv[] = {0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_pair_eccentricity(1.1, dr, dv, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 0.090909090909091
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

- **Call:** `int32_t rm_nbody_min_pair_period(const double *mu, size_t mu_len, const double *pos, size_t pos_len, const double *vel, size_t vel_len, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_min_pair_period_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit              | Meaning                                                                                        | Limits                                                                                                                                                         |
| --------- | ------------------------- | ----------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mu`      | `const double *`          | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time²                     | Not null. Each value is finite and at least 0. The list holds at least one body. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `mu_len`  | `size_t`                  | bodies            | the number of bodies in `mu`                                                                   | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `pos`     | `const double *`          | length            | the position of each body, one `[x, y, z]` triple for each body, in length units               | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `pos_len` | `size_t`                  | bodies            | the number of bodies in `pos`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `vel`     | `const double *`          | length per time   | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Not null. Each part is finite. The list is as long as `mu`. Read-only: it may overlap other read-only arrays. The caller owns the memory.                      |
| `vel_len` | `size_t`                  | bodies            | the number of bodies in `vel`                                                                  | At least 1. Equal to the other body counts of the call.                                                                                                        |
| `out`     | `double *`                | see Result        | output: caller-owned storage that the function writes on success                               | Not null. Valid for the values in Result. Must not overlap another array.                                                                                      |
| `detail`  | `rm_nbody_error_detail *` | none              | where the function writes the error detail                                                     | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                                                          |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One time. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double mu[] = {1, 0.1};
    const double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_min_pair_period(mu, 2, pos, 2, vel, 2, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 5.25775910875002
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

Every function takes `f32` or `f64` numbers. A failure returns an `Error`.

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `kick`

- **In plain words:** Changes the velocities by the pull times a time step. It is the kick half of a step.

- **Call:** `int32_t rm_nbody_kick(double *vel, size_t vel_len, const double *acc, size_t acc_len, double h, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_kick_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit             | Meaning                                                             | Limits                                                                                                                          |
| --------- | ------------------------- | ---------------- | ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `vel`     | `double *`                | length per time  | the velocity of each body, one `[x, y, z]` triple for each body     | Not null. Each part is finite. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `vel_len` | `size_t`                  | bodies           | the number of bodies in `vel`                                       | At least 1. Equal to the other body counts of the call.                                                                         |
| `acc`     | `const double *`          | length per time² | the acceleration of each body, one `[x, y, z]` triple for each body | Not null. Each part is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory.                    |
| `acc_len` | `size_t`                  | bodies           | the number of bodies in `acc`                                       | At least 1. Equal to the other body counts of the call.                                                                         |
| `h`       | `double`                  | time             | the length of one time step, in time units                          | It is finite.                                                                                                                   |
| `detail`  | `rm_nbody_error_detail *` | none             | where the function writes the error detail                          | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                           |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The new velocities. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    double vel[] = {0, 0, 0, 0, 1, 0};
    const double acc[] = {0, 0, 0, -1, 0, 0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_kick(vel, 2, acc, 2, 0.01, &detail);
    printf("code %d\n", (int)code);
    show("vel", vel, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
vel 0 0 0 -0.01 1 0
```

- **Method:** Adds `h` times the acceleration to each velocity.

### `drift`

- **In plain words:** Moves the positions by the velocity times a time step. It is the drift half of a step.

- **Call:** `int32_t rm_nbody_drift(double *pos, size_t pos_len, const double *vel, size_t vel_len, double h, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_drift_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name      | Type                      | Unit            | Meaning                                                         | Limits                                                                                                                          |
| --------- | ------------------------- | --------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `pos`     | `double *`                | length          | the position of each body, one `[x, y, z]` triple for each body | Not null. Each part is finite. The function changes it in place: it must not overlap another array. The caller owns the memory. |
| `pos_len` | `size_t`                  | bodies          | the number of bodies in `pos`                                   | At least 1. Equal to the other body counts of the call.                                                                         |
| `vel`     | `const double *`          | length per time | the velocity of each body, one `[x, y, z]` triple for each body | Not null. Each part is finite. Read-only: it may overlap other read-only arrays. The caller owns the memory.                    |
| `vel_len` | `size_t`                  | bodies          | the number of bodies in `vel`                                   | At least 1. Equal to the other body counts of the call.                                                                         |
| `h`       | `double`                  | time            | the length of one time step, in time units                      | It is finite.                                                                                                                   |
| `detail`  | `rm_nbody_error_detail *` | none            | where the function writes the error detail                      | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.                                           |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The new positions. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    double pos[] = {0, 0, 0, 1, 0, 0};
    const double vel[] = {0, 0, 0, 0, 1, 0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_drift(pos, 2, vel, 2, 0.01, &detail);
    printf("code %d\n", (int)code);
    show("pos", pos, 6);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
pos 0 0 0 1 0.01 0
```

- **Method:** Adds `h` times the velocity to each position.

### `add`

- **In plain words:** Adds two 3-part vectors.

- **Call:** `int32_t rm_nbody_add(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_add_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `a`      | `const double *`          | length     | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `b`      | `const double *`          | none       | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The sum, 3 numbers. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double a[] = {1, 2, 3};
    const double b[] = {4, 5, 6};
    double out[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_add(a, b, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 5 7 9
```

- **Method:** Adds the parts one by one.

### `sub`

- **In plain words:** Subtracts the second 3-part vector from the first.

- **Call:** `int32_t rm_nbody_sub(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_sub_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `a`      | `const double *`          | length     | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `b`      | `const double *`          | none       | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The difference, 3 numbers. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double a[] = {1, 2, 3};
    const double b[] = {4, 5, 6};
    double out[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_sub(a, b, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out -3 -3 -3
```

- **Method:** Subtracts the parts one by one.

### `scale`

- **In plain words:** Multiplies a 3-part vector by one number.

- **Call:** `int32_t rm_nbody_scale(double s, const double *a, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_scale_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `s`      | `double`                  | none       | the factor                                                       | It is finite.                                                                           |
| `a`      | `const double *`          | length     | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The scaled vector, 3 numbers. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double a[] = {1, 2, 3};
    double out[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_scale(2.0, a, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 2 4 6
```

- **Method:** Multiplies each part by `s`.

### `dot`

- **In plain words:** Gives the dot product of two 3-part vectors.

- **Call:** `int32_t rm_nbody_dot(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_dot_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `a`      | `const double *`          | length     | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `b`      | `const double *`          | none       | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double a[] = {1, 2, 3};
    const double b[] = {4, 5, 6};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_dot(a, b, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 32
```

- **Method:** Adds the products of the matching parts.

### `cross`

- **In plain words:** Gives the cross product of two 3-part vectors.

- **Call:** `int32_t rm_nbody_cross(const double *a, const double *b, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_cross_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `a`      | `const double *`          | length     | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `b`      | `const double *`          | none       | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. The product vector, 3 numbers. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double a[] = {1, 2, 3};
    const double b[] = {4, 5, 6};
    double out[3] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_cross(a, b, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 3);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out -3 6 -3
```

- **Method:** Uses the standard cross-product formula.

### `norm`

- **In plain words:** Gives the length of a 3-part vector.

- **Call:** `int32_t rm_nbody_norm(const double *a, double *out, rm_nbody_error_detail *detail);` For single precision use `rm_nbody_norm_f32`: the same call with `float` in place of `double`.

- **Inputs:**

| Name     | Type                      | Unit       | Meaning                                                          | Limits                                                                                  |
| -------- | ------------------------- | ---------- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `a`      | `const double *`          | length     | a vector with 3 finite values                                    | Not null. Read-only: it may overlap other read-only arrays. The caller owns the memory. |
| `out`    | `double *`                | see Result | output: caller-owned storage that the function writes on success | Not null. Valid for the values in Result. Must not overlap another array.               |
| `detail` | `rm_nbody_error_detail *` | none       | where the function writes the error detail                       | May be `NULL`. If not null, it must not overlap another argument. The caller owns it.   |

- **Result:** the function returns an `int32_t` status code: `RM_NBODY_OK` (0) on success. One number: the length. The function writes scalar and vector outputs only on success.

- **Errors:** kind 1 (`RM_NBODY_INVALID_INPUT`) when this is true: a value is not finite, or an array has the wrong length. Correct the input that the code names. Kind 3 (`RM_NBODY_NULL_POINTER`) when a required pointer is null.

- **Example:**

```c
#include <stdio.h>
#include "ricemath_nbody.h"

static void show(const char *name, const double *v, size_t n) {
    size_t i;
    printf("%s", name);
    for (i = 0; i < n; i++) {
        printf(" %.15g", v[i]);
    }
    printf("\n");
}

int main(void) {
    const double a[] = {3, 4, 0};
    double out[1] = {0};
    rm_nbody_error_detail detail;
    int32_t code = rm_nbody_norm(a, out, &detail);
    printf("code %d\n", (int)code);
    show("out", out, 1);
    return code == RM_NBODY_OK ? 0 : 1;
}
```

```text
code 0
out 5
```

- **Method:** Takes the square root of the sum of the squared parts.

## Errors

A return code is `kind + 256 * (k + 1)` when an input is identified, where `k` is
its zero-based position in the C argument list. Each length argument counts.
When no input is identified, the code is just `kind`.

| Kind | Constant                 | Stable name     | Meaning                                         |
| ---- | ------------------------ | --------------- | ----------------------------------------------- |
| 0    | `RM_NBODY_OK`            | `ok`            | Success                                         |
| 1    | `RM_NBODY_INVALID_INPUT` | `invalid_input` | Invalid core input or overlapping changed array |
| 2    | `RM_NBODY_NO_VALUE`      | `no_value`      | Valid inputs have no finite result              |
| 3    | `RM_NBODY_NULL_POINTER`  | `null_pointer`  | Required pointer is null                        |
| 4    | `RM_NBODY_PANIC`         | `panic`         | A core panic was caught with std enabled        |
| 5    | `RM_NBODY_UNKNOWN_ERROR` | `unknown_error` | A core error variant unknown to this version    |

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

### Error details

The final argument of every fallible function is caller-owned
`rm_nbody_error_detail *detail`; `NULL` is allowed. It has size 208 bytes on every
target, with this layout:

| Member         | C type    | Byte offset |
| -------------- | --------- | ----------- |
| code           | int32_t   | 0           |
| set            | uint32_t  | 4           |
| expected       | uint64_t  | 8           |
| found          | uint64_t  | 16          |
| index          | uint64_t  | 24          |
| expected_value | double    | 32          |
| found_value    | double    | 40          |
| field          | char[32]  | 48          |
| reason         | char[128] | 80          |

`code` equals the returned code. `set` indicates which numeric fields are valid:

| Bit constant                     | Value | Numeric field  |
| -------------------------------- | ----- | -------------- |
| `RM_NBODY_DETAIL_EXPECTED`       | 1     | expected       |
| `RM_NBODY_DETAIL_FOUND`          | 2     | found          |
| `RM_NBODY_DETAIL_INDEX`          | 4     | index          |
| `RM_NBODY_DETAIL_EXPECTED_VALUE` | 8     | expected_value |
| `RM_NBODY_DETAIL_FOUND_VALUE`    | 16    | found_value    |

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

`mu` has one value per body. Positions, velocities, accelerations and Jacobi arrays have three consecutive values per body in `x y z` order. For example, two positions occupy six values and use `pos_len = 2`. System arrays must be nonempty and have matching body counts. The caller owns every array and must provide aligned pointers valid for the stated sizes. A changed array may not overlap another array of the same call. Read-only inputs may overlap. Arrays changed in place retain what the Rust function left in them, including after an error.

The `double` functions use 64-bit floats. The `_f32` functions use `float` (32-bit). Use one consistent unit set: length `L`, time `t`, `mu = G m` in `L³/t²`, position and softening in `L`, velocity in `L/t` and acceleration in `L/t²`. Energy, momentum and angular momentum are `G` times the physical quantities, in `L⁵/t⁴`, `L⁴/t³` and `L⁵/t³`. Divide by your `G` to recover physical quantities. Eccentricity and virial ratio are dimensionless. The library does not convert units.

## Accuracy

The Rust core was compared with reference values that were worked out with 60 digits of precision, and with numpy and SciPy results for the trajectory checks. The [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) lists 3,276 compared cases. The largest error in it is 4.607e6, in units of `eps * scale` (`eps` is the rounding step of the number type, `scale` is the size of the result), for `triple_jump8` in `f64`. High-order steps can have large rounding errors in sensitive systems. The checks measure agreement with the stated formulas. They do not measure long-run energy conservation or speed. Each C result has the bits of the Rust result for the same inputs and precision.

## Release notes

- Unreleased: the C library is in this repository. It is in no package registry. The page of each function in this document is new.
- 0.1.1 (2026-12-08): version 0.1.1 of the Rust core. Fixes to the package files and the documentation.
- 0.1.0 (2026-12-08): first release of the Rust core on crates.io. The functions of the core are the base of the C library.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue: https://github.com/ricemath/ricemath-nbody/issues

## Technical notes

For a microcontroller with the Rust target installed, build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-nbody-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Link it with your firmware and target runtime. This freestanding library contains a
panic handler that loops. Link only one Rust static library into the final image.

The header is generated from the C exports, including the error-detail layout. The gate checks that the committed header equals the generated header.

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

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
