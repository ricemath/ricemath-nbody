# ricemath-nbody, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

This page is for the MATLAB and Octave functions. They are in the package `ricemath.nbody`. They are in this repository only: no File Exchange upload and no package registry holds them. You build them from a checkout.

## Install

You need a checkout of this repository, Rust with `cargo`, and Octave (tested with Octave 11.1) or MATLAB with a C compiler for `mex`. The gate runs on Linux. The functions give the same bits as the Rust core for `double` and for `single`.

With Octave, run these commands in a shell from the root of the checkout:

```sh
cargo build --offline --locked --release -p ricemath-nbody-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_mex.mex
```

With MATLAB, build the MEX file with `mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nbody_capi.a`.

Then, in Octave or MATLAB, add the folders to the path. This is the import line:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make an Octave package, run `addpath('matlab/pkg', 'target/matlab')`, then `build_pkg('out', 'target/matlab/ricemath_nbody_mex.mex')` and `pkg install -local out/ricemath-nbody-0.1.1.tar.gz`, then `pkg load ricemath-nbody`.

## Quick start

One program that gets a result. It gives the length of a vector:

<!-- example: quick_result -->
```matlab
v = [3; 4; 0];
disp(ricemath.nbody.norm(v));
```

```text
5
```

One program that shows an error. The eccentricity `e` must be at least 0 and below 1, so the call fails:

<!-- example: quick_error -->
```matlab
try
    ricemath.nbody.hill_radius(1, 1, 1, 1);
catch err
    disp(err.identifier);
    disp(err.message);
end
```

```text
ricemath:nbody:invalid_input
invalid input e: must be finite, at least 0 and below 1
```

## Functions

Every function is in the package `ricemath.nbody`. Each takes real numeric arrays. A body list has `n` bodies: `mu` has `n` values, and `pos`, `vel` and `acc` have `3n` values (x, y, z for each body). Use one set of units for the whole call: `mu` is the mass times the gravity constant `G`. A call returns a column vector, a number or a character row vector.

