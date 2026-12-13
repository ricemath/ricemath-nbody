# Math::RiceMath::Nbody, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

The Perl module is `Math::RiceMath::Nbody`. It works with `f64` numbers, and with single precision through the names that end in `_f32`.

## Install

The module is in this repository and in no package registry. Build the shared C library, then use the module from the checkout:

```sh
git clone https://github.com/ricemath/ricemath-nbody.git
cd ricemath-nbody
cargo build --release -p ricemath-nbody-capi
perl -Iperl/lib perl/examples/example.pl
```

- Perl 5.20 or newer is needed, and the module FFI::Platypus 2.00 or newer. Linux and macOS are supported: the C library is `target/release/libricemath_nbody_capi.so` or `.dylib`.
- To use another build of the C library, set the variable `RICEMATH_NBODY_LIB` to its absolute path before the first call.
- Import line: `use Math::RiceMath::Nbody qw(energy closest_pair);`. There is no default export.

## Quick start

This program gets results and also shows an error. Run it from the repository root with `perl -Iperl/lib perl/examples/example.pl`:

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

This shorter program shows only the error:

```perl
use Math::RiceMath::Nbody qw(hill_radius);

my $ok = eval { hill_radius( 1, 1, 0.1, 1 ); 1 };
my $error = $@;
printf "%s %d %s\n", $error->kind_name, $error->status, $error->field;
```

```text
invalid_input 513 e
```

## Functions

All 43 functions are listed here. Each name has an `f64` form and an `_f32` form.

- A vector is an array reference of three numbers. A list of bodies is an array reference of vectors. `mu` is an array reference of numbers.
- Allocate work and output arrays with one three-part row for each body before the call. The binding writes the results back into them.
- `steps` is an integer from 0 to 4294967295. `softening` is finite and at least 0. Use consistent units: `mu` is mass times `G` in length³ per time².

