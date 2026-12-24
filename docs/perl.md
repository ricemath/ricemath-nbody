# Math::RiceMath::Nbody, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

The Perl module `Math::RiceMath::Nbody` has 43 functions. Each one has a double precision name and a single precision name that ends in `_f32`.

## Install

The module is on CPAN. Install it with `cpanm`. See [the module on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Nbody).

`cpanm` installs the C library through the runtime dependency `Alien::RiceMath`, along with the Perl module:

```sh
cpanm Math::RiceMath::Nbody
```

To use an existing C library, set `RICEMATH_NBODY_LIB` to its absolute path before the first call. Prebuilt libraries are available from [the releases page](https://github.com/ricemath/ricemath-nbody/releases).

To build from source, use a checkout of this repository. The library is built with Cargo.

```sh
git clone https://github.com/ricemath/ricemath-nbody.git
cd ricemath-nbody
cargo build --release -p ricemath-nbody-capi
perl -Iperl/lib perl/examples/example.pl
```

- Perl version: 5.20 or newer.
- Dependencies: Alien::RiceMath and FFI::Platypus 2.00 or newer. `cpanm` installs them.
- Platforms: Linux (`libricemath_nbody_capi.so`) and macOS (`libricemath_nbody_capi.dylib`).
- The loader checks `RICEMATH_NBODY_LIB`, Alien::RiceMath, the installed share directory, FFI::CheckLib, system directories, then `target/release/` of the checkout. The Alien step accepts only this module's platform library filenames.
- To install the module itself, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. These commands do not install prerequisites; use `cpanm` to install the C library through Alien::RiceMath, or set `RICEMATH_NBODY_LIB` to an existing library.

Import line. There are no default exports, so name the functions you need:

```perl
use Math::RiceMath::Nbody qw(energy closest_pair);
```

## Quick start

This program gets results from four functions and then shows an error.

```perl
package main;

use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Nbody qw(energy angular_momentum min_free_fall_time closest_pair hill_radius);

my $mu  = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];

printf "energy %.6f\n", energy( $mu, $pos, $vel, 0 );
my $angular = angular_momentum( $mu, $pos, $vel );
printf "angular_momentum %.6f %.6f %.6f\n", @{$angular};
printf "min_free_fall_time %.6f\n",         min_free_fall_time( $mu, $pos );
my $pair = closest_pair($pos);
printf "closest_pair %d %d %.6f\n", @{$pair}{qw(i j distance)};

my $ok = eval { hill_radius( 1, 1, 0.1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Nbody::Error::InvalidInput');
    printf "hill_radius status %d kind %s position %d field %s\n",
        $error->status, $error->kind_name, $error->position, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
energy -0.050000
angular_momentum 0.000000 0.000000 0.100000
min_free_fall_time 0.953463
closest_pair 0 1 1.000000
hill_radius status 513 kind invalid_input position 1 field e
```

This shorter program shows the error only. It catches the exception with `eval`, and it reads the fields of the exception object.

```perl
use strict;
use warnings;
use Math::RiceMath::Nbody qw(hill_radius);

my $ok = eval { hill_radius( 1, 1, 0.1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Nbody::Error::InvalidInput');
    printf "hill_radius status %d kind %s position %d field %s\n",
        $error->status, $error->kind_name, $error->position, $error->field;
}
```

<!-- expected output of the error program -->

```text
hill_radius status 513 kind invalid_input position 1 field e
```

## Functions

Every row lists both exported names. The first uses f64, and the `_f32` name
rounds inputs to f32 and returns the C f32 results as Perl numbers. A vector is
an array reference of three numbers; `mu` is an array reference of scalars;
`pos`, `vel`, `acc` and other body arrays are array references of vector array
references. Use nonempty, matching body counts for system calls. Allocate work
and output arrays with one three-component row per body before the call.
`steps` is a uint32 count; use an integer from 0 to 4294967295. Integrator `dt`
may be negative or zero. `softening` is finite and nonnegative.

Arguments below are positional. Results in braces are hash references, and
results in brackets are array references. A function described as in place has
no return value; use the changed arrays. Work buffers are also written back.
`corr` is `[pos_c, vel_c]`, two body arrays that retain compensation between calls;
initialize both to zero. Keep each writable argument separate: the binding copies
arguments into separate C buffers, so aliased Perl arrays do not model C aliases.

Use consistent length `L` and time `t` units: `mu = G m` has units `L³/t²`,
positions and softening `L`, velocities `L/t`, and acceleration `L/t²`. Energy,
momentum and angular momentum are `G` times their physical quantities. The
binding does not convert units. See the [C API](c-api.md) and
[function guide](guide/index.md) for domains and methods.

| f64 function                   | f32 function                       | Arguments                                     | Result or changed arrays                  |
| ------------------------------ | ---------------------------------- | --------------------------------------------- | ----------------------------------------- |
| `kick`                         | `kick_f32`                         | vel, acc, h                                   | vel in place                              |
| `drift`                        | `drift_f32`                        | pos, vel, h                                   | pos in place                              |
| `add`                          | `add_f32`                          | a, b                                          | three-component vector                    |
| `sub`                          | `sub_f32`                          | a, b                                          | three-component vector                    |
| `scale`                        | `scale_f32`                        | s, a                                          | three-component vector                    |
| `dot`                          | `dot_f32`                          | a, b                                          | scalar                                    |
| `cross`                        | `cross_f32`                        | a, b                                          | three-component vector                    |
| `norm`                         | `norm_f32`                         | a                                             | scalar                                    |
| `closest_pair`                 | `closest_pair_f32`                 | pos                                           | `{i, j, distance}`; zero-based indices    |
| `linear_closest_approach`      | `linear_closest_approach_f32`      | r1, v1, r2, v2, dt                            | `{time, distance}`                        |
| `linear_collision_time`        | `linear_collision_time_f32`        | r1, v1, r2, v2, radius_sum, dt                | scalar time, or undef without a collision |
| `merge_pair`                   | `merge_pair_f32`                   | mu1, r1, v1, mu2, r2, v2                      | `{mu, pos, vel}`                          |
| `changeover_weight`            | `changeover_weight_f32`            | r, r_crit                                     | scalar                                    |
| `changeover_weight_derivative` | `changeover_weight_derivative_f32` | r, r_crit                                     | scalar                                    |
| `mutual_hill_radius`           | `mutual_hill_radius_f32`           | a1, a2, mu1, mu2, mu_central                  | scalar                                    |
| `accelerations`                | `accelerations_f32`                | mu, pos, softening, acc                       | acc in place                              |
| `energy`                       | `energy_f32`                       | mu, pos, vel, softening                       | scalar scaled energy                      |
| `yoshida4`                     | `yoshida4_f32`                     | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `triple_jump6`                 | `triple_jump6_f32`                 | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `triple_jump8`                 | `triple_jump8_f32`                 | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `suzuki4`                      | `suzuki4_f32`                      | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `suzuki6`                      | `suzuki6_f32`                      | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `momentum`                     | `momentum_f32`                     | mu, vel                                       | three-component vector                    |
| `angular_momentum`             | `angular_momentum_f32`             | mu, pos, vel                                  | three-component vector                    |
| `center_of_mass`               | `center_of_mass_f32`               | mu, pos, vel                                  | `{pos, vel}`                              |
| `to_center_of_mass_frame`      | `to_center_of_mass_frame_f32`      | mu, pos, vel                                  | pos, vel in place                         |
| `moment_of_inertia`            | `moment_of_inertia_f32`            | mu, pos                                       | scalar                                    |
| `moment_of_inertia_rate`       | `moment_of_inertia_rate_f32`       | mu, pos, vel                                  | scalar                                    |
| `inertia_tensor`               | `inertia_tensor_f32`               | mu, pos                                       | three rows of three components            |
| `to_jacobi`                    | `to_jacobi_f32`                    | mu, pos, vel, out_pos, out_vel                | out_pos, out_vel in place                 |
| `from_jacobi`                  | `from_jacobi_f32`                  | mu, pos, vel, out_pos, out_vel                | out_pos, out_vel in place                 |
| `kepler_drift`                 | `kepler_drift_f32`                 | gm, pos, vel, dt                              | `{pos, vel}`                              |
| `wisdom_holman`                | `wisdom_holman_f32`                | mu, pos, vel, acc, jpos, jvel, dt, steps      | pos, vel in place; acc, jpos, jvel work   |
| `leapfrog_kdk`                 | `leapfrog_kdk_f32`                 | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `leapfrog_dkd`                 | `leapfrog_dkd_f32`                 | mu, pos, vel, acc, softening, dt, steps       | pos, vel in place; acc work               |
| `leapfrog_kdk_compensated`     | `leapfrog_kdk_compensated_f32`     | mu, pos, vel, acc, corr, softening, dt, steps | pos, vel, corr in place; acc work         |
| `min_free_fall_time`           | `min_free_fall_time_f32`           | mu, pos                                       | scalar time                               |
| `min_crossing_time`            | `min_crossing_time_f32`            | pos, vel                                      | scalar time                               |
| `hill_radius`                  | `hill_radius_f32`                  | a, e, mu_body, mu_central                     | scalar length                             |
| `virial_ratio`                 | `virial_ratio_f32`                 | mu, pos, vel, softening                       | scalar dimensionless ratio                |
| `pair_semi_major_axis`         | `pair_semi_major_axis_f32`         | mu_pair, dr, dv                               | scalar length                             |
| `pair_eccentricity`            | `pair_eccentricity_f32`            | mu_pair, dr, dv                               | scalar eccentricity                       |
| `min_pair_period`              | `min_pair_period_f32`              | mu, pos, vel                                  | scalar time                               |

Stage calls `kick` and `drift` update entries up to the shorter array length;
stages and vector arithmetic do not check finite values. Encounter interval
`dt` must be nonnegative. `closest_pair` needs at least two bodies. Zero `mu`
denotes a test particle.

The index above is the table. These links go to the sections:

[`kick`](#kick), [`drift`](#drift), [`add`](#add), [`sub`](#sub), [`scale`](#scale), [`dot`](#dot), [`cross`](#cross), [`norm`](#norm), [`accelerations`](#accelerations), [`energy`](#energy), [`momentum`](#momentum), [`angular_momentum`](#angular_momentum), [`center_of_mass`](#center_of_mass), [`to_center_of_mass_frame`](#to_center_of_mass_frame), [`moment_of_inertia`](#moment_of_inertia), [`moment_of_inertia_rate`](#moment_of_inertia_rate), [`inertia_tensor`](#inertia_tensor), [`leapfrog_kdk`](#leapfrog_kdk), [`leapfrog_dkd`](#leapfrog_dkd), [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated), [`yoshida4`](#yoshida4), [`triple_jump6`](#triple_jump6), [`triple_jump8`](#triple_jump8), [`suzuki4`](#suzuki4), [`suzuki6`](#suzuki6), [`to_jacobi`](#to_jacobi), [`from_jacobi`](#from_jacobi), [`kepler_drift`](#kepler_drift), [`wisdom_holman`](#wisdom_holman), [`closest_pair`](#closest_pair), [`linear_closest_approach`](#linear_closest_approach), [`linear_collision_time`](#linear_collision_time), [`merge_pair`](#merge_pair), [`changeover_weight`](#changeover_weight), [`changeover_weight_derivative`](#changeover_weight_derivative), [`mutual_hill_radius`](#mutual_hill_radius), [`min_free_fall_time`](#min_free_fall_time), [`min_crossing_time`](#min_crossing_time), [`hill_radius`](#hill_radius), [`virial_ratio`](#virial_ratio), [`pair_semi_major_axis`](#pair_semi_major_axis), [`pair_eccentricity`](#pair_eccentricity), [`min_pair_period`](#min_pair_period).

### `kick`

- **In plain words:** Changes each velocity by the pull on the body over a time `h`. You use it as one half of a leapfrog step.
- **Call:** `Math::RiceMath::Nbody::kick($vel, $acc, $h)` (import it with `use Math::RiceMath::Nbody qw(kick);`). For single precision, call `kick_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit             | Meaning                                        | Limits                |
| ----- | ----------------------------------------------------------------- | ---------------- | ---------------------------------------------- | --------------------- |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time  | The velocity of each body, in length per time. | Same length as `acc`. |
| `acc` | array reference of vectors (each an array reference of 3 numbers) | length per time² | The pull on each body, in length per time².    | Same length as `vel`. |
| `h`   | number                                                            | time             | The time to apply the pull.                    | Any number.           |

- **Result:** Nothing is returned. `vel` holds the new velocities.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(kick);

my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $h = 0.5;
kick($vel, $acc, $h);
printf "%.6g %.6g %.6g\n", @{$_} for @{$vel};
```

```text
0 0 0
0 1 0
```

- **Method:** Adds `h` times `acc` to each velocity.

### `drift`

- **In plain words:** Moves each body by its velocity over a time `h`. You use it as the other half of a leapfrog step.
- **Call:** `Math::RiceMath::Nbody::drift($pos, $vel, $h)` (import it with `use Math::RiceMath::Nbody qw(drift);`). For single precision, call `drift_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit            | Meaning                                        | Limits                |
| ----- | ----------------------------------------------------------------- | --------------- | ---------------------------------------------- | --------------------- |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length          | The position of each body, in length.          | Same length as `vel`. |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time | The velocity of each body, in length per time. | Same length as `pos`. |
| `h`   | number                                                            | time            | The time to move.                              | Any number.           |

- **Result:** Nothing is returned. `pos` holds the new positions.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(drift);

my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $h = 0.5;
drift($pos, $vel, $h);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0 0 0
1 0.5 0
```

- **Method:** Adds `h` times `vel` to each position.

### `add`

- **In plain words:** Adds two vectors, part by part.
- **Call:** `Math::RiceMath::Nbody::add($a, $b)` (import it with `use Math::RiceMath::Nbody qw(add);`). For single precision, call `add_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit        | Meaning                        | Limits         |
| ---- | ---------------------------- | ----------- | ------------------------------ | -------------- |
| `a`  | array reference of 3 numbers | any unit    | The first vector `[x, y, z]`.  | Three numbers. |
| `b`  | array reference of 3 numbers | same as `a` | The second vector `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the unit of the inputs.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(add);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
my $r = add($a, $b);
printf "%.6g %.6g %.6g\n", @{$r};
```

```text
5 7 9
```

- **Method:** Adds the parts one by one.

### `sub`

- **In plain words:** Subtracts the second vector from the first, part by part.
- **Call:** `Math::RiceMath::Nbody::sub($a, $b)` (import it with `use Math::RiceMath::Nbody qw(sub);`). For single precision, call `sub_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit        | Meaning                             | Limits         |
| ---- | ---------------------------- | ----------- | ----------------------------------- | -------------- |
| `a`  | array reference of 3 numbers | any unit    | The first vector `[x, y, z]`.       | Three numbers. |
| `b`  | array reference of 3 numbers | same as `a` | The vector to subtract `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the unit of the inputs.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(sub);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
my $r = Math::RiceMath::Nbody::sub($a, $b);
printf "%.6g %.6g %.6g\n", @{$r};
```

```text
-3 -3 -3
```

- **Method:** Subtracts the parts one by one.

### `scale`

- **In plain words:** Multiplies a vector by one number.
- **Call:** `Math::RiceMath::Nbody::scale($s, $a)` (import it with `use Math::RiceMath::Nbody qw(scale);`). For single precision, call `scale_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit     | Meaning                 | Limits         |
| ---- | ---------------------------- | -------- | ----------------------- | -------------- |
| `s`  | number                       | any unit | The factor.             | Any number.    |
| `a`  | array reference of 3 numbers | any unit | The vector `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the product of the two units.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(scale);

my $s = 2;
my $a = [ 1, 2, 3 ];
my $r = scale($s, $a);
printf "%.6g %.6g %.6g\n", @{$r};
```

```text
2 4 6
```

- **Method:** Multiplies each part by `s`.

### `dot`

- **In plain words:** Gives the dot product of two vectors. It is large when the vectors point the same way.
- **Call:** `Math::RiceMath::Nbody::dot($a, $b)` (import it with `use Math::RiceMath::Nbody qw(dot);`). For single precision, call `dot_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit     | Meaning                        | Limits         |
| ---- | ---------------------------- | -------- | ------------------------------ | -------------- |
| `a`  | array reference of 3 numbers | any unit | The first vector `[x, y, z]`.  | Three numbers. |
| `b`  | array reference of 3 numbers | any unit | The second vector `[x, y, z]`. | Three numbers. |

- **Result:** One number, in the product of the two units.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(dot);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
my $r = dot($a, $b);
printf "%.6g\n", $r;
```

```text
32
```

- **Method:** Adds the products of the matching parts.

### `cross`

- **In plain words:** Gives the cross product of two vectors. The result is at right angles to both.
- **Call:** `Math::RiceMath::Nbody::cross($a, $b)` (import it with `use Math::RiceMath::Nbody qw(cross);`). For single precision, call `cross_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit     | Meaning                        | Limits         |
| ---- | ---------------------------- | -------- | ------------------------------ | -------------- |
| `a`  | array reference of 3 numbers | any unit | The first vector `[x, y, z]`.  | Three numbers. |
| `b`  | array reference of 3 numbers | any unit | The second vector `[x, y, z]`. | Three numbers. |

- **Result:** A vector `[x, y, z]`, in the product of the two units.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(cross);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
my $r = cross($a, $b);
printf "%.6g %.6g %.6g\n", @{$r};
```

```text
-3 6 -3
```

- **Method:** Uses the usual formula with three products and three differences.

### `norm`

- **In plain words:** Gives the length of a vector.
- **Call:** `Math::RiceMath::Nbody::norm($a)` (import it with `use Math::RiceMath::Nbody qw(norm);`). For single precision, call `norm_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit     | Meaning                 | Limits         |
| ---- | ---------------------------- | -------- | ----------------------- | -------------- |
| `a`  | array reference of 3 numbers | any unit | The vector `[x, y, z]`. | Three numbers. |

- **Result:** One number, in the unit of the input.
- **Errors:** None for wrong values: the function does not check them. A wrong argument shape stops the call with `croak` before it reaches the C library.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(norm);

my $a = [ 1, 2, 3 ];
my $r = norm($a);
printf "%.6g\n", $r;
```

```text
3.74166
```

- **Method:** Takes the square root of the dot product of the vector with itself.

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:** `Math::RiceMath::Nbody::accelerations($mu, $pos, $softening, $acc)` (import it with `use Math::RiceMath::Nbody qw(accelerations);`). For single precision, call `accelerations_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.     |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.           |

- **Result:** The pull on each body, written into `acc`, in length per time².
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(accelerations);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $softening = 0;
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
accelerations($mu, $pos, $softening, $acc);
printf "%.6g %.6g %.6g\n", @{$_} for @{$acc};
```

```text
0.1 0 0
-1 0 0
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:** `Math::RiceMath::Nbody::energy($mu, $pos, $vel, $softening)` (import it with `use Math::RiceMath::Nbody qw(energy);`). For single precision, call `energy_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.     |

- **Result:** One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(energy);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $softening = 0;
my $r = energy($mu, $pos, $vel, $softening);
printf "%.6g\n", $r;
```

```text
-0.05
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:** `Math::RiceMath::Nbody::momentum($mu, $vel)` (import it with `use Math::RiceMath::Nbody qw(momentum);`). For single precision, call `momentum_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(momentum);

my $mu = [ 1, 0.1 ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $r = momentum($mu, $vel);
printf "%.6g %.6g %.6g\n", @{$r};
```

```text
0 0.1 0
```

- **Method:** Adds the mass times the velocity of every body.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:** `Math::RiceMath::Nbody::angular_momentum($mu, $pos, $vel)` (import it with `use Math::RiceMath::Nbody qw(angular_momentum);`). For single precision, call `angular_momentum_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(angular_momentum);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $r = angular_momentum($mu, $pos, $vel);
printf "%.6g %.6g %.6g\n", @{$r};
```

```text
0 0 0.1
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:** `Math::RiceMath::Nbody::center_of_mass($mu, $pos, $vel)` (import it with `use Math::RiceMath::Nbody qw(center_of_mass);`). For single precision, call `center_of_mass_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** Two triples: the balance point, then its velocity.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(center_of_mass);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $r = center_of_mass($mu, $pos, $vel);
printf "%.6g %.6g %.6g\n", @{$r->{pos}};
printf "%.6g %.6g %.6g\n", @{$r->{vel}};
```

```text
0.0909091 0 0
0 0.0909091 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:** `Math::RiceMath::Nbody::to_center_of_mass_frame($mu, $pos, $vel)` (import it with `use Math::RiceMath::Nbody qw(to_center_of_mass_frame);`). For single precision, call `to_center_of_mass_frame_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** Nothing is returned. `pos` and `vel` hold the shifted values.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(to_center_of_mass_frame);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
to_center_of_mass_frame($mu, $pos, $vel);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
printf "%.6g %.6g %.6g\n", @{$_} for @{$vel};
```

```text
-0.0909091 0 0
0.909091 0 0
0 -0.0909091 0
0 0.909091 0
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:** `Math::RiceMath::Nbody::moment_of_inertia($mu, $pos)` (import it with `use Math::RiceMath::Nbody qw(moment_of_inertia);`). For single precision, call `moment_of_inertia_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** One number, in length⁵ per time².
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(moment_of_inertia);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $r = moment_of_inertia($mu, $pos);
printf "%.6g\n", $r;
```

```text
0.0909091
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:** `Math::RiceMath::Nbody::moment_of_inertia_rate($mu, $pos, $vel)` (import it with `use Math::RiceMath::Nbody qw(moment_of_inertia_rate);`). For single precision, call `moment_of_inertia_rate_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** One number, in length⁵ per time³.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(moment_of_inertia_rate);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $r = moment_of_inertia_rate($mu, $pos, $vel);
printf "%.6g\n", $r;
```

```text
0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:** `Math::RiceMath::Nbody::inertia_tensor($mu, $pos)` (import it with `use Math::RiceMath::Nbody qw(inertia_tensor);`). For single precision, call `inertia_tensor_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** A 3 by 3 table, in length⁵ per time².
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(inertia_tensor);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $r = inertia_tensor($mu, $pos);
printf "%.6g %.6g %.6g\n", @{$_} for @{$r};
```

```text
0 0 0
0 0.0909091 0
0 0 0.0909091
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:** `Math::RiceMath::Nbody::leapfrog_kdk($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(leapfrog_kdk);`). For single precision, call `leapfrog_kdk_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(leapfrog_kdk);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
leapfrog_kdk($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.00049967 1.64987e-05 0
0.995003 0.099835 0
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:** `Math::RiceMath::Nbody::leapfrog_dkd($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(leapfrog_dkd);`). For single precision, call `leapfrog_dkd_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(leapfrog_dkd);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
leapfrog_dkd($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499651 1.67477e-05 0
0.995003 0.0998325 0
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:** `Math::RiceMath::Nbody::leapfrog_kdk_compensated($mu, $pos, $vel, $acc, $corr, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(leapfrog_kdk_compensated);`). For single precision, call `leapfrog_kdk_compensated_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit                     | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ------------------------ | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time²        | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length                   | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time          | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²         | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length                   | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `corr`      | array reference of vectors (each an array reference of 3 numbers) | length / length per time | Two work lists of one `[x, y, z]` triple for each body.          | They hold the rounding loss. Start them at 0 and keep them between calls.  |
| `dt`        | number                                                            | time units               | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count                    | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos`, `vel` and `corr` hold the new state.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(leapfrog_kdk_compensated);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $corr = [ [ [ 0, 0, 0 ], [ 0, 0, 0 ] ], [ [ 0, 0, 0 ], [ 0, 0, 0 ] ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
leapfrog_kdk_compensated($mu, $pos, $vel, $acc, $corr, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.00049967 1.64987e-05 0
0.995003 0.099835 0
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:** `Math::RiceMath::Nbody::yoshida4($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(yoshida4);`). For single precision, call `yoshida4_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(yoshida4);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
yoshida4($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998333 0
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:** `Math::RiceMath::Nbody::triple_jump6($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(triple_jump6);`). For single precision, call `triple_jump6_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(triple_jump6);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
triple_jump6($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:** `Math::RiceMath::Nbody::triple_jump8($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(triple_jump8);`). For single precision, call `triple_jump8_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(triple_jump8);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
triple_jump8($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:** `Math::RiceMath::Nbody::suzuki4($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(suzuki4);`). For single precision, call `suzuki4_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(suzuki4);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
suzuki4($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:** `Math::RiceMath::Nbody::suzuki6($mu, $pos, $vel, $acc, $softening, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(suzuki6);`). For single precision, call `suzuki6_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                     |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body.     |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc`       | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.             | The function writes into it. Its start values do not matter.               |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.         |
| `dt`        | number                                                            | time units        | The length of one time step.                                     | It is finite. It may be 0 or negative.                                     |
| `steps`     | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                | none                                                                       |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(suzuki6);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $softening = 0;
my $dt = 0.01;
my $steps = 10;
suzuki6($mu, $pos, $vel, $acc, $softening, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:** `Math::RiceMath::Nbody::to_jacobi($mu, $pos, $vel, $out_pos, $out_vel)` (import it with `use Math::RiceMath::Nbody qw(to_jacobi);`). For single precision, call `to_jacobi_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name      | Type                                                              | Unit              | Meaning                                                          | Limits                                                                                             |
| --------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `mu`      | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos`     | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                                                  |
| `vel`     | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                                                  |
| `out_pos` | array reference of vectors (each an array reference of 3 numbers) | length            | A work list for the result, one triple for each body.            | `out_vel`: the same for velocity.                                                                  |

- **Result:** Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(to_jacobi);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $out_pos = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $out_vel = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
to_jacobi($mu, $pos, $vel, $out_pos, $out_vel);
printf "%.6g %.6g %.6g\n", @{$_} for @{$out_pos};
printf "%.6g %.6g %.6g\n", @{$_} for @{$out_vel};
```

```text
0.0909091 0 0
1 0 0
0 0.0909091 0
0 1 0
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:** `Math::RiceMath::Nbody::from_jacobi($mu, $pos, $vel, $out_pos, $out_vel)` (import it with `use Math::RiceMath::Nbody qw(from_jacobi);`). For single precision, call `from_jacobi_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name      | Type                                                              | Unit              | Meaning                                               | Limits                                                                                             |
| --------- | ----------------------------------------------------------------- | ----------------- | ----------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `mu`      | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos`     | array reference of vectors (each an array reference of 3 numbers) | length            | The Jacobi positions from `to_jacobi`.                | `vel`: the Jacobi velocities.                                                                      |
| `out_pos` | array reference of vectors (each an array reference of 3 numbers) | length            | A work list for the result, one triple for each body. | `out_vel`: the same for velocity.                                                                  |

- **Result:** Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(from_jacobi);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $out_pos = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $out_vel = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
from_jacobi($mu, $pos, $vel, $out_pos, $out_vel);
printf "%.6g %.6g %.6g\n", @{$_} for @{$out_pos};
printf "%.6g %.6g %.6g\n", @{$_} for @{$out_vel};
```

```text
-0.0909091 0 0
0.909091 0 0
0 -0.0909091 0
0 0.909091 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:** `Math::RiceMath::Nbody::kepler_drift($gm, $pos, $vel, $dt)` (import it with `use Math::RiceMath::Nbody qw(kepler_drift);`). For single precision, call `kepler_drift_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                         | Unit              | Meaning                                               | Limits                            |
| ----- | ---------------------------- | ----------------- | ----------------------------------------------------- | --------------------------------- |
| `gm`  | number                       | length³ per time² | The gravity constant times the sum of the two masses. | It is finite and above 0.         |
| `pos` | array reference of 3 numbers | length            | The start position of one body relative to the other. | It is finite and not all zero.    |
| `vel` | array reference of 3 numbers | length per time   | The start relative velocity.                          | It is finite.                     |
| `dt`  | number                       | time units        | The time to move on.                                  | It is finite. It may be negative. |

- **Result:** Two triples: the new relative position and the new relative velocity.
- **Errors:** `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(kepler_drift);

my $gm = 1;
my $pos = [ 1, 0, 0 ];
my $vel = [ 0, 1, 0 ];
my $dt = 0.5;
my $r = kepler_drift($gm, $pos, $vel, $dt);
printf "%.6g %.6g %.6g\n", @{$r->{pos}};
printf "%.6g %.6g %.6g\n", @{$r->{vel}};
```

```text
0.877583 0.479426 0
-0.479426 0.877583 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:** `Math::RiceMath::Nbody::wisdom_holman($mu, $pos, $vel, $acc, $jpos, $jvel, $dt, $steps)` (import it with `use Math::RiceMath::Nbody qw(wisdom_holman);`). For single precision, call `wisdom_holman_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name    | Type                                                              | Unit              | Meaning                                                                   | Limits                                                                                             |
| ------- | ----------------------------------------------------------------- | ----------------- | ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `mu`    | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.                     | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos`   | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body.          | Each part is finite. The list is as long as `mu`. The function updates it.                         |
| `vel`   | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body.          | Each part is finite. The list is as long as `mu`. The function updates it.                         |
| `acc`   | array reference of vectors (each an array reference of 3 numbers) | length per time²  | A work list of one `[x, y, z]` triple for each body.                      | The function writes into it. Its start values do not matter.                                       |
| `jpos`  | array reference of vectors (each an array reference of 3 numbers) | length            | Work lists for Jacobi positions and velocities, one triple for each body. | none                                                                                               |
| `jvel`  | array reference of vectors (each an array reference of 3 numbers) | length per time   | Work lists for Jacobi positions and velocities, one triple for each body. | none                                                                                               |
| `dt`    | number                                                            | time units        | The length of one time step.                                              | It is finite. It may be 0 or negative.                                                             |
| `steps` | integer 0 to 4294967295                                           | count             | How many steps to take, a whole number from 0 up.                         | none                                                                                               |

- **Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(wisdom_holman);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $acc = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $jpos = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $jvel = [ [ 0, 0, 0 ], [ 0, 0, 0 ] ];
my $dt = 0.01;
my $steps = 10;
wisdom_holman($mu, $pos, $vel, $acc, $jpos, $jvel, $dt, $steps);
printf "%.6g %.6g %.6g\n", @{$_} for @{$pos};
```

```text
0.000499667 1.6665e-05 0
0.995003 0.0998334 0
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:** `Math::RiceMath::Nbody::closest_pair($pos)` (import it with `use Math::RiceMath::Nbody qw(closest_pair);`). For single precision, call `closest_pair_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit   | Meaning                                                          | Limits                                                   |
| ----- | ----------------------------------------------------------------- | ------ | ---------------------------------------------------------------- | -------------------------------------------------------- |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least two bodies. |

- **Result:** The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.
- **Errors:** A value is not finite, or there are fewer than two bodies, or the distance is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(closest_pair);

my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $r = closest_pair($pos);
printf "%d %d %.6g\n", @{$r}{qw(i j distance)};
```

```text
0 1 1
```

- **Method:** Compares the squared distance of every pair.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
- **Call:** `Math::RiceMath::Nbody::linear_closest_approach($r1, $v1, $r2, $v2, $dt)` (import it with `use Math::RiceMath::Nbody qw(linear_closest_approach);`). For single precision, call `linear_closest_approach_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name | Type                         | Unit            | Meaning                          | Limits                       |
| ---- | ---------------------------- | --------------- | -------------------------------- | ---------------------------- |
| `r1` | array reference of 3 numbers | length          | The positions of the two bodies. | Each is finite.              |
| `r2` | array reference of 3 numbers | length          | The positions of the two bodies. | Each is finite.              |
| `v1` | array reference of 3 numbers | length per time | Their velocities.                | Each is finite.              |
| `v2` | array reference of 3 numbers | length per time | Their velocities.                | Each is finite.              |
| `dt` | number                       | time            | The length of time to look at.   | It is finite and at least 0. |

- **Result:** Two numbers: the time of the closest pass, and the distance then.
- **Errors:** A value is not finite, `dt` is below 0, or the result is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(linear_closest_approach);

my $r1 = [ 0, 0, 0 ];
my $v1 = [ 1, 0, 0 ];
my $r2 = [ 3, 0, 0 ];
my $v2 = [ 0, 0, 0 ];
my $dt = 5;
my $r = linear_closest_approach($r1, $v1, $r2, $v2, $dt);
printf "%.6g %.6g\n", @{$r}{qw(time distance)};
```

```text
3 0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:** `Math::RiceMath::Nbody::linear_collision_time($r1, $v1, $r2, $v2, $radius_sum, $dt)` (import it with `use Math::RiceMath::Nbody qw(linear_collision_time);`). For single precision, call `linear_collision_time_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name         | Type                         | Unit            | Meaning                        | Limits                       |
| ------------ | ---------------------------- | --------------- | ------------------------------ | ---------------------------- |
| `r1`         | array reference of 3 numbers | length          | The positions of the centres.  | Each is finite.              |
| `r2`         | array reference of 3 numbers | length          | The positions of the centres.  | Each is finite.              |
| `v1`         | array reference of 3 numbers | length per time | Their velocities.              | Each is finite.              |
| `v2`         | array reference of 3 numbers | length per time | Their velocities.              | Each is finite.              |
| `radius_sum` | number                       | length          | The sum of the two radii.      | It is finite and at least 0. |
| `dt`         | number                       | time            | The length of time to look at. | It is finite and at least 0. |

- **Result:** The time of the first touch, or no value (`undef`) when they do not touch within `dt`.
- **Errors:** A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(linear_collision_time);

my $r1 = [ 0, 0, 0 ];
my $v1 = [ 1, 0, 0 ];
my $r2 = [ 3, 0, 0 ];
my $v2 = [ 0, 0, 0 ];
my $radius_sum = 1;
my $dt = 5;
my $t = linear_collision_time($r1, $v1, $r2, $v2, $radius_sum, $dt);
print defined $t ? sprintf( "%.6g", $t ) : "none", "\n";
```

```text
2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:** `Math::RiceMath::Nbody::merge_pair($mu1, $r1, $v1, $mu2, $r2, $v2)` (import it with `use Math::RiceMath::Nbody qw(merge_pair);`). For single precision, call `merge_pair_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                         | Unit              | Meaning                          | Limits                                                  |
| ----- | ---------------------------- | ----------------- | -------------------------------- | ------------------------------------------------------- |
| `mu1` | number                       | length³ per time² | The mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `mu2` | number                       | length³ per time² | The mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `r1`  | array reference of 3 numbers | length            | The positions.                   | Each is finite.                                         |
| `r2`  | array reference of 3 numbers | length            | The positions.                   | Each is finite.                                         |
| `v1`  | array reference of 3 numbers | length per time   | The velocities.                  | Each is finite.                                         |
| `v2`  | array reference of 3 numbers | length per time   | The velocities.                  | Each is finite.                                         |

- **Result:** Three values: the joined mass times `G`, the new position and the new velocity.
- **Errors:** A value is not finite, a mass is below 0, or both masses are 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(merge_pair);

my $mu1 = 1;
my $r1 = [ 0, 0, 0 ];
my $v1 = [ 0, 0, 0 ];
my $mu2 = 0.1;
my $r2 = [ 1, 0, 0 ];
my $v2 = [ 0, 1, 0 ];
my $r = merge_pair($mu1, $r1, $v1, $mu2, $r2, $v2);
printf "%.6g\n", $r->{mu};
printf "%.6g %.6g %.6g\n", @{$r->{pos}};
printf "%.6g %.6g %.6g\n", @{$r->{vel}};
```

```text
1.1
0.0909091 0 0
0 0.0909091 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:** `Math::RiceMath::Nbody::changeover_weight($r, $r_crit)` (import it with `use Math::RiceMath::Nbody qw(changeover_weight);`). For single precision, call `changeover_weight_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name     | Type   | Unit   | Meaning                                  | Limits                       |
| -------- | ------ | ------ | ---------------------------------------- | ---------------------------- |
| `r`      | number | length | The distance between the bodies.         | It is finite and at least 0. |
| `r_crit` | number | length | The distance where the weight reaches 1. | It is finite and above 0.    |

- **Result:** One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.
- **Errors:** A value is not finite, `r` is below 0, or `r_crit` is not above 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(changeover_weight);

my $r = 0.5;
my $r_crit = 1;
my $r = changeover_weight($r, $r_crit);
printf "%.6g\n", $r;
```

```text
0.396687
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
- **Call:** `Math::RiceMath::Nbody::changeover_weight_derivative($r, $r_crit)` (import it with `use Math::RiceMath::Nbody qw(changeover_weight_derivative);`). For single precision, call `changeover_weight_derivative_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name     | Type   | Unit   | Meaning                                  | Limits                       |
| -------- | ------ | ------ | ---------------------------------------- | ---------------------------- |
| `r`      | number | length | The distance between the bodies.         | It is finite and at least 0. |
| `r_crit` | number | length | The distance where the weight reaches 1. | It is finite and above 0.    |

- **Result:** One number: the slope, per length unit.
- **Errors:** A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(changeover_weight_derivative);

my $r = 0.5;
my $r_crit = 1;
my $r = changeover_weight_derivative($r, $r_crit);
printf "%.6g\n", $r;
```

```text
2.03221
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
- **Call:** `Math::RiceMath::Nbody::mutual_hill_radius($a1, $a2, $mu1, $mu2, $mu_central)` (import it with `use Math::RiceMath::Nbody qw(mutual_hill_radius);`). For single precision, call `mutual_hill_radius_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name         | Type   | Unit              | Meaning                                              | Limits                         |
| ------------ | ------ | ----------------- | ---------------------------------------------------- | ------------------------------ |
| `a1`         | number | length            | The orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0.    |
| `a2`         | number | length            | The orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0.    |
| `mu1`        | number | length³ per time² | The mass of each body times `G`.                     | Each is finite and at least 0. |
| `mu2`        | number | length³ per time² | The mass of each body times `G`.                     | Each is finite and at least 0. |
| `mu_central` | number | length³ per time² | The mass of the central body times `G`.              | It is finite and above 0.      |

- **Result:** One length.
- **Errors:** A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(mutual_hill_radius);

my $a1 = 1;
my $a2 = 1.5;
my $mu1 = 0.001;
my $mu2 = 0.0005;
my $mu_central = 1;
my $r = mutual_hill_radius($a1, $a2, $mu1, $mu2, $mu_central);
printf "%.6g\n", $r;
```

```text
0.0992126
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:** `Math::RiceMath::Nbody::min_free_fall_time($mu, $pos)` (import it with `use Math::RiceMath::Nbody qw(min_free_fall_time);`). For single precision, call `min_free_fall_time_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** One time. It is 0 when two bodies sit at the same place.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(min_free_fall_time);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $r = min_free_fall_time($mu, $pos);
printf "%.6g\n", $r;
```

```text
0.953463
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:** `Math::RiceMath::Nbody::min_crossing_time($pos, $vel)` (import it with `use Math::RiceMath::Nbody qw(min_crossing_time);`). For single precision, call `min_crossing_time_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit            | Meaning                                                          | Limits                                                 |
| ----- | ----------------------------------------------------------------- | --------------- | ---------------------------------------------------------------- | ------------------------------------------------------ |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length          | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least one body. |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `pos`.     |

- **Result:** One time.
- **Errors:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(min_crossing_time);

my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $r = min_crossing_time($pos, $vel);
printf "%.6g\n", $r;
```

```text
1
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:** `Math::RiceMath::Nbody::hill_radius($a, $e, $mu_body, $mu_central)` (import it with `use Math::RiceMath::Nbody qw(hill_radius);`). For single precision, call `hill_radius_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name         | Type   | Unit                  | Meaning                           | Limits                                |
| ------------ | ------ | --------------------- | --------------------------------- | ------------------------------------- |
| `a`          | number | length                | The orbit size (semi-major axis). | It is finite and above 0.             |
| `e`          | number | none (a plain number) | The orbit shape (eccentricity).   | It is finite, at least 0 and below 1. |
| `mu_body`    | number | length³ per time²     | The body mass times `G`.          | It is finite and at least 0.          |
| `mu_central` | number | length³ per time²     | The central mass times `G`.       | It is finite and above 0.             |

- **Result:** One length. It is 0 for a body with no mass.
- **Errors:** A value is not finite, or one is outside its range. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(hill_radius);

my $a = 1;
my $e = 0.1;
my $mu_body = 0.001;
my $mu_central = 1;
my $r = hill_radius($a, $e, $mu_body, $mu_central);
printf "%.6g\n", $r;
```

```text
0.0624025
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
- **Call:** `Math::RiceMath::Nbody::virial_ratio($mu, $pos, $vel, $softening)` (import it with `use Math::RiceMath::Nbody qw(virial_ratio);`). For single precision, call `virial_ratio_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name        | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----------- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`        | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos`       | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `vel`       | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `softening` | number                                                            | length            | A small length that keeps close pairs from giving huge forces.   | It is finite and at least 0. Use the same value for the whole run.     |

- **Result:** One number without unit.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(virial_ratio);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $softening = 0;
my $r = virial_ratio($mu, $pos, $vel, $softening);
printf "%.6g\n", $r;
```

```text
1
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:** `Math::RiceMath::Nbody::pair_semi_major_axis($mu_pair, $dr, $dv)` (import it with `use Math::RiceMath::Nbody qw(pair_semi_major_axis);`). For single precision, call `pair_semi_major_axis_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name      | Type                         | Unit              | Meaning                                               | Limits                         |
| --------- | ---------------------------- | ----------------- | ----------------------------------------------------- | ------------------------------ |
| `mu_pair` | number                       | length³ per time² | The gravity constant times the sum of the two masses. | It is finite and above 0.      |
| `dr`      | array reference of 3 numbers | length            | The relative position of the two bodies.              | It is finite and not all zero. |
| `dv`      | array reference of 3 numbers | length per time   | The relative velocity.                                | It is finite.                  |

- **Result:** One length. It is positive for a bound pair and negative for a free pair.
- **Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(pair_semi_major_axis);

my $mu_pair = 1.1;
my $dr = [ 1, 0, 0 ];
my $dv = [ 0, 1, 0 ];
my $r = pair_semi_major_axis($mu_pair, $dr, $dv);
printf "%.6g\n", $r;
```

```text
0.916667
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:** `Math::RiceMath::Nbody::pair_eccentricity($mu_pair, $dr, $dv)` (import it with `use Math::RiceMath::Nbody qw(pair_eccentricity);`). For single precision, call `pair_eccentricity_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name      | Type                         | Unit              | Meaning                                               | Limits                         |
| --------- | ---------------------------- | ----------------- | ----------------------------------------------------- | ------------------------------ |
| `mu_pair` | number                       | length³ per time² | The gravity constant times the sum of the two masses. | It is finite and above 0.      |
| `dr`      | array reference of 3 numbers | length            | The relative position of the two bodies.              | It is finite and not all zero. |
| `dv`      | array reference of 3 numbers | length per time   | The relative velocity.                                | It is finite.                  |

- **Result:** One number without unit.
- **Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(pair_eccentricity);

my $mu_pair = 1.1;
my $dr = [ 1, 0, 0 ];
my $dv = [ 0, 1, 0 ];
my $r = pair_eccentricity($mu_pair, $dr, $dv);
printf "%.6g\n", $r;
```

```text
0.0909091
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:** `Math::RiceMath::Nbody::min_pair_period($mu, $pos, $vel)` (import it with `use Math::RiceMath::Nbody qw(min_pair_period);`). For single precision, call `min_pair_period_f32` with the same arguments: it rounds the inputs to `f32`.
- **Inputs:**

| Name  | Type                                                              | Unit              | Meaning                                                          | Limits                                                                 |
| ----- | ----------------------------------------------------------------- | ----------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `mu`  | array reference of numbers                                        | length³ per time² | The mass of each body times the gravity constant `G`.            | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | array reference of vectors (each an array reference of 3 numbers) | length            | The position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |
| `vel` | array reference of vectors (each an array reference of 3 numbers) | length per time   | The velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`.                      |

- **Result:** One time.
- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. The call throws `Math::RiceMath::Nbody::Error::InvalidInput` when an input is wrong. Correct the input that the `field` accessor names. It throws `Math::RiceMath::Nbody::Error::NoValue` when the inputs are valid but no finite result exists. Change the values. Catch it with `eval` and test it with `->isa`.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(min_pair_period);

my $mu = [ 1, 0.1 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0 ] ];
my $r = min_pair_period($mu, $pos, $vel);
printf "%.6g\n", $r;
```

```text
5.25776
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Errors

Catch a call with `eval`, save `$@` immediately, and use `->isa` to check its
class, as in the example below. All binding exception classes inherit from
`Math::RiceMath::Nbody::Error` and stringify to their message:

| Class suffix under `Math::RiceMath::Nbody::Error::` | Meaning                                     |
| --------------------------------------------------- | ------------------------------------------- |
| `InvalidInput`                                      | C kind 1: invalid input                     |
| `NoValue`                                           | C kind 2: no finite result for valid inputs |
| `NullPointer`                                       | C kind 3: a required pointer is null        |
| `Panic`                                             | C kind 4: caught core panic                 |
| `UnknownError`                                      | C kind 5 or an unrecognized kind            |
| `LibraryNotFound`                                   | shared library path does not exist          |

For C errors, accessors include `status`, `kind`, `kind_name`, `position` (the
zero-based **C** argument position, including length arguments, or undef),
`field` (the core field name), `reason`, `message` and `set`. Accessors
`expected`, `found`, `index`, `expected_value` and `found_value` are defined only
when their corresponding bit in `set` is present; this C version sets none.
`LibraryNotFound` supplies a message rather than C detail fields.
For example, invalid eccentricity in `hill_radius` gives status 513, kind 1,
position 1 and field `e`. See [error details](c-api.md#error-details).

Wrong argument counts, wrong array-reference shapes and vectors with other than
three components croak before entering C. A missing FFI::Platypus dependency or
a shared library that exists but cannot be loaded may raise a loader error.
Do not assume every exception is a binding error object. Passing undef for an
array produces a null C pointer and a `NullPointer` exception. Changed arrays
are copied back even on a C error and can be partly changed. Each call owns its
buffers and detail record; no global error state is used.

## Number types

- Every function has an `f64` name and an `f32` name. The `f32` name rounds the inputs to single precision and returns the single precision results as Perl numbers.
- A vector is an array reference of three numbers. A list of bodies is an array reference of vectors.
- `steps` is an unsigned 32-bit integer: use a whole number from 0 to 4294967295.
- Perl numbers are double precision. A single precision result is widened to a Perl number.

## Uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change: same signature, same error messages, same result and the same bits, and no new argument or module.

To add an uncertainty, replace a number by a hash reference `{ value => ..., std_dev => ... }`. You can mix records and plain numbers; a plain number is an exact input (`std_dev` 0). The functions are `hill_radius`, `changeover_weight`, `changeover_weight_derivative`, `mutual_hill_radius` and `henon_units_hm86`. Plain call and uncertain call side by side:

```perl
use strict;
use warnings;
use Math::RiceMath::Nbody qw(hill_radius);

my $plain    = hill_radius( 1, 0.1, 0.001, 1 );
my $measured = hill_radius( { value => 1, std_dev => 0.01 }, 0.1, 0.001, 1 );
printf "%.6g\n",       $plain;
printf "%.6g %.6g\n", $measured->{value}, $measured->{std_dev};
```

```text
0.0624025
0.0624025 0.000624025
```

- The result is a hash reference with `value`, `std_dev`, `gradient` (one partial derivative for each input, in the order of the plain function) and `warnings`. `value` has the same bits as the plain result.
- The inputs count as independent. If they are linked, use `gradient` with your own correlation matrix: the variance is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`.
- `std_dev` has the unit of its input. A `std_dev` that is negative, infinite or NaN throws an error that names `std_dev`.
- If an input plus or minus 2 standard deviations leaves its range, the call gives the full result, adds `near_limit: <input>` to `warnings` and calls `carp`. A nominal value outside the range is an error, as in the plain call.
- An output that cannot be given is `undef`, and `unavailable` maps the output name to the reason.
- An `Uncertain` object of the RiceMath uncertain library throws an error, because its correlations would be lost. Pass `{ value => ..., std_dev => ... }`.

The tests are in `perl/t/07-uncertain.t`; they compare with `tests/data/uncertain_reference.tsv`.

## Accuracy

The tests compare each result with reference values that high-precision tools made: mpmath at 60 digits, and numpy and scipy in double precision. Each test row accepts an error of `k * eps * scale`: `eps` is the smallest step of the number type, `scale` is the size of the values in that row, and `k` is a factor for that row. The report counts the error in units of `eps * scale`. The largest error in the Rust validation report is 4.607e6 for `triple_jump8` in double precision (`f64`) and 4.707e5 for `triple_jump8` in single precision (`f32`). Both belong to the high-order steps, which can lose digits in sensitive systems. The checks measure agreement with the stated formulas. They do not measure long-run energy conservation or speed. The Perl module has no formulas of its own: it passes the numbers to the C library, which calls the Rust core. The replay test compares the Perl results with the results of the native C run, in the same number type.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

- **Unreleased:** The Perl module is in this repository. It is not on CPAN. It has all 43 functions, in `f64` and `f32`. New plain-language text for every function.
- **0.1.1 (2026-12-08):** The library version is 0.1.1. The Rust crate `ricemath-nbody` has this version on crates.io. Fixes to the package files and to the documentation.
- **0.1.0 (2026-12-08):** First version of the library, with these functions: `accelerations`, `energy`, `momentum`, `angular_momentum`, `center_of_mass`, `to_center_of_mass_frame`, `leapfrog_kdk`, `leapfrog_dkd`, `yoshida4`, `triple_jump6`, `triple_jump8`, `to_jacobi`, `from_jacobi`, `closest_pair`, `linear_closest_approach`, `min_free_fall_time`, `min_crossing_time`, `hill_radius`, `virial_ratio`, in `f32` and `f64`.

## Help

Report a fault or ask a question on the issues page: https://github.com/ricemath/ricemath-nbody/issues

## Technical notes

### How the binding is made

FFI::Platypus loads the [C library](c-api.md), which calls the Rust core. The Perl
binding has no numerical formulas: it packs inputs into C buffers, calls the
selected precision and unpacks the results. Its only runtime dependency outside
the Perl standard library is FFI::Platypus 2.00 or later. Perl 5.20 or later is
required. Tests use Test2::V0.

### Build and load details

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-nbody-capi
perl -Iperl/lib perl/examples/example.pl
```

Install FFI::Platypus first if it is not available in your Perl environment.
The default library is `target/release/libricemath_nbody_capi.so` on Linux or
`target/release/libricemath_nbody_capi.dylib` on macOS, relative to the checkout.
For another build, or after installing the Perl module, set `RICEMATH_NBODY_LIB`
to the absolute path of the shared library before making a call. The library is
loaded lazily on the first numerical call. For example:

```sh
export RICEMATH_NBODY_LIB="$PWD/target/release/libricemath_nbody_capi.so"
cd perl
perl Makefile.PL
make
make install
```

Installation does not build or bundle the C library. Import only the functions
you need with `use Math::RiceMath::Nbody qw(energy closest_pair);`.
There are no default exports.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` for every Perl source, and `podchecker` for modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3.
3. `perltidy --profile=perl/.perltidyrc -st` compared with each source.
4. Build the C shared library, generate native fixture results, and run
   `prove -I perl/lib -r perl/t` with `RICEMATH_NBODY_LIB` and
   `RICEMATH_NBODY_RESULTS` pointing to those build outputs.

The gate reports skipped tools or missing Perl dependencies; install the lint
tools, FFI::Platypus and Test2::V0 to exercise every Perl check. Exceptions use
only `## no critic (Policy::Name) -- reason`, on the smallest applicable scope.
No new dependencies are needed for the document or distribution tests.

`perl/t/10-replay.t` compares fixture results, status codes and detail fields
with the native run. `perl/t/20-docs.t` checks every exported name in the API
table, compares the Perl block below byte for byte with the script and compares
its output line by line with the expected block. An output mismatch names the
output line and its line number in `docs/perl.md`. `perl/t/21-dist.t` copies `perl/` to a temporary directory outside the
checkout, checks MANIFEST completeness, and runs `perl Makefile.PL`,
`make distcheck` and `make dist`. It checks that a nonempty tarball was made,
then removes the temporary copy. It skips with a reason if make is missing.
The test has a 45-second command budget; it leaves no build files in the tree.

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