| Function | MATLAB call | Result |
| --- | --- | --- |
| [`accelerations`](#accelerations) | `ricemath.nbody.accelerations(mu, pos, softening)` | column vector packed in this order: acc |
| [`add`](#add) | `ricemath.nbody.add(a, b)` | 3 value(s) per call |
| [`angular_momentum`](#angular_momentum) | `ricemath.nbody.angular_momentum(mu, pos, vel)` | column vector packed in this order: out |
| [`center_of_mass`](#center_of_mass) | `ricemath.nbody.center_of_mass(mu, pos, vel)` | column vector packed in this order: out_pos, out_vel |
| [`changeover_weight`](#changeover_weight) | `ricemath.nbody.changeover_weight(r, r_crit)` | 1 value(s) per call |
| [`changeover_weight_derivative`](#changeover_weight_derivative) | `ricemath.nbody.changeover_weight_derivative(r, r_crit)` | 1 value(s) per call |
| [`closest_pair`](#closest_pair) | `ricemath.nbody.closest_pair(pos)` | column vector: zero-based i, zero-based j, distance |
| [`cross`](#cross) | `ricemath.nbody.cross(a, b)` | 3 value(s) per call |
| [`dot`](#dot) | `ricemath.nbody.dot(a, b)` | 1 value(s) per call |
| [`drift`](#drift) | `ricemath.nbody.drift(pos, vel, h)` | column vector packed in this order: pos |
| [`energy`](#energy) | `ricemath.nbody.energy(mu, pos, vel, softening)` | column vector packed in this order: out |
| [`from_jacobi`](#from_jacobi) | `ricemath.nbody.from_jacobi(mu, pos, vel)` | column vector packed in this order: out_pos, out_vel |
| [`hill_radius`](#hill_radius) | `ricemath.nbody.hill_radius(a, e, mu_body, mu_central)` | 1 value(s) per call |
| [`inertia_tensor`](#inertia_tensor) | `ricemath.nbody.inertia_tensor(mu, pos)` | column vector packed in this order: out |
| [`kepler_drift`](#kepler_drift) | `ricemath.nbody.kepler_drift(gm, pos, vel, dt)` | 6 value(s) per call |
| [`kick`](#kick) | `ricemath.nbody.kick(vel, acc, h)` | column vector packed in this order: vel |
| [`leapfrog_dkd`](#leapfrog_dkd) | `ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| [`leapfrog_kdk`](#leapfrog_kdk) | `ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| [`leapfrog_kdk_compensated`](#leapfrog_kdk_compensated) | `ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)` | column vector packed in this order: pos, vel, acc, pos_c, vel_c |
| [`linear_closest_approach`](#linear_closest_approach) | `ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)` | 2 value(s) per call |
| [`linear_collision_time`](#linear_collision_time) | `ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)` | two rows: presence (0 or 1), time (zero when absent) |
| [`merge_pair`](#merge_pair) | `ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)` | 7 value(s) per call |
| [`min_crossing_time`](#min_crossing_time) | `ricemath.nbody.min_crossing_time(pos, vel)` | column vector packed in this order: out |
| [`min_free_fall_time`](#min_free_fall_time) | `ricemath.nbody.min_free_fall_time(mu, pos)` | column vector packed in this order: out |
| [`min_pair_period`](#min_pair_period) | `ricemath.nbody.min_pair_period(mu, pos, vel)` | column vector packed in this order: out |
| [`moment_of_inertia`](#moment_of_inertia) | `ricemath.nbody.moment_of_inertia(mu, pos)` | column vector packed in this order: out |
| [`moment_of_inertia_rate`](#moment_of_inertia_rate) | `ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)` | column vector packed in this order: out |
| [`momentum`](#momentum) | `ricemath.nbody.momentum(mu, vel)` | column vector packed in this order: out |
| [`mutual_hill_radius`](#mutual_hill_radius) | `ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)` | 1 value(s) per call |
| [`norm`](#norm) | `ricemath.nbody.norm(a)` | 1 value(s) per call |
| [`pair_eccentricity`](#pair_eccentricity) | `ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)` | 1 value(s) per call |
| [`pair_semi_major_axis`](#pair_semi_major_axis) | `ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)` | 1 value(s) per call |
| [`scale`](#scale) | `ricemath.nbody.scale(s, a)` | 3 value(s) per call |
| [`sub`](#sub) | `ricemath.nbody.sub(a, b)` | 3 value(s) per call |
| [`suzuki4`](#suzuki4) | `ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| [`suzuki6`](#suzuki6) | `ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| [`to_center_of_mass_frame`](#to_center_of_mass_frame) | `ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)` | column vector packed in this order: pos, vel |
| [`to_jacobi`](#to_jacobi) | `ricemath.nbody.to_jacobi(mu, pos, vel)` | column vector packed in this order: out_pos, out_vel |
| [`triple_jump6`](#triple_jump6) | `ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| [`triple_jump8`](#triple_jump8) | `ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |
| [`version`](#version) | `ricemath.nbody.version()` | character row vector |
| [`virial_ratio`](#virial_ratio) | `ricemath.nbody.virial_ratio(mu, pos, vel, softening)` | column vector packed in this order: out |
| [`wisdom_holman`](#wisdom_holman) | `ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)` | column vector packed in this order: pos, vel, acc, jpos, jvel |
| [`yoshida4`](#yoshida4) | `ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps)` | column vector packed in this order: pos, vel, acc |

The sections below follow the order of this table.

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

- **Call:** `ricemath.nbody.accelerations(mu, pos, softening)`; with two outputs, `[out, err] = ricemath.nbody.accelerations(mu, pos, softening)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: acc. The pull on each body, written into `acc`, in length per time².

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: accelerations -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
softening = 0;
out = ricemath.nbody.accelerations(mu, pos, softening);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.4 0 0 -0.6 0 0
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `add`

- **In plain words:** Adds two 3-part vectors.

- **Call:** `ricemath.nbody.add(a, b)`; with two outputs, `[out, err] = ricemath.nbody.add(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | real vector, 3 values | same as the other inputs | first vector; finite values |
| `b` | real vector, 3 values | same as the other inputs | second vector; finite values |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 3 value(s) per call. The sum `a + b`, 3 values.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: add -->
```matlab
a = [1; 2; 3];
b = [4; 5; 6];
out = ricemath.nbody.add(a, b);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
5 7 9
```

- **Method:** Adds each part.

### `angular_momentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

- **Call:** `ricemath.nbody.angular_momentum(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.angular_momentum(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: angular_momentum -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.angular_momentum(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0.3
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `center_of_mass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

- **Call:** `ricemath.nbody.center_of_mass(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.center_of_mass(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out_pos, out_vel. Two triples: the balance point, then its velocity.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: center_of_mass -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.center_of_mass(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 0 5.55111512313e-17 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeover_weight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

- **Call:** `ricemath.nbody.changeover_weight(r, r_crit)`; with two outputs, `[out, err] = ricemath.nbody.changeover_weight(r, r_crit)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r` | real scalar | same as the other inputs | the distance between the bodies. It is finite and at least 0. |
| `r_crit` | real scalar | same as the other inputs | the distance where the weight reaches 1. It is finite and above 0. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

- **Errors:** A value is not finite, `r` is below 0, or `r_crit` is not above 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: changeover_weight -->
```matlab
r = 0.5;
r_crit = 1;
out = ricemath.nbody.changeover_weight(r, r_crit);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.396687496825
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeover_weight_derivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

- **Call:** `ricemath.nbody.changeover_weight_derivative(r, r_crit)`; with two outputs, `[out, err] = ricemath.nbody.changeover_weight_derivative(r, r_crit)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r` | real scalar | same as the other inputs | the distance between the bodies. It is finite and at least 0. |
| `r_crit` | real scalar | same as the other inputs | the distance where the weight reaches 1. It is finite and above 0. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One number: the slope, per length unit.

- **Errors:** A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: changeover_weight_derivative -->
```matlab
r = 0.5;
r_crit = 1;
out = ricemath.nbody.changeover_weight_derivative(r, r_crit);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
2.03221053701
```

- **Method:** Takes the exact slope of the same polynomial.

### `closest_pair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

- **Call:** `ricemath.nbody.closest_pair(pos)`; with two outputs, `[out, err] = ricemath.nbody.closest_pair(pos)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least two bodies. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector: zero-based i, zero-based j, distance. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

- **Errors:** A value is not finite, or there are fewer than two bodies, or the distance is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: closest_pair -->
```matlab
pos = [-0.4; 0; 0; 0.6; 0; 0];
out = ricemath.nbody.closest_pair(pos);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 1 1
```

- **Method:** Compares the squared distance of every pair.

### `cross`

- **In plain words:** Gives the cross product of two 3-part vectors.

- **Call:** `ricemath.nbody.cross(a, b)`; with two outputs, `[out, err] = ricemath.nbody.cross(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | real vector, 3 values | same as the other inputs | first vector; finite values |
| `b` | real vector, 3 values | same as the other inputs | second vector; finite values |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 3 value(s) per call. The vector `a x b`, 3 values.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: cross -->
```matlab
a = [1; 2; 3];
b = [4; 5; 6];
out = ricemath.nbody.cross(a, b);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-3 6 -3
```

- **Method:** Uses the cross product formula.

### `dot`

- **In plain words:** Gives the dot product of two 3-part vectors.

- **Call:** `ricemath.nbody.dot(a, b)`; with two outputs, `[out, err] = ricemath.nbody.dot(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | real vector, 3 values | same as the other inputs | first vector; finite values |
| `b` | real vector, 3 values | same as the other inputs | second vector; finite values |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One number.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: dot -->
```matlab
a = [1; 2; 3];
b = [4; 5; 6];
out = ricemath.nbody.dot(a, b);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
32
```

- **Method:** Adds the products of the matching parts.

### `drift`

- **In plain words:** Moves each body along its velocity for a time step `h`.

- **Call:** `ricemath.nbody.drift(pos, vel, h)`; with two outputs, `[out, err] = ricemath.nbody.drift(pos, vel, h)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `pos` | real vector, 3n values (x, y, z for each body) | same as the other inputs | position of each body |
| `vel` | real vector, 3n values (x, y, z for each body) | same as the other inputs | velocity of each body |
| `h` | real scalar | time | time step; signed and finite |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos. The new position, 3n values, in length units.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: drift -->
```matlab
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
h = 0.01;
out = ricemath.nbody.drift(pos, vel, h);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.4 -0.005 0 0.6 0.0075 0
```

- **Method:** Adds `vel * h` to each position part.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

- **Call:** `ricemath.nbody.energy(mu, pos, vel, softening)`; with two outputs, `[out, err] = ricemath.nbody.energy(mu, pos, vel, softening)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: energy -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
softening = 0;
out = ricemath.nbody.energy(mu, pos, vel, softening);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.0525
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `from_jacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

- **Call:** `ricemath.nbody.from_jacobi(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.from_jacobi(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | real vector, 3n values (x, y, z for each body) | same as the other inputs | the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities. |
| `vel` | real vector, 3n values (x, y, z for each body) | same as the other inputs | velocity of each body |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out_pos, out_vel. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: from_jacobi -->
```matlab
mu = [1; 0.001];
pos = [0; 0; 0; 1; 0; 0];
vel = [0; 0; 0; 0; 1; 0];
out = ricemath.nbody.from_jacobi(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.000999000999001 0 0 0.999000999001 0 0 0 -0.000999000999001 0 0 0.999000999001 0
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `hill_radius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

- **Call:** `ricemath.nbody.hill_radius(a, e, mu_body, mu_central)`; with two outputs, `[out, err] = ricemath.nbody.hill_radius(a, e, mu_body, mu_central)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | real scalar | same as the other inputs | the orbit size (semi-major axis). It is finite and above 0. |
| `e` | real scalar | same as the other inputs | the orbit shape (eccentricity). It is finite, at least 0 and below 1. |
| `mu_body` | real scalar | same as the other inputs | the body mass times `G`. It is finite and at least 0. |
| `mu_central` | real scalar | same as the other inputs | the central mass times `G`. It is finite and above 0. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One length. It is 0 for a body with no mass.

- **Errors:** A value is not finite, or one is outside its range. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: hill_radius -->
```matlab
a = 1;
e = 0.1;
mu_body = 0.001;
mu_central = 1;
out = ricemath.nbody.hill_radius(a, e, mu_body, mu_central);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.0624025146916
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `inertia_tensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

- **Call:** `ricemath.nbody.inertia_tensor(mu, pos)`; with two outputs, `[out, err] = ricemath.nbody.inertia_tensor(mu, pos)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. A 3 by 3 table, in length⁵ per time².

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: inertia_tensor -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
out = ricemath.nbody.inertia_tensor(mu, pos);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 0 0 0 0.24 0 0 0 0.24
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `kepler_drift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

- **Call:** `ricemath.nbody.kepler_drift(gm, pos, vel, dt)`; with two outputs, `[out, err] = ricemath.nbody.kepler_drift(gm, pos, vel, dt)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `gm` | real scalar | same as the other inputs | the gravity constant times the sum of the two masses. It is finite and above 0. |
| `pos` | real vector, 3 values | same as the other inputs | the start position of one body relative to the other. It is finite and not all zero. |
| `vel` | real vector, 3 values | same as the other inputs | the start relative velocity. It is finite. |
| `dt` | real scalar | time | the time to move on, in time units. It is finite. It may be negative. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 6 value(s) per call. Two triples: the new relative position and the new relative velocity.

- **Errors:** `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: kepler_drift -->
```matlab
gm = 1;
pos = [1; 0; 0];
vel = [0; 1; 0];
dt = 0.5;
out = ricemath.nbody.kepler_drift(gm, pos, vel, dt);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.87758256189 0.479425538604 0 -0.479425538604 0.87758256189 0
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `kick`

- **In plain words:** Changes the velocity of each body from its acceleration over a time step `h`.

- **Call:** `ricemath.nbody.kick(vel, acc, h)`; with two outputs, `[out, err] = ricemath.nbody.kick(vel, acc, h)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `vel` | real vector, 3n values (x, y, z for each body) | same as the other inputs | velocity of each body |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | acceleration of each body |
| `h` | real scalar | time | time step; signed and finite |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: vel. The new velocity, 3n values, in length per time.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: kick -->
```matlab
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
h = 0.01;
out = ricemath.nbody.kick(vel, acc, h);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 -0.5 0 0 0.75 0
```

- **Method:** Adds `acc * h` to each velocity part.

### `leapfrog_dkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

- **Call:** `ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: leapfrog_dkd -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.398004535276 -0.0499165064438 0 0.597006802915 0.0748747596657 0 0.039821233446 -0.497512579867 0 -0.059731850169 0.7462688698 0 0.39517799806 0.0470685674597 0 -0.59276699709 -0.0706028511896 0
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

- **Call:** `ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: leapfrog_kdk -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.398004419054 -0.0499177460751 0 0.597006628581 0.0748766191126 0 0.0398208983234 -0.49751264315 0 -0.0597313474851 0.746268964725 0 0.394672294241 0.0494998307144 0 -0.592008441361 -0.0742497460717 0
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrog_kdk_compensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

- **Call:** `ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `pos_c` | real vector, 3n values (x, y, z for each body) | same as the other inputs | see the call |
| `vel_c` | real vector, 3n values (x, y, z for each body) | same as the other inputs | see the call |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc, pos_c, vel_c. Nothing is returned. `pos`, `vel` and `corr` hold the new state.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: leapfrog_kdk_compensated -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
pos_c = [0; 0; 0; 0; 0; 0];
vel_c = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.398004419054 -0.0499177460751 0 0.597006628581 0.0748766191126 0 0.0398208983234 -0.49751264315 0 -0.0597313474851 0.746268964725 0 0.394672294241 0.0494998307144 0 -0.592008441361 -0.0742497460717 0 1.42030484596e-17 -1.73472347598e-18 0 -2.16840434497e-17 -2.60208521397e-18 0 3.03576608296e-18 1.31188462871e-17 0 3.46944695195e-18 7.8062556419e-18 0
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `linear_closest_approach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

- **Call:** `ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)`; with two outputs, `[out, err] = ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r1` | real vector, 3 values | same as the other inputs | see the call |
| `v1` | real vector, 3 values | same as the other inputs | see the call |
| `r2` | real vector, 3 values | same as the other inputs | see the call |
| `v2` | real vector, 3 values | same as the other inputs | see the call |
| `dt` | real scalar | time | the length of time to look at. It is finite and at least 0. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 2 value(s) per call. Two numbers: the time of the closest pass, and the distance then.

- **Errors:** A value is not finite, `dt` is below 0, or the result is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: linear_closest_approach -->
```matlab
r1 = [0; 0; 0];
v1 = [1; 0; 0];
r2 = [5; 0; 0];
v2 = [-1; 0; 0];
dt = 10;
out = ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
2.5 0
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linear_collision_time`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

- **Call:** `ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)`; with two outputs, `[out, err] = ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r1` | real vector, 3 values | same as the other inputs | see the call |
| `v1` | real vector, 3 values | same as the other inputs | see the call |
| `r2` | real vector, 3 values | same as the other inputs | see the call |
| `v2` | real vector, 3 values | same as the other inputs | see the call |
| `radius_sum` | real scalar | same as the other inputs | the sum of the two radii. It is finite and at least 0. |
| `dt` | real scalar | time | the length of time to look at. It is finite and at least 0. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: two rows: presence (0 or 1), time (zero when absent). The time of the first touch, or no value (`None`) when they do not touch within `dt`.

- **Errors:** A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: linear_collision_time -->
```matlab
r1 = [0; 0; 0];
v1 = [1; 0; 0];
r2 = [5; 0; 0];
v2 = [-1; 0; 0];
radius_sum = 1;
dt = 10;
out = ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1 2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `merge_pair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

- **Call:** `ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)`; with two outputs, `[out, err] = ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu1` | real scalar | same as the other inputs | see the call |
| `r1` | real vector, 3 values | same as the other inputs | see the call |
| `v1` | real vector, 3 values | same as the other inputs | see the call |
| `mu2` | real scalar | same as the other inputs | see the call |
| `r2` | real vector, 3 values | same as the other inputs | see the call |
| `v2` | real vector, 3 values | same as the other inputs | see the call |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 7 value(s) per call. Three values: the joined mass times `G`, the new position and the new velocity.

- **Errors:** A value is not finite, a mass is below 0, or both masses are 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: merge_pair -->
```matlab
mu1 = 0.6;
r1 = [-0.4; 0; 0];
v1 = [0; -0.5; 0];
mu2 = 0.4;
r2 = [0.6; 0; 0];
v2 = [0; 0.75; 0];
out = ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1 0 0 0 0 0 0
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `min_crossing_time`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

- **Call:** `ricemath.nbody.min_crossing_time(pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.min_crossing_time(pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least one body. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `pos`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One time.

- **Errors:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: min_crossing_time -->
```matlab
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.min_crossing_time(pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.8
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `min_free_fall_time`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

- **Call:** `ricemath.nbody.min_free_fall_time(mu, pos)`; with two outputs, `[out, err] = ricemath.nbody.min_free_fall_time(mu, pos)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One time. It is 0 when two bodies sit at the same place.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: min_free_fall_time -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
out = ricemath.nbody.min_free_fall_time(mu, pos);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `min_pair_period`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

- **Call:** `ricemath.nbody.min_pair_period(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.min_pair_period(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One time.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: min_pair_period -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.min_pair_period(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
21.7126475287
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

### `moment_of_inertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

- **Call:** `ricemath.nbody.moment_of_inertia(mu, pos)`; with two outputs, `[out, err] = ricemath.nbody.moment_of_inertia(mu, pos)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One number, in length⁵ per time².

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: moment_of_inertia -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
out = ricemath.nbody.moment_of_inertia(mu, pos);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.24
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `moment_of_inertia_rate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

- **Call:** `ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One number, in length⁵ per time³.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: moment_of_inertia_rate -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.moment_of_inertia_rate(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

- **Call:** `ricemath.nbody.momentum(mu, vel)`; with two outputs, `[out, err] = ricemath.nbody.momentum(mu, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: momentum -->
```matlab
mu = [0.6; 0.4];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.momentum(mu, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0 5.55111512313e-17 0
```

- **Method:** Adds the mass times the velocity of every body.

### `mutual_hill_radius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

- **Call:** `ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)`; with two outputs, `[out, err] = ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a1` | real scalar | same as the other inputs | see the call |
| `a2` | real scalar | same as the other inputs | see the call |
| `mu1` | real scalar | same as the other inputs | see the call |
| `mu2` | real scalar | same as the other inputs | see the call |
| `mu_central` | real scalar | same as the other inputs | the mass of the central body times `G`. It is finite and above 0. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One length.

- **Errors:** A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: mutual_hill_radius -->
```matlab
a1 = 1;
a2 = 2;
mu1 = 0.001;
mu2 = 0.001;
mu_central = 1;
out = ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.13103706971
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `norm`

- **In plain words:** Gives the length of a 3-part vector.

- **Call:** `ricemath.nbody.norm(a)`; with two outputs, `[out, err] = ricemath.nbody.norm(a)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | real vector, 3 values | same as the other inputs | first vector; finite values |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One number: the length.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: norm -->
```matlab
a = [3; 4; 12];
out = ricemath.nbody.norm(a);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
13
```

- **Method:** Takes the square root of the dot product of the vector with itself.

### `pair_eccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

- **Call:** `ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)`; with two outputs, `[out, err] = ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu_pair` | real scalar | same as the other inputs | the gravity constant times the sum of the two masses. It is finite and above 0. |
| `dr` | real vector, 3 values | same as the other inputs | the relative position of the two bodies. It is finite and not all zero. |
| `dv` | real vector, 3 values | same as the other inputs | the relative velocity. It is finite. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One number without unit.

- **Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: pair_eccentricity -->
```matlab
mu_pair = 1;
dr = [1; 0; 0];
dv = [0; 1; 0];
out = ricemath.nbody.pair_eccentricity(mu_pair, dr, dv);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `pair_semi_major_axis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

- **Call:** `ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)`; with two outputs, `[out, err] = ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu_pair` | real scalar | same as the other inputs | the gravity constant times the sum of the two masses. It is finite and above 0. |
| `dr` | real vector, 3 values | same as the other inputs | the relative position of the two bodies. It is finite and not all zero. |
| `dv` | real vector, 3 values | same as the other inputs | the relative velocity. It is finite. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 1 value(s) per call. One length. It is positive for a bound pair and negative for a free pair.

- **Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: pair_semi_major_axis -->
```matlab
mu_pair = 1;
dr = [1; 0; 0];
dv = [0; 1; 0];
out = ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `scale`

- **In plain words:** Multiplies a 3-part vector by a number.

- **Call:** `ricemath.nbody.scale(s, a)`; with two outputs, `[out, err] = ricemath.nbody.scale(s, a)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `s` | real scalar | same as the other inputs | the number; finite values |
| `a` | real vector, 3 values | same as the other inputs | first vector; finite values |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 3 value(s) per call. The vector `s * a`, 3 values.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: scale -->
```matlab
s = 2;
a = [1; 2; 3];
out = ricemath.nbody.scale(s, a);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
2 4 6
```

- **Method:** Multiplies each part by `s`.

### `sub`

- **In plain words:** Subtracts one 3-part vector from another.

- **Call:** `ricemath.nbody.sub(a, b)`; with two outputs, `[out, err] = ricemath.nbody.sub(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | real vector, 3 values | same as the other inputs | first vector; finite values |
| `b` | real vector, 3 values | same as the other inputs | second vector; finite values |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: 3 value(s) per call. The difference `a - b`, 3 values.

- **Errors:** A value is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: sub -->
```matlab
a = [1; 2; 3];
b = [4; 5; 6];
out = ricemath.nbody.sub(a, b);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-3 -3 -3
```

- **Method:** Subtracts each part.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

- **Call:** `ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: suzuki4 -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.39800446327 -0.0499169182592 0 0.597006694904 0.0748753773888 0 0.0398217857729 -0.497512559402 0 -0.0597326786593 0.746268839103 0 0.394887506937 0.0484929435208 0 -0.592331260406 -0.0727394152812 0
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

- **Call:** `ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: suzuki6 -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.39800446327 -0.049916918258 0 0.597006694905 0.074875377387 0 0.0398217857743 -0.497512559402 0 -0.0597326786614 0.746268839102 0 0.394753625473 0.0491238887807 0 -0.592130438209 -0.0736858331711 0
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `to_center_of_mass_frame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

- **Call:** `ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel. Nothing is returned. `pos` and `vel` hold the shifted values.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: to_center_of_mass_frame -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
out = ricemath.nbody.to_center_of_mass_frame(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.4 0 0 0.6 0 0 0 -0.5 0 0 0.75 0
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `to_jacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

- **Call:** `ricemath.nbody.to_jacobi(mu, pos, vel)`; with two outputs, `[out, err] = ricemath.nbody.to_jacobi(mu, pos, vel)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out_pos, out_vel. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: to_jacobi -->
```matlab
mu = [1; 0.001];
pos = [0; 0; 0; 1; 0; 0];
vel = [0; 0; 0; 0; 1; 0];
out = ricemath.nbody.to_jacobi(mu, pos, vel);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
0.000999000999001 0 0 1 0 0 0 0.000999000999001 0 0 1 0
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `triple_jump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

- **Call:** `ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: triple_jump6 -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.39800446327 -0.049916918258 0 0.597006694905 0.074875377387 0 0.0398217857742 -0.497512559402 0 -0.0597326786613 0.746268839102 0 0.395453729893 0.0456377546516 0 -0.59318059484 -0.0684566319774 0
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `triple_jump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

- **Call:** `ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: triple_jump8 -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.39800446327 -0.049916918258 0 0.597006694905 0.074875377387 0 0.0398217857743 -0.497512559402 0 -0.0597326786614 0.746268839102 0 0.395537092983 0.0451876877327 0 -0.593305639475 -0.0677815315991 0
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `version`

- **In plain words:** Tells you the version of the library.

- **Call:** `ricemath.nbody.version()`

- **Inputs:** none.

- **Result:** a character row vector with the version, for example `0.1.1`.

- **Errors:** none.

- **Example:**

<!-- example: version -->
```matlab
disp(ricemath.nbody.version());
```

```text
?
```

- **Method:** Returns the version text of the C library.

### `virial_ratio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

- **Call:** `ricemath.nbody.virial_ratio(mu, pos, vel, softening)`; with two outputs, `[out, err] = ricemath.nbody.virial_ratio(mu, pos, vel, softening)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: out. One number without unit.

- **Errors:** Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: virial_ratio -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
softening = 0;
out = ricemath.nbody.virial_ratio(mu, pos, vel, softening);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
1.5625
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `wisdom_holman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

- **Call:** `ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `jpos` | real vector, 3n values (x, y, z for each body) | same as the other inputs | see the call |
| `jvel` | real vector, 3n values (x, y, z for each body) | same as the other inputs | see the call |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc, jpos, jvel. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: wisdom_holman -->
```matlab
mu = [1; 0.001];
pos = [0; 0; 0; 1; 0; 0];
vel = [0; 0; 0; 0; 1; 0];
acc = [0; 0; 0; 0; 0; 0];
jpos = [0; 0; 0; 0; 0; 0];
jvel = [0; 0; 0; 0; 0; 0];
dt = 0.01;
steps = 10;
out = ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
4.99584302481e-06 1.66584018811e-07 0 0.995004156975 0.0998334159812 0 9.98337481509e-05 4.99586798338e-06 0 -0.0998337481509 0.995004132017 0 0.00099501407386 9.98347456658e-05 0 -0.99501407386 -0.0998347456658 0 0.000999000999001 9.99000999001e-05 0 0.994999161132 0.0998332493972 0 0 0.000999000999001 0 -0.0999335818991 0.994999136149 0
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

- **Call:** `ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps)`; with two outputs, `[out, err] = ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps)`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mu` | real vector, n values (one per body) | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. |
| `pos` | real vector, 3n values (x, y, z for each body) | length units | the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | real vector, 3n values (x, y, z for each body) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | real vector, 3n values (x, y, z for each body) | same as the other inputs | a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter. |
| `softening` | real scalar | same as the other inputs | a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run. |
| `dt` | real scalar | time | the length of one time step, in time units. It is finite. It may be 0 or negative. |
| `steps` | integer scalar, 0 to 4294967295 | count | how many steps to take, a whole number from 0 up. |

  A `single` input makes the call use single precision, and `out` is `single`.

- **Result:** `out`: column vector packed in this order: pos, vel, acc. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. With one output, the call throws `ricemath:nbody:invalid_input` (or `ricemath:nbody:no_value` when the inputs are valid but have no result). Catch it with `try ... catch err`, and read `err.identifier`. Correct the input named in the message. With two outputs, `err.field` names the input and `err.reason` gives the cause.

- **Example:**

<!-- example: yoshida4 -->
```matlab
mu = [0.6; 0.4];
pos = [-0.4; 0; 0; 0.6; 0; 0];
vel = [0; -0.5; 0; 0; 0.75; 0];
acc = [0; 0; 0; 0; 0; 0];
softening = 0;
dt = 0.01;
steps = 10;
out = ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps);
disp(strtrim(sprintf('%.12g ', out)));
```

```text
-0.398004463278 -0.0499169182202 0 0.597006694916 0.0748753773302 0 0.0398217856531 -0.497512559411 0 -0.0597326784796 0.746268839116 0 0.395344783493 0.046213356577 0 -0.59301717524 -0.0693200348654 0
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

## Errors

Each function can fail with one of these error kinds:

- `invalid_input`: an input has a wrong size, is not finite, or is outside its limit. The identifier is `ricemath:nbody:invalid_input`.
- `no_value`: the inputs are valid, but the result does not exist (for example two bodies at the same place with no softening). The identifier is `ricemath:nbody:no_value`.

With one output, the call throws the identifier and the message. Catch it:

```matlab
try
    out = ricemath.nbody.hill_radius(1, 1, 1, 1);
catch err
    disp(err.identifier);
end
```

With two outputs, the call never throws on a library error. `out` is `[]` and `err` holds `status`, `kind_name`, `message`, and the detail fields `field` and `reason`. On success, `err` is `[]`. A non-numeric or complex input always throws `ricemath:nbody:invalid_input`.

MATLAB and Octave differ in these points: Octave loads the MEX file from `target/matlab`, and MATLAB loads the file that `mex` makes; the `checkcode` tool is for MATLAB only; the `pkg` commands are for Octave only. The package folder `+ricemath/+nbody` works in both.

## Number types

A `double` input calls the 64-bit (`f64`) function. A `single` input calls the 32-bit (`f32`) function, and the result is `single`. If the inputs mix the two, all inputs become `single`. A scalar input broadcasts to the size that the function needs. Step counts are integers from 0 to 4294967295. Complex numbers are not allowed.

## Accuracy

The validation report checks each function at `f64` and at `f32`. It compares the results with mpmath at 60 digits, and with numpy or SciPy for trajectories. The report gives the error in units of `eps * scale`, not the relative error. The largest error at `f64` is 4.607e6 (`triple_jump8`). The largest error at `f32` is 4.707e5 (`triple_jump8`). These checks measure agreement with the specified operations, not long-run energy conservation or speed. Read the [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) for all numbers.

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see:

- Unreleased: the MATLAB and Octave functions are in this repository. A new plain-language page explains every function.
- 0.1.1 (2026-12-08): fixes to the package files and the documentation. The Rust crate is on crates.io.
- 0.1.0 (2026-12-08): first release of the Rust core.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).


## Technical notes

These notes are for maintainers.

The functions call the C library of `capi/` through one MEX gateway (`matlab/src/mex_core.c`) and return the bits of the Rust core. The gate builds the C library and the MEX file, then runs the Octave tests. Use the functions from the tree with `addpath('matlab/src', 'matlab/generated', 'target/matlab')`. `build_pkg` writes only under its first argument, never into the tree.

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric`) runs on `matlab/`. An exception is
  `% mh:ignore_style -- <reason>` and needs a reason.
- The gateway C file has its own strict C lint step.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` (`%!test` blocks), among them the replay of the
  fixture rows and the checks of this document.

The MATLAB build step does not run in the gate: it needs a MATLAB licence. Running `checkcode` is an owner step (D54). The tests extract each example block of this page, run it and compare its output with the block after it.

## Example

```matlab
% EXAMPLE  Typical calls of the ricemath.nbody functions and one error in the two-output form.
%
% Copyright (c) 2026 Kevin J. Rice
d = ricemath.nbody.dot([1; 2; 3], [4; 5; 6]);
fprintf('dot = %.12g\n', d);
c = ricemath.nbody.cross([1; 0; 0], [0; 1; 0]);
fprintf('cross = %.12g %.12g %.12g\n', c);
n = ricemath.nbody.norm([3; 4; 0]);
fprintf('norm = %.12g\n', n);
e = ricemath.nbody.pair_eccentricity(1, [1; 0; 0], [0; 1; 0]);
fprintf('eccentricity = %.12g\n', e);
[~, err] = ricemath.nbody.hill_radius(1, 1, 1, 1);
fprintf('status = %d, kind = %s\n', err.status, err.kind_name);
fprintf('message = %s\n', err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
dot = 32
cross = 0 0 1
norm = 5
eccentricity = 0
status = 513, kind = invalid_input
message = invalid input e: must be finite, at least 0 and below 1
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