| f64 function | f32 function | Arguments | Result or changed arrays | Section |
|---|---|---|---|---|
| `kick` | `kick_f32` | vel, acc, h | vel in place | [`kick`](#kick) |
| `drift` | `drift_f32` | pos, vel, h | pos in place | [`drift`](#drift) |
| `add` | `add_f32` | a, b | three-component vector | [`add`](#add) |
| `sub` | `sub_f32` | a, b | three-component vector | [`sub`](#sub) |
| `scale` | `scale_f32` | s, a | three-component vector | [`scale`](#scale) |
| `dot` | `dot_f32` | a, b | scalar | [`dot`](#dot) |
| `cross` | `cross_f32` | a, b | three-component vector | [`cross`](#cross) |
| `norm` | `norm_f32` | a | scalar | [`norm`](#norm) |
| `closest_pair` | `closest_pair_f32` | pos | `{i, j, distance}`; zero-based indices | [`closest_pair`](#closest_pair) |
| `linear_closest_approach` | `linear_closest_approach_f32` | r1, v1, r2, v2, dt | `{time, distance}` | [`linear_closest_approach`](#linear_closest_approach) |
| `linear_collision_time` | `linear_collision_time_f32` | r1, v1, r2, v2, radius_sum, dt | scalar time, or undef without a collision | [`linear_collision_time`](#linear_collision_time) |
| `merge_pair` | `merge_pair_f32` | mu1, r1, v1, mu2, r2, v2 | `{mu, pos, vel}` | [`merge_pair`](#merge_pair) |
| `changeover_weight` | `changeover_weight_f32` | r, r_crit | scalar | [`changeover_weight`](#changeover_weight) |
| `changeover_weight_derivative` | `changeover_weight_derivative_f32` | r, r_crit | scalar | [`changeover_weight_derivative`](#changeover_weight_derivative) |
| `mutual_hill_radius` | `mutual_hill_radius_f32` | a1, a2, mu1, mu2, mu_central | scalar | [`mutual_hill_radius`](#mutual_hill_radius) |
| `accelerations` | `accelerations_f32` | mu, pos, softening, acc | acc in place | [`accelerations`](#accelerations) |
| `energy` | `energy_f32` | mu, pos, vel, softening | scalar scaled energy | [`energy`](#energy) |
| `yoshida4` | `yoshida4_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`yoshida4`](#yoshida4) |
| `triple_jump6` | `triple_jump6_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`triple_jump6`](#triple_jump6) |
| `triple_jump8` | `triple_jump8_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`triple_jump8`](#triple_jump8) |
| `suzuki4` | `suzuki4_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`suzuki4`](#suzuki4) |
| `suzuki6` | `suzuki6_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`suzuki6`](#suzuki6) |
| `momentum` | `momentum_f32` | mu, vel | three-component vector | [`momentum`](#momentum) |
| `angular_momentum` | `angular_momentum_f32` | mu, pos, vel | three-component vector | [`angular_momentum`](#angular_momentum) |
| `center_of_mass` | `center_of_mass_f32` | mu, pos, vel | `{pos, vel}` | [`center_of_mass`](#center_of_mass) |
| `to_center_of_mass_frame` | `to_center_of_mass_frame_f32` | mu, pos, vel | pos, vel in place | [`to_center_of_mass_frame`](#to_center_of_mass_frame) |
| `moment_of_inertia` | `moment_of_inertia_f32` | mu, pos | scalar | [`moment_of_inertia`](#moment_of_inertia) |
| `moment_of_inertia_rate` | `moment_of_inertia_rate_f32` | mu, pos, vel | scalar | [`moment_of_inertia_rate`](#moment_of_inertia_rate) |
| `inertia_tensor` | `inertia_tensor_f32` | mu, pos | three rows of three components | [`inertia_tensor`](#inertia_tensor) |
| `to_jacobi` | `to_jacobi_f32` | mu, pos, vel, out_pos, out_vel | out_pos, out_vel in place | [`to_jacobi`](#to_jacobi) |
| `from_jacobi` | `from_jacobi_f32` | mu, pos, vel, out_pos, out_vel | out_pos, out_vel in place | [`from_jacobi`](#from_jacobi) |
| `kepler_drift` | `kepler_drift_f32` | gm, pos, vel, dt | `{pos, vel}` | [`kepler_drift`](#kepler_drift) |
| `wisdom_holman` | `wisdom_holman_f32` | mu, pos, vel, acc, jpos, jvel, dt, steps | pos, vel in place; acc, jpos, jvel work | [`wisdom_holman`](#wisdom_holman) |
| `leapfrog_kdk` | `leapfrog_kdk_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`leapfrog_kdk`](#leapfrog_kdk) |
| `leapfrog_dkd` | `leapfrog_dkd_f32` | mu, pos, vel, acc, softening, dt, steps | pos, vel in place; acc work | [`leapfrog_dkd`](#leapfrog_dkd) |
| `leapfrog_kdk_compensated` | `leapfrog_kdk_compensated_f32` | mu, pos, vel, acc, corr, softening, dt, steps | pos, vel, corr in place; acc work | [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated) |
| `min_free_fall_time` | `min_free_fall_time_f32` | mu, pos | scalar time | [`min_free_fall_time`](#min_free_fall_time) |
| `min_crossing_time` | `min_crossing_time_f32` | pos, vel | scalar time | [`min_crossing_time`](#min_crossing_time) |
| `hill_radius` | `hill_radius_f32` | a, e, mu_body, mu_central | scalar length | [`hill_radius`](#hill_radius) |
| `virial_ratio` | `virial_ratio_f32` | mu, pos, vel, softening | scalar dimensionless ratio | [`virial_ratio`](#virial_ratio) |
| `pair_semi_major_axis` | `pair_semi_major_axis_f32` | mu_pair, dr, dv | scalar length | [`pair_semi_major_axis`](#pair_semi_major_axis) |
| `pair_eccentricity` | `pair_eccentricity_f32` | mu_pair, dr, dv | scalar eccentricity | [`pair_eccentricity`](#pair_eccentricity) |
| `min_pair_period` | `min_pair_period_f32` | mu, pos, vel | scalar time | [`min_pair_period`](#min_pair_period) |

Words to know:

- **Body**: one object in the system, such as a star or a planet.
- **`mu`**: the mass of a body times the gravity constant `G`. The library uses `mu` and not the plain mass.
- **Softening**: a small length added to each distance. It stops the pull from growing without limit when two bodies come very close.
- **Step**: one small jump forward in time. A run is many steps.
- **Order**: how fast the error falls when you use smaller steps. A higher order is more exact.
- **Leapfrog**: a simple method to move bodies in time. It kicks the speed, then drifts the position.
- **Kick**: a change of velocity from the pull of the other bodies.
- **Drift**: a change of position from the present velocity.
- **Balance point (centre of mass)**: the average place of all the mass.
- **Momentum**: mass times velocity. The total stays the same in a closed system.
- **Angular momentum**: the amount of spin. The total stays the same in a closed system.
- **Energy**: the sum of the motion energy and the pull energy. It stays the same in a closed system.
- **Jacobi coordinates**: a way to describe each body relative to the balance point of the bodies before it.
- **Semi-major axis**: the size of an orbit.
- **Eccentricity**: how stretched an orbit is. 0 is a circle. Near 1 is a long thin shape.
- **Hill radius**: the size of the zone around a body in which its pull wins over the central body.
- **Virial ratio**: a number that tells if a system is in balance.
- **Symplectic**: a kind of method that keeps the energy error small over very long runs.

### `kick`

- **In plain words:** Changes each velocity by the pull on the body times a time step. It is the first and last part of one leapfrog step.
- **Call:** `kick( $vel, $acc, $h );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(kick);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `vel` | `array ref of rows of three numbers, changed in place` | length per time unit | The velocity of each body, one `[x, y, z]` triple for each body. | The function changes it. Each part is finite. |
| `acc` | `array ref of rows of three numbers` | length per time² | The pull on each body, one `[x, y, z]` triple for each body. | The list is as long as `vel`. |
| `h` | `number` | time units | The time step to apply. | It may be negative. |

- **Result:** no value; the changed arrays hold the result. No value. The function writes the new velocities into `vel`.
- **Errors:** a wrong argument count or rows without three parts make the call `croak` with a plain text message. The arrays keep the values the call changed before the failure.
- **Single precision:** `kick_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(kick);

my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ [ 0, -1, 0 ], [ -1, 0, 0 ], [ 0.5, 0.5, 0 ] ];
my $h = 0.5;
kick( $vel, $acc, $h );
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
vel[0] = 0 -0.5 0
vel[1] = -0.5 1 0.05
vel[2] = -0.45 0.25 0
```

- **Method:** Adds `h` times the pull to each velocity.

### `drift`

- **In plain words:** Moves each body along its present velocity for a time step. It is the middle part of one leapfrog step.
- **Call:** `drift( $pos, $vel, $h );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(drift);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | The position of each body, one `[x, y, z]` triple for each body. | The function changes it. |
| `vel` | `array ref of rows of three numbers` | length per time unit | The velocity of each body, one `[x, y, z]` triple for each body. | The list is as long as `pos`. |
| `h` | `number` | time units | The time step to apply. | It may be negative. |

- **Result:** no value; the changed arrays hold the result. No value. The function writes the new positions into `pos`.
- **Errors:** a wrong argument count or rows without three parts make the call `croak` with a plain text message. The arrays keep the values the call changed before the failure.
- **Single precision:** `drift_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(drift);

my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $h = 0.5;
drift( $pos, $vel, $h );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
```

```text
pos[0] = 0 0 0
pos[1] = 1 0.5 0.025
pos[2] = -0.35 2 0.1
```

- **Method:** Adds `h` times the velocity to each position.

### `add`

- **In plain words:** Adds two vectors part by part.
- **Call:** `my $result = add( $a, $b );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(add);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length | The first vector `[x, y, z]`. | none |
| `b` | `array ref of three numbers` | none | The second vector `[x, y, z]`. | none |

- **Result:** an array reference of three numbers. The sum, one vector `[x, y, z]`.
- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. `undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.
- **Single precision:** `add_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(add);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
printf "%.6g %.6g %.6g\n", @{ add( $a, $b ) };
```

```text
5 7 9
```

- **Method:** Adds each part of `a` to the same part of `b`.

### `sub`

- **In plain words:** Subtracts one vector from another part by part.
- **Call:** `my $result = sub( $a, $b );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(sub);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length | The first vector `[x, y, z]`. | none |
| `b` | `array ref of three numbers` | none | The vector `[x, y, z]` to subtract. | none |

- **Result:** an array reference of three numbers. The difference `a - b`, one vector `[x, y, z]`.
- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. `undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.
- **Single precision:** `sub_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(sub);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
printf "%.6g %.6g %.6g\n", @{ sub( $a, $b ) };
```

```text
-3 -3 -3
```

- **Method:** Subtracts each part of `b` from the same part of `a`.

### `scale`

- **In plain words:** Multiplies a vector by one number.
- **Call:** `my $result = scale( $s, $a );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(scale);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `number` | none | The number to multiply by. | none |
| `a` | `number` | length | The vector `[x, y, z]`. | none |

- **Result:** an array reference of three numbers. The scaled vector, one vector `[x, y, z]`.
- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. `undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.
- **Single precision:** `scale_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(scale);

my $s = 2;
my $a = [ 1, 2, 3 ];
printf "%.6g %.6g %.6g\n", @{ scale( $s, $a ) };
```

```text
2 4 6
```

- **Method:** Multiplies each part of `a` by `s`.

### `dot`

- **In plain words:** Gives the dot product of two vectors: one number that is large when the vectors point the same way.
- **Call:** `my $result = dot( $a, $b );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(dot);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length | The first vector `[x, y, z]`. | none |
| `b` | `array ref of three numbers` | none | The second vector `[x, y, z]`. | none |

- **Result:** a number. One number.
- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. `undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.
- **Single precision:** `dot_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(dot);

my $a = [ 1, 2, 3 ];
my $b = [ 4, 5, 6 ];
printf "%.6g\n", dot( $a, $b );
```

```text
32
```

- **Method:** Adds the products of the matching parts.

### `cross`

- **In plain words:** Gives the cross product of two vectors: a vector at right angles to both.
- **Call:** `my $result = cross( $a, $b );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(cross);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length | The first vector `[x, y, z]`. | none |
| `b` | `array ref of three numbers` | none | The second vector `[x, y, z]`. | none |

- **Result:** an array reference of three numbers. The cross product, one vector `[x, y, z]`.
- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. `undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.
- **Single precision:** `cross_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(cross);

my $a = [ 1, 0, 0 ];
my $b = [ 0, 1, 0 ];
printf "%.6g %.6g %.6g\n", @{ cross( $a, $b ) };
```

```text
0 0 1
```

- **Method:** Uses the standard right-handed cross product formula.

### `norm`

- **In plain words:** Gives the length of a vector.
- **Call:** `my $result = norm( $a );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(norm);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length | The vector `[x, y, z]`. | none |

- **Result:** a number. One number: the length of `a`. It is at least 0.
- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. `undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.
- **Single precision:** `norm_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(norm);

my $a = [ 3, 4, 0 ];
printf "%.6g\n", norm( $a );
```

```text
5
```

- **Method:** Takes the square root of the dot product of `a` with itself.

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:** `accelerations( $mu, $pos, $softening, $acc );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(accelerations);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |

- **Result:** no value; the changed arrays hold the result. The pull on each body, written into `acc`, in length per time².
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that `field` names.
- **Single precision:** `accelerations_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(accelerations);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $softening = 0.01;
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
accelerations( $mu, $pos, $softening, $acc );
printf "acc[%d] = %.6g %.6g %.6g\n", $_, @{ $acc->[$_] } for 0 .. $#{$acc};
```

```text
acc[0] = 0.00099985 0.000124528 6.2264e-06
acc[1] = -0.999895 8.91724e-05 4.45862e-06
acc[2] = 8.91724e-05 -0.249234 -0.0124617
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:** `my $result = energy( $mu, $pos, $vel, $softening );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(energy);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** a number. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that `field` names.
- **Single precision:** `energy_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(energy);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $softening = 0.01;
printf "%.6g\n", energy( $mu, $pos, $vel, $softening );
```

```text
-0.000626108
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:** `my $result = momentum( $mu, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(momentum);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** an array reference of three numbers. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. Correct the input that `field` names.
- **Single precision:** `momentum_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(momentum);

my $mu = [ 1, 0.001, 0.0005 ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
printf "%.6g %.6g %.6g\n", @{ momentum( $mu, $vel ) };
```

```text
-0.00035 0.001 5e-05
```

- **Method:** Adds the mass times the velocity of every body.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:** `my $result = angular_momentum( $mu, $pos, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(angular_momentum);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** an array reference of three numbers. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. Correct the input that `field` names.
- **Single precision:** `angular_momentum_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(angular_momentum);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
printf "%.6g %.6g %.6g\n", @{ angular_momentum( $mu, $pos, $vel ) };
```

```text
0 -8.5e-05 0.0017
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:** `my $result = center_of_mass( $mu, $pos, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(center_of_mass);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** a hash reference with `pos` and `vel`, each an array reference of three numbers. Two triples: the balance point, then its velocity.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Correct the input that `field` names.
- **Single precision:** `center_of_mass_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(center_of_mass);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $r = center_of_mass( $mu, $pos, $vel );
printf "%.6g %.6g %.6g\n", @{ $r->{pos} };
printf "%.6g %.6g %.6g\n", @{ $r->{vel} };
```

```text
0.000998502 0.000998502 4.99251e-05
-0.000349476 0.000998502 4.99251e-05
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:** `to_center_of_mass_frame( $mu, $pos, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(to_center_of_mass_frame);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the shifted values.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `field` names.
- **Single precision:** `to_center_of_mass_frame_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(to_center_of_mass_frame);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
to_center_of_mass_frame( $mu, $pos, $vel );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = -0.000998502 -0.000998502 -4.99251e-05
pos[1] = 0.999001 -0.000998502 -4.99251e-05
pos[2] = -0.000998502 1.999 0.0999501
vel[0] = 0.000349476 -0.000998502 -4.99251e-05
vel[1] = 0.000349476 0.999001 0.0499501
vel[2] = -0.699651 -0.000998502 -4.99251e-05
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:** `my $result = moment_of_inertia( $mu, $pos );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(moment_of_inertia);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** a number. One number, in length⁵ per time².
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `field` names.
- **Single precision:** `moment_of_inertia_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(moment_of_inertia);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
printf "%.6g\n", moment_of_inertia( $mu, $pos );
```

```text
0.003003
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:** `my $result = moment_of_inertia_rate( $mu, $pos, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(moment_of_inertia_rate);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** a number. One number, in length⁵ per time³.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `field` names.
- **Single precision:** `moment_of_inertia_rate_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(moment_of_inertia_rate);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
printf "%.6g\n", moment_of_inertia_rate( $mu, $pos, $vel );
```

```text
-1.30305e-06
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:** `my $result = inertia_tensor( $mu, $pos );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(inertia_tensor);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** an array reference of three rows, each an array reference of three numbers. A 3 by 3 table, in length⁵ per time².
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `field` names.
- **Single precision:** `inertia_tensor_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(inertia_tensor);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $r = inertia_tensor( $mu, $pos );
printf "%.6g %.6g %.6g\n", @{$_} for @{$r};
```

```text
0.002004 9.98502e-07 4.99251e-08
9.98502e-07 0.001004 -9.99501e-05
4.99251e-08 -9.99501e-05 0.002998
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:** `yoshida4( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(yoshida4);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `yoshida4_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(yoshida4);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
yoshida4( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:** `triple_jump6( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(triple_jump6);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `triple_jump6_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(triple_jump6);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
triple_jump6( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:** `triple_jump8( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(triple_jump8);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `triple_jump8_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(triple_jump8);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
triple_jump8( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:** `suzuki4( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(suzuki4);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `suzuki4_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(suzuki4);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
suzuki4( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:** `suzuki6( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(suzuki6);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `suzuki6_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(suzuki6);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
suzuki6( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.9878e-06 7.89136e-07 3.94568e-08
pos[1] = 0.995005 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.95996e-05 1.74454e-05 8.72269e-07
vel[1] = -0.0998223 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:** `my $result = closest_pair( $pos );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(closest_pair);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least two bodies. |

- **Result:** a hash reference with `i`, `j` (zero-based body indices) and `distance`. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, or there are fewer than two bodies, or the distance is not finite. Correct the input that `field` names.
- **Single precision:** `closest_pair_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(closest_pair);

my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $r = closest_pair( $pos );
printf "%d %d %.6g\n", @{$r}{qw(i j distance)};
```

```text
0 1 1
```

- **Method:** Compares the squared distance of every pair.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
- **Call:** `my $result = linear_closest_approach( $r1, $v1, $r2, $v2, $dt );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(linear_closest_approach);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `array ref of three numbers` | none | the positions of the two bodies. | Each is finite. |
| `v1` | `array ref of three numbers` | none | their velocities. | Each is finite. |
| `r2` | `array ref of three numbers` | none | the positions of the two bodies. | Each is finite. |
| `v2` | `array ref of three numbers` | none | their velocities. | Each is finite. |
| `dt` | `number` | time | the length of time to look at. | It is finite and at least 0. |

- **Result:** a hash reference with `time` and `distance`. Two numbers: the time of the closest pass, and the distance then.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, `dt` is below 0, or the result is not finite. Correct the input that `field` names.
- **Single precision:** `linear_closest_approach_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(linear_closest_approach);

my $r1 = [ 0, 0, 0 ];
my $v1 = [ 1, 0, 0 ];
my $r2 = [ 10, 0.5, 0 ];
my $v2 = [ -1, 0, 0 ];
my $dt = 10;
my $r = linear_closest_approach( $r1, $v1, $r2, $v2, $dt );
printf "%.6g %.6g\n", @{$r}{qw(time distance)};
```

```text
5 0.5
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:** `my $result = linear_collision_time( $r1, $v1, $r2, $v2, $radius_sum, $dt );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(linear_collision_time);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `array ref of three numbers` | none | the positions of the centres. | Each is finite. |
| `v1` | `array ref of three numbers` | none | their velocities. | Each is finite. |
| `r2` | `array ref of three numbers` | none | the positions of the centres. | Each is finite. |
| `v2` | `array ref of three numbers` | none | their velocities. | Each is finite. |
| `radius_sum` | `number` | length | the sum of the two radii. | It is finite and at least 0. |
| `dt` | `number` | time | the length of time to look at. | It is finite and at least 0. |

- **Result:** the collision time as a number, or `undef` when the bodies do not touch. The time of the first touch, or no value (`None`) when they do not touch within `dt`.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Correct the input that `field` names.
- **Single precision:** `linear_collision_time_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(linear_collision_time);

my $r1 = [ 0, 0, 0 ];
my $v1 = [ 1, 0, 0 ];
my $r2 = [ 10, 0.5, 0 ];
my $v2 = [ -1, 0, 0 ];
my $radius_sum = 1;
my $dt = 10;
my $t = linear_collision_time( $r1, $v1, $r2, $v2, $radius_sum, $dt );
printf "%.6g %s\n", $t, defined $t ? 'true' : 'false';
```

```text
4.56699 true
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:** `my $result = merge_pair( $mu1, $r1, $v1, $mu2, $r2, $v2 );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(merge_pair);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu1` | `number` | none | the mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `r1` | `array ref of three numbers` | none | the positions. | Each is finite. |
| `v1` | `array ref of three numbers` | none | the velocities. | Each is finite. |
| `mu2` | `number` | none | the mass of each body times `G`. | Each is finite and at least 0. At least one is above 0. |
| `r2` | `array ref of three numbers` | none | the positions. | Each is finite. |
| `v2` | `array ref of three numbers` | none | the velocities. | Each is finite. |

- **Result:** a hash reference with `mu`, `pos` and `vel`. Three values: the joined mass times `G`, the new position and the new velocity.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, a mass is below 0, or both masses are 0. Correct the input that `field` names.
- **Single precision:** `merge_pair_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(merge_pair);

my $mu1 = 1;
my $r1 = [ 0, 0, 0 ];
my $v1 = [ 1, 0, 0 ];
my $mu2 = 0.5;
my $r2 = [ 1, 0, 0 ];
my $v2 = [ 0, 1, 0 ];
my $r = merge_pair( $mu1, $r1, $v1, $mu2, $r2, $v2 );
printf "%.6g\n", $r->{mu};
printf "%.6g %.6g %.6g\n", @{ $r->{pos} };
printf "%.6g %.6g %.6g\n", @{ $r->{vel} };
```

```text
1.5
0.333333 0 0
0.666667 0.333333 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:** `my $result = changeover_weight( $r, $r_crit );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(changeover_weight);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length | the distance between the bodies. | It is finite and at least 0. |
| `r_crit` | `number` | length | the distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** a number. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, `r` is below 0, or `r_crit` is not above 0. Correct the input that `field` names.
- **Single precision:** `changeover_weight_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(changeover_weight);

my $r = 0.5;
my $r_crit = 1;
printf "%.6g\n", changeover_weight( $r, $r_crit );
```

```text
0.396687
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
- **Call:** `my $result = changeover_weight_derivative( $r, $r_crit );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(changeover_weight_derivative);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | length | the distance between the bodies. | It is finite and at least 0. |
| `r_crit` | `number` | length | the distance where the weight reaches 1. | It is finite and above 0. |

- **Result:** a number. One number: the slope, per length unit.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Correct the input that `field` names.
- **Single precision:** `changeover_weight_derivative_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(changeover_weight_derivative);

my $r = 0.5;
my $r_crit = 1;
printf "%.6g\n", changeover_weight_derivative( $r, $r_crit );
```

```text
2.03221
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
- **Call:** `my $result = mutual_hill_radius( $a1, $a2, $mu1, $mu2, $mu_central );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(mutual_hill_radius);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a1` | `number` | none | the orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `a2` | `number` | none | the orbit sizes (semi-major axes) of the two bodies. | Each is finite and above 0. |
| `mu1` | `number` | none | the mass of each body times `G`. | Each is finite and at least 0. |
| `mu2` | `number` | none | the mass of each body times `G`. | Each is finite and at least 0. |
| `mu_central` | `number` | none | the mass of the central body times `G`. | It is finite and above 0. |

- **Result:** a number. One length.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Correct the input that `field` names.
- **Single precision:** `mutual_hill_radius_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(mutual_hill_radius);

my $a1 = 1;
my $a2 = 1.5;
my $mu1 = 0.001;
my $mu2 = 0.0005;
my $mu_central = 1;
printf "%.6g\n", mutual_hill_radius( $a1, $a2, $mu1, $mu2, $mu_central );
```

```text
0.0992126
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:** `to_jacobi( $mu, $pos, $vel, $out_pos, $out_vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(to_jacobi);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `out_pos` | `array ref of rows of three numbers, changed in place` | none | a work list for the result, one triple for each body. | `out_vel`: the same for velocity. |
| `out_vel` | `array ref of rows of three numbers, changed in place` | none | A value for the call. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that `field` names.
- **Single precision:** `to_jacobi_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(to_jacobi);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $out_pos = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $out_vel = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
to_jacobi( $mu, $pos, $vel, $out_pos, $out_vel );
printf "out_pos[%d] = %.6g %.6g %.6g\n", $_, @{ $out_pos->[$_] } for 0 .. $#{$out_pos};
printf "out_vel[%d] = %.6g %.6g %.6g\n", $_, @{ $out_vel->[$_] } for 0 .. $#{$out_vel};
```

```text
out_pos[0] = 0.000998502 0.000998502 4.99251e-05
out_pos[1] = 1 0 0
out_pos[2] = -0.000999001 2 0.1
out_vel[0] = -0.000349476 0.000998502 4.99251e-05
out_vel[1] = 0 1 0.05
out_vel[2] = -0.7 -0.000999001 -4.995e-05
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:** `from_jacobi( $mu, $pos, $vel, $out_pos, $out_vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(from_jacobi);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `array ref of rows of three numbers` | none | the Jacobi positions from `to_jacobi`. | `vel`: the Jacobi velocities. |
| `vel` | `array ref of rows of three numbers` | none | A value for the call. | none |
| `out_pos` | `array ref of rows of three numbers, changed in place` | none | a work list for the result, one triple for each body. | `out_vel`: the same for velocity. |
| `out_vel` | `array ref of rows of three numbers, changed in place` | none | A value for the call. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that `field` names.
- **Single precision:** `from_jacobi_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(from_jacobi);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $out_pos = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $out_vel = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
from_jacobi( $mu, $pos, $vel, $out_pos, $out_vel );
printf "out_pos[%d] = %.6g %.6g %.6g\n", $_, @{ $out_pos->[$_] } for 0 .. $#{$out_pos};
printf "out_vel[%d] = %.6g %.6g %.6g\n", $_, @{ $out_vel->[$_] } for 0 .. $#{$out_vel};
```

```text
out_pos[0] = -0.000999001 -0.000998502 -4.99251e-05
out_pos[1] = 0.999001 -0.000998502 -4.99251e-05
out_pos[2] = 0 1.999 0.0999501
out_vel[0] = 0.000349476 -0.000999001 -4.995e-05
out_vel[1] = 0.000349476 0.999001 0.04995
out_vel[2] = -0.699651 0 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:** `my $result = kepler_drift( $gm, $pos, $vel, $dt );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(kepler_drift);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gm` | `number` | length³ per time² | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `pos` | `array ref of rows of three numbers` | none | the start position of one body relative to the other. | It is finite and not all zero. |
| `vel` | `array ref of rows of three numbers` | none | the start relative velocity. | It is finite. |
| `dt` | `number` | time units | the time to move on. | It is finite. It may be negative. |

- **Result:** a hash reference with `pos` and `vel`, each an array reference of three numbers. Two triples: the new relative position and the new relative velocity.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Correct the input that `field` names.
- **Single precision:** `kepler_drift_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(kepler_drift);

my $gm = 1;
my $pos = [ 1, 0, 0 ];
my $vel = [ 0, 1, 0 ];
my $dt = 0.5;
my $r = kepler_drift( $gm, $pos, $vel, $dt );
printf "%.6g %.6g %.6g\n", @{ $r->{pos} };
printf "%.6g %.6g %.6g\n", @{ $r->{vel} };
```

```text
0.877583 0.479426 0
-0.479426 0.877583 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:** `wisdom_holman( $mu, $pos, $vel, $acc, $jpos, $jvel, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(wisdom_holman);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `jpos` | `array ref of rows of three numbers, changed in place` | none | work lists for Jacobi positions and velocities, one triple for each body. | none |
| `jvel` | `array ref of rows of three numbers, changed in place` | none | work lists for Jacobi positions and velocities, one triple for each body. | none |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `wisdom_holman_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(wisdom_holman);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $jpos = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $jvel = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $dt = 0.01;
my $steps = 10;
wisdom_holman( $mu, $pos, $vel, $acc, $jpos, $jvel, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.98855e-06 7.89185e-07 3.94592e-08
pos[1] = 0.995004 0.0998339 0.00499169
pos[2] = -0.069985 1.99875 0.0999377
vel[0] = 9.96146e-05 1.74466e-05 8.7233e-07
vel[1] = -0.0998373 0.995013 0.0497507
vel[2] = -0.699555 -0.0249198 -0.00124599
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:** `leapfrog_kdk( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(leapfrog_kdk);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `leapfrog_kdk_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(leapfrog_kdk);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
leapfrog_kdk( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.98791e-06 7.87475e-07 3.93737e-08
pos[1] = 0.995005 0.0998356 0.00499178
pos[2] = -0.0699851 1.99875 0.0999377
vel[0] = 9.95987e-05 1.74454e-05 8.72271e-07
vel[1] = -0.0998214 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:** `leapfrog_dkd( $mu, $pos, $vel, $acc, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(leapfrog_dkd);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `field` names.
- **Single precision:** `leapfrog_dkd_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(leapfrog_dkd);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
leapfrog_dkd( $mu, $pos, $vel, $acc, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.98762e-06 7.89961e-07 3.94981e-08
pos[1] = 0.995005 0.0998331 0.00499165
pos[2] = -0.0699849 1.99875 0.0999377
vel[0] = 9.95975e-05 1.74452e-05 8.7226e-07
vel[1] = -0.0998202 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:** `leapfrog_kdk_compensated( $mu, $pos, $vel, $acc, $corr, $softening, $dt, $steps );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(leapfrog_kdk_compensated);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers, changed in place` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `array ref of rows of three numbers, changed in place` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `array ref of rows of three numbers, changed in place` | none | a work list of one `[x, y, z]` triple for each body. | The function writes into it. Its start values do not matter. |
| `corr` | `array ref `[pos_c, vel_c]` of two such arrays, changed in place` | none | two work lists of one `[x, y, z]` triple for each body. | They hold the rounding loss. Start them at 0 and keep them between calls. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step. | It is finite. It may be 0 or negative. |
| `steps` | `integer` | count | how many steps to take, a whole number from 0 up. | none |

- **Result:** no value; the changed arrays hold the result. Nothing is returned. `pos`, `vel` and `corr` hold the new state.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Correct the input that `field` names.
- **Single precision:** `leapfrog_kdk_compensated_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(leapfrog_kdk_compensated);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $acc = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $pos_c = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $vel_c = [ map { [ 0, 0, 0 ] } 1 .. 3 ];
my $softening = 0.01;
my $dt = 0.01;
my $steps = 10;
my $corr = [ $pos_c, $vel_c ];
leapfrog_kdk_compensated( $mu, $pos, $vel, $acc, $corr, $softening, $dt, $steps );
printf "pos[%d] = %.6g %.6g %.6g\n", $_, @{ $pos->[$_] } for 0 .. $#{$pos};
printf "vel[%d] = %.6g %.6g %.6g\n", $_, @{ $vel->[$_] } for 0 .. $#{$vel};
```

```text
pos[0] = 4.98791e-06 7.87475e-07 3.93737e-08
pos[1] = 0.995005 0.0998356 0.00499178
pos[2] = -0.0699851 1.99875 0.0999377
vel[0] = 9.95987e-05 1.74454e-05 8.72271e-07
vel[1] = -0.0998214 0.995014 0.0497507
vel[2] = -0.699555 -0.0249188 -0.00124594
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:** `my $result = min_free_fall_time( $mu, $pos );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(min_free_fall_time);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** a number. One time. It is 0 when two bodies sit at the same place.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Correct the input that `field` names.
  Some of these causes give `Math::RiceMath::Nbody::Error::NoValue` instead. The inputs are valid but no result exists. Change the physical set-up.
- **Single precision:** `min_free_fall_time_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(min_free_fall_time);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
printf "%.6g\n", min_free_fall_time( $mu, $pos );
```

```text
0.9995
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:** `my $result = min_crossing_time( $pos, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(min_crossing_time);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list holds at least one body. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `pos`. |

- **Result:** a number. One time.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Correct the input that `field` names.
  Some of these causes give `Math::RiceMath::Nbody::Error::NoValue` instead. The inputs are valid but no result exists. Change the physical set-up.
- **Single precision:** `min_crossing_time_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(min_crossing_time);

my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
printf "%.6g\n", min_crossing_time( $pos, $vel );
```

```text
0.998752
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:** `my $result = hill_radius( $a, $e, $mu_body, $mu_central );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(hill_radius);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number` | length | the orbit size (semi-major axis). | It is finite and above 0. |
| `e` | `number` | none | the orbit shape (eccentricity). | It is finite, at least 0 and below 1. |
| `mu_body` | `number` | none | the body mass times `G`. | It is finite and at least 0. |
| `mu_central` | `number` | none | the central mass times `G`. | It is finite and above 0. |

- **Result:** a number. One length. It is 0 for a body with no mass.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, or one is outside its range. Correct the input that `field` names.
- **Single precision:** `hill_radius_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(hill_radius);

my $a = 1;
my $e = 0.1;
my $mu_body = 0.001;
my $mu_central = 1;
printf "%.6g\n", hill_radius( $a, $e, $mu_body, $mu_central );
```

```text
0.0624025
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
- **Call:** `my $result = virial_ratio( $mu, $pos, $vel, $softening );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(virial_ratio);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces. | It is finite and at least 0. Use the same value for the whole run. |

- **Result:** a number. One number without unit.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Correct the input that `field` names.
- **Single precision:** `virial_ratio_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(virial_ratio);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
my $softening = 0.01;
printf "%.6g\n", virial_ratio( $mu, $pos, $vel, $softening );
```

```text
0.998113
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:** `my $result = pair_semi_major_axis( $mu_pair, $dr, $dv );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(pair_semi_major_axis);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu_pair` | `number` | none | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | `array ref of three numbers` | none | the relative position of the two bodies. | It is finite and not all zero. |
| `dv` | `array ref of three numbers` | none | the relative velocity. | It is finite. |

- **Result:** a number. One length. It is positive for a bound pair and negative for a free pair.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Correct the input that `field` names.
- **Single precision:** `pair_semi_major_axis_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(pair_semi_major_axis);

my $mu_pair = 1.001;
my $dr = [ 1, 0, 0 ];
my $dv = [ 0, 1.1, 0.05 ];
printf "%.6g\n", pair_semi_major_axis( $mu_pair, $dr, $dv );
```

```text
1.26789
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:** `my $result = pair_eccentricity( $mu_pair, $dr, $dv );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(pair_eccentricity);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu_pair` | `number` | none | the gravity constant times the sum of the two masses. | It is finite and above 0. |
| `dr` | `array ref of three numbers` | none | the relative position of the two bodies. | It is finite and not all zero. |
| `dv` | `array ref of three numbers` | none | the relative velocity. | It is finite. |

- **Result:** a number. One number without unit.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Correct the input that `field` names.
- **Single precision:** `pair_eccentricity_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(pair_eccentricity);

my $mu_pair = 1.001;
my $dr = [ 1, 0, 0 ];
my $dv = [ 0, 1.1, 0.05 ];
printf "%.6g\n", pair_eccentricity( $mu_pair, $dr, $dv );
```

```text
0.211289
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:** `my $result = min_pair_period( $mu, $pos, $vel );` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw(min_pair_period);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `array ref of numbers` | length³ per time² | the mass of each body times the gravity constant `G`. | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `array ref of rows of three numbers` | length units | the position of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |
| `vel` | `array ref of rows of three numbers` | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body. | Each part is finite. The list is as long as `mu`. |

- **Result:** a number. One time.
- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. Cause: Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Correct the input that `field` names.
  Some of these causes give `Math::RiceMath::Nbody::Error::NoValue` instead. The inputs are valid but no result exists. Change the physical set-up.
- **Single precision:** `min_pair_period_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.
- **Example:**

```perl
use Math::RiceMath::Nbody qw(min_pair_period);

my $mu = [ 1, 0.001, 0.0005 ];
my $pos = [ [ 0, 0, 0 ], [ 1, 0, 0 ], [ 0, 2, 0.1 ] ];
my $vel = [ [ 0, 0, 0 ], [ 0, 1, 0.05 ], [ -0.7, 0, 0 ] ];
printf "%.6g\n", min_pair_period( $mu, $pos, $vel );
```

```text
6.29419
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Errors

Catch a call with `eval`, save `$@` immediately, and use `->isa` to check its
class, as in the example below. All binding exception classes inherit from
`Math::RiceMath::Nbody::Error` and stringify to their message:

| Class suffix under `Math::RiceMath::Nbody::Error::` | Meaning |
|---|---|
| `InvalidInput` | C kind 1: invalid input |
| `NoValue` | C kind 2: no finite result for valid inputs |
| `NullPointer` | C kind 3: a required pointer is null |
| `Panic` | C kind 4: caught core panic |
| `UnknownError` | C kind 5 or an unrecognized kind |
| `LibraryNotFound` | shared library path does not exist |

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

- The plain names use `f64` (double precision). The names that end in `_f32` round the inputs to single precision and return the single-precision results as Perl numbers.
- Perl numbers are doubles. The binding packs them into C buffers of the chosen type.
- `steps` is an unsigned 32-bit integer. A vector must have exactly three numbers.
- The binding does not convert units.

## Accuracy

The results of the library were compared with reference values that were worked out with 60 digits in a separate program. The comparison covers 19 functions in both number types and 3276 test rows in all. Each row allows an error of `k * eps * scale`: `eps` is the smallest step of the number type, `scale` is the size of the result, and `k` is a small factor kept with the row. The largest error seen is 4.607e+06 times `eps * scale`, and every row is inside its limit. This check measures agreement with the stated formulas. It does not measure how well a long run keeps its energy, and it does not measure speed.

The Perl module has no formulas of its own. It calls the C library, so its results are the results of the Rust code.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

- **Unreleased**
  - The Perl module is in this repository, with every function of the library.
  - New plain-language pages explain every function.
- **0.1.1** (2026-12-08)
  - The Perl module is at version 0.1.1 in this repository. It is not in CPAN.
  - The Rust crate `ricemath-nbody` is on crates.io. The Python package `pyrmathnbody` and the JavaScript package `@ricemath/nbody` have version 0.1.1 (2026-12-11).
  - Fixes to the package files and the documentation.
- **0.1.0** (2026-12-08)
  - First release of the Rust crate. It holds the functions for accelerations, energy, momentum, centre of mass, leapfrog steps, Yoshida and triple-jump steps, Jacobi coordinates, close encounters and time scales.
  - Every function works with `f32` and `f64` numbers.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

## Technical notes

### How the binding works

FFI::Platypus loads the [C library](c-api.md), which calls the Rust core. The Perl
binding has no numerical formulas: it packs inputs into C buffers, calls the
selected precision and unpacks the results. Its only runtime dependency outside
the Perl standard library is FFI::Platypus 2.00 or later. Perl 5.20 or later is
required. Tests use Test2::V0.

### Build and install details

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

The test `perl/t/20-docs.t` also runs each example block of the function sections and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
