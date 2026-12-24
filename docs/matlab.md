# ricemath.nbody, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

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

## Install

Build from a checkout of this repository. Run the commands from its root folder. Octave packages require Octave 8.0 or later. The commands below use a Unix-like system, Cargo and a C compiler. Build a separate MEX file for each host and platform. MATLAB needs its own MEX compiler and licence; no minimum MATLAB release is established here.

Build the C library and the MEX file:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-nbody-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_nbody_mex.mex
```

Use the functions from the tree with `addpath('matlab/src', 'matlab/generated', 'target/matlab')`.

To make an Octave package, run `addpath('matlab/pkg', 'target/matlab')`, then
`build_pkg('out', 'target/matlab/ricemath_nbody_mex.mex')` and `pkg install -local out/ricemath-nbody-0.1.2.tar.gz`,
then `pkg load ricemath-nbody`. `build_pkg` writes only under its first argument, never into the tree.

Build with MATLAB:

Build the MEX file with `mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -output ricemath_nbody_mex -outdir target/matlab`.
Add the output folder to the path with `addpath`. MATLAB and Octave use the same function calls and error identifiers. Octave also supports `pkg install` and `pkg load`; MATLAB uses `addpath`.

## Quick start

Run this program after `addpath`. It shows a result and a failed call.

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

Catch a one-output error with `try` and `catch`:

```matlab
try
    out = ricemath.nbody.hill_radius(1, 1, 1, 1);
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:nbody:invalid_input
```

## Functions

Choose a length unit L and a time unit t. Use the same units throughout a call. `n` is the number of bodies. A MEX file is a compiled function that MATLAB or Octave can load.

Use real `double` arrays, or `single` arrays for single precision. A single input selects single precision for all inputs and outputs. Use column vectors: each body occupies three consecutive x, y, z entries. Use n mass values and 3n position or velocity values. System calls do not broadcast body lists. Fixed-size vector and scalar calls support scalar expansion. Inputs remain unchanged; assign the returned vector to keep the result.

| C export                                | MATLAB call                                                                                                                   | Result                                                          |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| `rm_nbody_accelerations`                | [`ricemath.nbody.accelerations(mu, pos, softening)`](#accelerations)                                                          | column vector packed in this order: acc                         |
| `rm_nbody_add`                          | [`ricemath.nbody.add(a, b)`](#add)                                                                                            | 3 value(s) per call                                             |
| `rm_nbody_angular_momentum`             | [`ricemath.nbody.angular_momentum(mu, pos, vel)`](#angular_momentum)                                                          | column vector packed in this order: out                         |
| `rm_nbody_center_of_mass`               | [`ricemath.nbody.center_of_mass(mu, pos, vel)`](#center_of_mass)                                                              | column vector packed in this order: out_pos, out_vel            |
| `rm_nbody_changeover_weight`            | [`ricemath.nbody.changeover_weight(r, r_crit)`](#changeover_weight)                                                           | 1 value(s) per call                                             |
| `rm_nbody_changeover_weight_derivative` | [`ricemath.nbody.changeover_weight_derivative(r, r_crit)`](#changeover_weight_derivative)                                     | 1 value(s) per call                                             |
| `rm_nbody_closest_pair`                 | [`ricemath.nbody.closest_pair(pos)`](#closest_pair)                                                                           | column vector: zero-based i, zero-based j, distance             |
| `rm_nbody_cross`                        | [`ricemath.nbody.cross(a, b)`](#cross)                                                                                        | 3 value(s) per call                                             |
| `rm_nbody_dot`                          | [`ricemath.nbody.dot(a, b)`](#dot)                                                                                            | 1 value(s) per call                                             |
| `rm_nbody_drift`                        | [`ricemath.nbody.drift(pos, vel, h)`](#drift)                                                                                 | column vector packed in this order: pos                         |
| `rm_nbody_energy`                       | [`ricemath.nbody.energy(mu, pos, vel, softening)`](#energy)                                                                   | column vector packed in this order: out                         |
| `rm_nbody_from_jacobi`                  | [`ricemath.nbody.from_jacobi(mu, pos, vel)`](#from_jacobi)                                                                    | column vector packed in this order: out_pos, out_vel            |
| `rm_nbody_hill_radius`                  | [`ricemath.nbody.hill_radius(a, e, mu_body, mu_central)`](#hill_radius)                                                       | 1 value(s) per call                                             |
| `rm_nbody_inertia_tensor`               | [`ricemath.nbody.inertia_tensor(mu, pos)`](#inertia_tensor)                                                                   | column vector packed in this order: out                         |
| `rm_nbody_kepler_drift`                 | [`ricemath.nbody.kepler_drift(gm, pos, vel, dt)`](#kepler_drift)                                                              | 6 value(s) per call                                             |
| `rm_nbody_kick`                         | [`ricemath.nbody.kick(vel, acc, h)`](#kick)                                                                                   | column vector packed in this order: vel                         |
| `rm_nbody_leapfrog_dkd`                 | [`ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)`](#leapfrog_dkd)                                       | column vector packed in this order: pos, vel, acc               |
| `rm_nbody_leapfrog_kdk`                 | [`ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps)`](#leapfrog_kdk)                                       | column vector packed in this order: pos, vel, acc               |
| `rm_nbody_leapfrog_kdk_compensated`     | [`ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)`](#leapfrog_kdk_compensated) | column vector packed in this order: pos, vel, acc, pos_c, vel_c |
| `rm_nbody_linear_closest_approach`      | [`ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)`](#linear_closest_approach)                                      | 2 value(s) per call                                             |
| `rm_nbody_linear_collision_time`        | [`ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)`](#linear_collision_time)                              | two rows: presence (0 or 1), time (zero when absent)            |
| `rm_nbody_merge_pair`                   | [`ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)`](#merge_pair)                                                          | 7 value(s) per call                                             |
| `rm_nbody_min_crossing_time`            | [`ricemath.nbody.min_crossing_time(pos, vel)`](#min_crossing_time)                                                            | column vector packed in this order: out                         |
| `rm_nbody_min_free_fall_time`           | [`ricemath.nbody.min_free_fall_time(mu, pos)`](#min_free_fall_time)                                                           | column vector packed in this order: out                         |
| `rm_nbody_min_pair_period`              | [`ricemath.nbody.min_pair_period(mu, pos, vel)`](#min_pair_period)                                                            | column vector packed in this order: out                         |
| `rm_nbody_moment_of_inertia`            | [`ricemath.nbody.moment_of_inertia(mu, pos)`](#moment_of_inertia)                                                             | column vector packed in this order: out                         |
| `rm_nbody_moment_of_inertia_rate`       | [`ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)`](#moment_of_inertia_rate)                                              | column vector packed in this order: out                         |
| `rm_nbody_momentum`                     | [`ricemath.nbody.momentum(mu, vel)`](#momentum)                                                                               | column vector packed in this order: out                         |
| `rm_nbody_mutual_hill_radius`           | [`ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)`](#mutual_hill_radius)                                      | 1 value(s) per call                                             |
| `rm_nbody_norm`                         | [`ricemath.nbody.norm(a)`](#norm)                                                                                             | 1 value(s) per call                                             |
| `rm_nbody_pair_eccentricity`            | [`ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)`](#pair_eccentricity)                                                     | 1 value(s) per call                                             |
| `rm_nbody_pair_semi_major_axis`         | [`ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)`](#pair_semi_major_axis)                                               | 1 value(s) per call                                             |
| `rm_nbody_scale`                        | [`ricemath.nbody.scale(s, a)`](#scale)                                                                                        | 3 value(s) per call                                             |
| `rm_nbody_sub`                          | [`ricemath.nbody.sub(a, b)`](#sub)                                                                                            | 3 value(s) per call                                             |
| `rm_nbody_suzuki4`                      | [`ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps)`](#suzuki4)                                                 | column vector packed in this order: pos, vel, acc               |
| `rm_nbody_suzuki6`                      | [`ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps)`](#suzuki6)                                                 | column vector packed in this order: pos, vel, acc               |
| `rm_nbody_to_center_of_mass_frame`      | [`ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)`](#to_center_of_mass_frame)                                            | column vector packed in this order: pos, vel                    |
| `rm_nbody_to_jacobi`                    | [`ricemath.nbody.to_jacobi(mu, pos, vel)`](#to_jacobi)                                                                        | column vector packed in this order: out_pos, out_vel            |
| `rm_nbody_triple_jump6`                 | [`ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps)`](#triple_jump6)                                       | column vector packed in this order: pos, vel, acc               |
| `rm_nbody_triple_jump8`                 | [`ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps)`](#triple_jump8)                                       | column vector packed in this order: pos, vel, acc               |
| `rm_nbody_version`                      | [`ricemath.nbody.version()`](#version)                                                                                        | character row vector                                            |
| `rm_nbody_virial_ratio`                 | [`ricemath.nbody.virial_ratio(mu, pos, vel, softening)`](#virial_ratio)                                                       | column vector packed in this order: out                         |
| `rm_nbody_wisdom_holman`                | [`ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)`](#wisdom_holman)                                    | column vector packed in this order: pos, vel, acc, jpos, jvel   |
| `rm_nbody_yoshida4`                     | [`ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps)`](#yoshida4)                                               | column vector packed in this order: pos, vel, acc               |

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Call:** `out = ricemath.nbody.accelerations(mu, pos, softening)`

**Inputs:**

| Name        | Type and size                    | Unit  | Meaning                       | Limits                                                         |
| ----------- | -------------------------------- | ----- | ----------------------------- | -------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t² | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.         |
| `pos`       | real double or single; 3n values | L     | Positions, in body order      | Finite positions in L; three components per body, matching mu. |
| `softening` | real double or single scalar     | L     | Length to soften close forces | Finite Plummer length in L, at least zero.                     |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: acc. Result unit: L/t².

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.accelerations([1; 0.001], [0; 0; 0; 1; 0; 0], 0);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.001 0 0 -1 0 0
```

**Method:** Adds up the pull of every other body on each body, pair by pair.

### add

**In plain words:** Adds two vectors, one component at a time.

**Call:** `out = ricemath.nbody.add(a, b)`

**Inputs:**

| Name | Type and size                   | Unit       | Meaning                                     | Limits                                                     |
| ---- | ------------------------------- | ---------- | ------------------------------------------- | ---------------------------------------------------------- |
| `a`  | real double or single; 3 values | input unit | First vector, or orbit size for hill_radius | Three components in the same units as b; no checked range. |
| `b`  | real double or single; 3 values | input unit | Second vector                               | Three components in the same units as a; no checked range. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 3 value(s) per call.. Result unit: input unit.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.add([3; 4; 0], [1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4 4 0
```

**Method:** Uses component sums.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Call:** `out = ricemath.nbody.angular_momentum(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                            |
| ----- | -------------------------------- | ----- | ------------------------- | ----------------------------------------------------------------- |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.    |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: L⁵/t³.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.angular_momentum([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 0 0.001
```

**Method:** Adds the mass times the cross product of position and velocity of every body.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Call:** `out = ricemath.nbody.center_of_mass(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                         |
| ----- | -------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.              |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out_pos, out_vel. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.center_of_mass([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.000999000999001 0 0 0 0.000999000999001 0
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Call:** `out = ricemath.nbody.changeover_weight(r, r_crit)`

**Inputs:**

| Name     | Type and size                | Unit | Meaning                 | Limits                                          |
| -------- | ---------------------------- | ---- | ----------------------- | ----------------------------------------------- |
| `r`      | real double or single scalar | L    | Separation              | Finite separation in L, at least zero.          |
| `r_crit` | real double or single scalar | L    | Outer changeover radius | Finite critical radius in L, greater than zero. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: 1.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, `r` is below 0, or `r_crit` is not above 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.changeover_weight(0.5, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.396687496825
```

**Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Call:** `out = ricemath.nbody.changeover_weight_derivative(r, r_crit)`

**Inputs:**

| Name     | Type and size                | Unit | Meaning                 | Limits                                          |
| -------- | ---------------------------- | ---- | ----------------------- | ----------------------------------------------- |
| `r`      | real double or single scalar | L    | Separation              | Finite separation in L, at least zero.          |
| `r_crit` | real double or single scalar | L    | Outer changeover radius | Finite critical radius in L, greater than zero. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: 1/L.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.changeover_weight_derivative(0.5, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
2.03221053701
```

**Method:** Takes the exact slope of the same polynomial.

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Call:** `out = ricemath.nbody.closest_pair(pos)`

**Inputs:**

| Name  | Type and size                    | Unit | Meaning                  | Limits                                                             |
| ----- | -------------------------------- | ---- | ------------------------ | ------------------------------------------------------------------ |
| `pos` | real double or single; 3n values | L    | Positions, in body order | Finite positions in L; at least two bodies, three components each. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector: zero-based i, zero-based j, distance.. Three entries: zero-based i, zero-based j, distance (L). The first pair wins a tie.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, or there are fewer than two bodies, or the distance is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.closest_pair([0; 0; 0; 1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 1 1
```

**Method:** Compares the squared distance of every pair.

### cross

**In plain words:** Gives a vector at right angles to both input vectors.

**Call:** `out = ricemath.nbody.cross(a, b)`

**Inputs:**

| Name | Type and size                   | Unit       | Meaning                                     | Limits                                              |
| ---- | ------------------------------- | ---------- | ------------------------------------------- | --------------------------------------------------- |
| `a`  | real double or single; 3 values | input unit | First vector, or orbit size for hill_radius | Three components; no checked range, in input units. |
| `b`  | real double or single; 3 values | input unit | Second vector                               | Three components; no checked range, in input units. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 3 value(s) per call.. Result unit: product of input units.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.cross([3; 4; 0], [1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 0 -4
```

**Method:** Uses the right-handed vector cross product.

### dot

**In plain words:** Multiplies matching vector components and adds the three products.

**Call:** `out = ricemath.nbody.dot(a, b)`

**Inputs:**

| Name | Type and size                   | Unit       | Meaning                                     | Limits                                              |
| ---- | ------------------------------- | ---------- | ------------------------------------------- | --------------------------------------------------- |
| `a`  | real double or single; 3 values | input unit | First vector, or orbit size for hill_radius | Three components; no checked range, in input units. |
| `b`  | real double or single; 3 values | input unit | Second vector                               | Three components; no checked range, in input units. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: product of input units.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.dot([3; 4; 0], [1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
3
```

**Method:** Uses the sum of three component products.

### drift

**In plain words:** Changes position with a fixed velocity over a time interval.

**Call:** `out = ricemath.nbody.drift(pos, vel, h)`

**Inputs:**

| Name  | Type and size                    | Unit | Meaning                   | Limits                                                                         |
| ----- | -------------------------------- | ---- | ------------------------- | ------------------------------------------------------------------------------ |
| `pos` | real double or single; 3n values | L    | Positions, in body order  | Positions in L; finite values, matching vel length, three components per body. |
| `vel` | real double or single; 3n values | L/t  | Velocities, in body order | Velocities in L/t; finite values, matching pos length.                         |
| `h`   | real double or single scalar     | t    | Time interval             | Signed finite interval in t.                                                   |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos. Result unit: L.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.drift([0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], 0.1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 0 0 1 0.1 0
```

**Method:** Uses position plus interval times velocity.

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Call:** `out = ricemath.nbody.energy(mu, pos, vel, softening)`

**Inputs:**

| Name        | Type and size                    | Unit  | Meaning                       | Limits                                                            |
| ----------- | -------------------------------- | ----- | ----------------------------- | ----------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t² | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `pos`       | real double or single; 3n values | L     | Positions, in body order      | Finite positions in L; three components per body, matching mu.    |
| `vel`       | real double or single; 3n values | L/t   | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu. |
| `softening` | real double or single scalar     | L     | Length to soften close forces | Finite Plummer length in L, at least zero.                        |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: L⁵/t⁴.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.energy([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], 0);
fprintf('%.12g ', out); fprintf('\n');
```

```text
-0.0005
```

**Method:** Adds the motion energy of each body to the pull energy of each pair.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Call:** `out = ricemath.nbody.from_jacobi(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                              |
| ----- | -------------------------------- | ----- | ------------------------- | ----------------------------------------------------------------------------------- |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                      |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.                   |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out_pos, out_vel. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.from_jacobi([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
-0.000999000999001 0 0 0.999000999001 0 0 0 -0.000999000999001 0 0 0.999000999001 0
```

**Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Call:** `out = ricemath.nbody.hill_radius(a, e, mu_body, mu_central)`

**Inputs:**

| Name         | Type and size                | Unit        | Meaning                                     | Limits                                       |
| ------------ | ---------------------------- | ----------- | ------------------------------------------- | -------------------------------------------- |
| `a`          | real double or single scalar | L           | First vector, or orbit size for hill_radius | Finite positive semimajor axis in L.         |
| `e`          | real double or single scalar | 1 (no unit) | Orbit shape                                 | Finite dimensionless eccentricity in [0, 1). |
| `mu_body`    | real double or single scalar | L³/t²       | Orbiting mass times G                       | Finite nonnegative G times mass in L^3/t^2.  |
| `mu_central` | real double or single scalar | L³/t²       | Central mass times G                        | Finite positive G times mass in L^3/t^2.     |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: L.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, or one is outside its range. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.hill_radius(1, 0.1, 0.001, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.0624025146916
```

**Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Call:** `out = ricemath.nbody.inertia_tensor(mu, pos)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                         |
| ----- | -------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Nine entries in row order: Ixx, Ixy, Ixz, Iyx, Iyy, Iyz, Izx, Izy, Izz. Unit L⁵/t².

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.inertia_tensor([1; 0.001], [0; 0; 0; 1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 0 0 0 0.000999000999001 0 0 0 0.000999000999001
```

**Method:** Builds the table from the offsets of the bodies from the balance point.

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Call:** `out = ricemath.nbody.kepler_drift(gm, pos, vel, dt)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                      | Limits                                              |
| ----- | -------------------------------- | ----- | ---------------------------- | --------------------------------------------------- |
| `gm`  | real double or single scalar     | L³/t² | Total mass times G           | Finite positive gravitational parameter in L^3/t^2. |
| `pos` | real double or single; 3n values | L     | Positions, in body order     | Three finite components in L; nonzero position.     |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order    | Three finite components in L/t.                     |
| `dt`  | real double or single scalar     | t     | Time step or search interval | Signed finite interval in t; zero allowed.          |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 6 value(s) per call.. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.kepler_drift(1, [1; 0; 0], [0; 1; 0], 0.01);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.999950000417 0.00999983333417 0 -0.00999983333417 0.999950000417 0
```

**Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### kick

**In plain words:** Changes velocity with a fixed acceleration over a time interval.

**Call:** `out = ricemath.nbody.kick(vel, acc, h)`

**Inputs:**

| Name  | Type and size                    | Unit | Meaning                   | Limits                                                                            |
| ----- | -------------------------------- | ---- | ------------------------- | --------------------------------------------------------------------------------- |
| `vel` | real double or single; 3n values | L/t  | Velocities, in body order | Velocities in L/t; finite values, matching acc length, three components per body. |
| `acc` | real double or single; 3n values | L/t² | Work accelerations        | Accelerations in L/t^2; finite values, matching vel length.                       |
| `h`   | real double or single scalar     | t    | Time interval             | Signed finite interval in t.                                                      |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: vel. Result unit: L/t.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.kick([0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0.1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 0 0 0 1 0
```

**Method:** Uses velocity plus interval times acceleration.

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Call:** `out = ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite nonnegative Plummer length in L.                                                      |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.leapfrog_dkd([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.99981250586e-08 2.49990625293e-10 0 0.999950001875 0.00999975000937 0 9.99962501172e-06 4.99981250586e-08 0 -0.00999962501172 0.999950001875 0 0.000999962501172 4.99981250586e-06 0 -0.999962501172 -0.00499981250586 0
```

**Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Call:** `out = ricemath.nbody.leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite nonnegative Plummer length in L.                                                      |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.leapfrog_kdk([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
5e-08 0 0 0.99995 0.01 0 9.99975048118e-06 5.00000073121e-08 0 -0.00999975048118 0.999949999993 0 0.000999950096235 1.00000014624e-05 0 -0.999950096235 -0.0100000014624 0
```

**Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Call:** `out = ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `pos_c`     | real double or single; 3n values | L           | Position corrections          | Rounding correction. Start with zeros; keep the returned correction between calls.           |
| `vel_c`     | real double or single; 3n values | L/t         | Velocity corrections          | Rounding correction. Start with zeros; keep the returned correction between calls.           |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite nonnegative Plummer length in L.                                                      |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc, pos_c, vel_c. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries. Then position corrections (L) and velocity corrections (L/t).

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. A `pos_c` or `vel_c` list has the wrong length or a value that is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.leapfrog_kdk_compensated([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], [0; 0; 0; 0; 0; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
5e-08 0 0 0.99995 0.01 0 9.99975048118e-06 5.00000073121e-08 0 -0.00999975048118 0.999949999993 0 0.000999950096235 1.00000014624e-05 0 -0.999950096235 -0.0100000014624 0 0 0 0 5.50910228894e-18 0 0 -8.47032947254e-22 0 0 8.67361737988e-19 -1.9671493167e-17 0
```

**Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Call:** `out = ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)`

**Inputs:**

| Name | Type and size                   | Unit | Meaning                      | Limits                                      |
| ---- | ------------------------------- | ---- | ---------------------------- | ------------------------------------------- |
| `r1` | real double or single; 3 values | L    | First position               | Finite position in L; three components.     |
| `v1` | real double or single; 3 values | L/t  | First velocity               | Finite velocity in L/t; three components.   |
| `r2` | real double or single; 3 values | L    | Second position              | Finite position in L; three components.     |
| `v2` | real double or single; 3 values | L/t  | Second velocity              | Finite velocity in L/t; three components.   |
| `dt` | real double or single scalar    | t    | Time step or search interval | Finite search duration in t, at least zero. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 2 value(s) per call.. Two entries: time (t), distance (L).

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, `dt` is below 0, or the result is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.linear_closest_approach([0; 0; 0], [0; 0; 0], [1; 0; 0], [-1; 0; 0], 2);
fprintf('%.12g ', out); fprintf('\n');
```

```text
1 0
```

**Method:** Finds the minimum of the distance on a straight path, within the time window.

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Call:** `out = ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)`

**Inputs:**

| Name         | Type and size                   | Unit | Meaning                      | Limits                                      |
| ------------ | ------------------------------- | ---- | ---------------------------- | ------------------------------------------- |
| `r1`         | real double or single; 3 values | L    | First position               | Finite position in L; three components.     |
| `v1`         | real double or single; 3 values | L/t  | First velocity               | Finite velocity in L/t; three components.   |
| `r2`         | real double or single; 3 values | L    | Second position              | Finite position in L; three components.     |
| `v2`         | real double or single; 3 values | L/t  | Second velocity              | Finite velocity in L/t; three components.   |
| `radius_sum` | real double or single scalar    | L    | Sum of body radii            | Finite sum of radii in L, at least zero.    |
| `dt`         | real double or single scalar    | t    | Time step or search interval | Finite search duration in t, at least zero. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. two rows: presence (0 or 1), time (zero when absent).. Two entries: presence (0 or 1), time (t; 0 when absent).

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.linear_collision_time([0; 0; 0], [0; 0; 0], [1; 0; 0], [-1; 0; 0], 0.1, 2);
fprintf('%.12g ', out); fprintf('\n');
```

```text
1 0.9
```

**Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Call:** `out = ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)`

**Inputs:**

| Name  | Type and size                   | Unit  | Meaning             | Limits                                                              |
| ----- | ------------------------------- | ----- | ------------------- | ------------------------------------------------------------------- |
| `mu1` | real double or single scalar    | L³/t² | First mass times G  | Finite nonnegative G times mass in L^3/t^2; total must be positive. |
| `r1`  | real double or single; 3 values | L     | First position      | Finite position in L; three components.                             |
| `v1`  | real double or single; 3 values | L/t   | First velocity      | Finite velocity in L/t; three components.                           |
| `mu2` | real double or single scalar    | L³/t² | Second mass times G | Finite nonnegative G times mass in L^3/t^2; total must be positive. |
| `r2`  | real double or single; 3 values | L     | Second position     | Finite position in L; three components.                             |
| `v2`  | real double or single; 3 values | L/t   | Second velocity     | Finite velocity in L/t; three components.                           |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 7 value(s) per call.. Seven entries: mu (L³/t²), position x/y/z (L), velocity x/y/z (L/t).

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, a mass is below 0, or both masses are 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.merge_pair(0.001, [0; 0; 0], [0; 0; 0], 0.002, [1; 0; 0], [-1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.003 0.666666666667 0 0 -0.666666666667 0 0
```

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Call:** `out = ricemath.nbody.min_crossing_time(pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit | Meaning                   | Limits                                                             |
| ----- | -------------------------------- | ---- | ------------------------- | ------------------------------------------------------------------ |
| `pos` | real double or single; 3n values | L    | Positions, in body order  | Nonempty finite positions in L; three components per body.         |
| `vel` | real double or single; 3n values | L/t  | Velocities, in body order | Finite velocities in L/t; three components per body, matching pos. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: t.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.min_crossing_time([0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
1
```

**Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Call:** `out = ricemath.nbody.min_free_fall_time(mu, pos)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                         |
| ----- | -------------------------------- | ----- | ------------------------- | -------------------------------------------------------------- |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.         |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: t.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.min_free_fall_time([1; 0.001], [0; 0; 0; 1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.999500374688
```

**Method:** Takes the smallest pair time over all pairs with mass.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Call:** `out = ricemath.nbody.min_pair_period(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                             |
| ----- | -------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------ |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.             |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.     |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching pos. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: t.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.min_pair_period([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
6.2706471482
```

**Method:** Computes the Kepler period of each bound pair and keeps the smallest.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Call:** `out = ricemath.nbody.moment_of_inertia(mu, pos)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                         |
| ----- | -------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: L⁵/t².

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.moment_of_inertia([1; 0.001], [0; 0; 0; 1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.000999000999001
```

**Method:** Adds the mass times the squared distance from the balance point.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Call:** `out = ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                         |
| ----- | -------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.              |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: L⁵/t³.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.moment_of_inertia_rate([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0
```

**Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Call:** `out = ricemath.nbody.momentum(mu, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                            |
| ----- | -------------------------------- | ----- | ------------------------- | ----------------------------------------------------------------- |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: L⁴/t³.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.momentum([1; 0.001], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0 0.001 0
```

**Method:** Adds the mass times the velocity of every body.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Call:** `out = ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)`

**Inputs:**

| Name         | Type and size                | Unit  | Meaning              | Limits                                      |
| ------------ | ---------------------------- | ----- | -------------------- | ------------------------------------------- |
| `a1`         | real double or single scalar | L     | First orbit size     | Finite positive semimajor axis in L.        |
| `a2`         | real double or single scalar | L     | Second orbit size    | Finite positive semimajor axis in L.        |
| `mu1`        | real double or single scalar | L³/t² | First mass times G   | Finite nonnegative G times mass in L^3/t^2. |
| `mu2`        | real double or single scalar | L³/t² | Second mass times G  | Finite nonnegative G times mass in L^3/t^2. |
| `mu_central` | real double or single scalar | L³/t² | Central mass times G | Finite positive G times mass in L^3/t^2.    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: L.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.mutual_hill_radius(1, 1.2, 0.001, 0.002, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.11
```

**Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### norm

**In plain words:** Tells you the length of a vector.

**Call:** `out = ricemath.nbody.norm(a)`

**Inputs:**

| Name | Type and size                   | Unit       | Meaning                                     | Limits                                              |
| ---- | ------------------------------- | ---------- | ------------------------------------------- | --------------------------------------------------- |
| `a`  | real double or single; 3 values | input unit | First vector, or orbit size for hill_radius | Three components; no checked range, in input units. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: input unit.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.norm([3; 4; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
5
```

For single precision, use `single` inputs:

```matlab
out = ricemath.nbody.norm(single([3; 4; 0]));
fprintf('%s %.12g\n', class(out), out);
```

```text
single 5
```

**Method:** Uses the square root of the sum of squared components.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Call:** `out = ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)`

**Inputs:**

| Name      | Type and size                   | Unit  | Meaning                        | Limits                                                   |
| --------- | ------------------------------- | ----- | ------------------------------ | -------------------------------------------------------- |
| `mu_pair` | real double or single scalar    | L³/t² | Sum of the pair masses times G | Finite positive total G times mass in L^3/t^2.           |
| `dr`      | real double or single; 3 values | L     | Relative position              | Three finite relative position components in L; nonzero. |
| `dv`      | real double or single; 3 values | L/t   | Relative velocity              | Three finite relative velocity components in L/t.        |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: 1.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.pair_eccentricity(1, [1; 0; 0], [0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0
```

**Method:** Takes the length of the eccentricity vector of the pair.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Call:** `out = ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)`

**Inputs:**

| Name      | Type and size                   | Unit  | Meaning                        | Limits                                                   |
| --------- | ------------------------------- | ----- | ------------------------------ | -------------------------------------------------------- |
| `mu_pair` | real double or single scalar    | L³/t² | Sum of the pair masses times G | Finite positive total G times mass in L^3/t^2.           |
| `dr`      | real double or single; 3 values | L     | Relative position              | Three finite relative position components in L; nonzero. |
| `dv`      | real double or single; 3 values | L/t   | Relative velocity              | Three finite relative velocity components in L/t.        |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 1 value(s) per call.. Result unit: L.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.pair_semi_major_axis(1, [1; 0; 0], [0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
1
```

**Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### scale

**In plain words:** Multiplies each component of a vector by a number.

**Call:** `out = ricemath.nbody.scale(s, a)`

**Inputs:**

| Name | Type and size                   | Unit        | Meaning                                     | Limits                                              |
| ---- | ------------------------------- | ----------- | ------------------------------------------- | --------------------------------------------------- |
| `s`  | real double or single scalar    | factor unit | Scale factor                                | Scalar; no checked range, in scalar units.          |
| `a`  | real double or single; 3 values | input unit  | First vector, or orbit size for hill_radius | Three components; no checked range, in input units. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 3 value(s) per call.. Result unit: factor times input unit.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.scale(2, [3; 4; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
6 8 0
```

**Method:** Uses scalar multiplication.

### sub

**In plain words:** Subtracts the second vector from the first, one component at a time.

**Call:** `out = ricemath.nbody.sub(a, b)`

**Inputs:**

| Name | Type and size                   | Unit       | Meaning                                     | Limits                                                     |
| ---- | ------------------------------- | ---------- | ------------------------------------------- | ---------------------------------------------------------- |
| `a`  | real double or single; 3 values | input unit | First vector, or orbit size for hill_radius | Three components in the same units as b; no checked range. |
| `b`  | real double or single; 3 values | input unit | Second vector                               | Three components in the same units as a; no checked range. |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. 3 value(s) per call.. Result unit: input unit.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Supply complete three-component vectors. These vector formulas do not check finite values; a nonfinite result can propagate. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.sub([3; 4; 0], [1; 0; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
2 4 0
```

**Method:** Uses component differences.

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Call:** `out = ricemath.nbody.suzuki4(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.suzuki4([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.99995841631e-08 1.66666113114e-10 0 0.999950000416 0.00999983333389 0 9.99983366677e-06 4.99995866631e-08 0 -0.00999983366677 0.999950000413 0 0.000999964340782 7.92743265663e-06 0 -0.999964340782 -0.00792743265663 0
```

**Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Call:** `out = ricemath.nbody.suzuki6(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.suzuki6([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.9999584168e-08 1.66665840002e-10 0 0.999950000416 0.00999983333416 0 9.99983366748e-06 4.9999586668e-08 0 -0.00999983366748 0.999950000413 0 0.000999956919805 9.22670304627e-06 0 -0.999956919805 -0.00922670304627 0
```

**Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Call:** `out = ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                         |
| ----- | -------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------------------ |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                 |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.              |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.to_center_of_mass_frame([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
-0.000999000999001 0 0 0.999000999001 0 0 0 -0.000999000999001 0 0 0.999000999001 0
```

**Method:** Subtracts the balance point from each position and its velocity from each velocity.

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Call:** `out = ricemath.nbody.to_jacobi(mu, pos, vel)`

**Inputs:**

| Name  | Type and size                    | Unit  | Meaning                   | Limits                                                                              |
| ----- | -------------------------------- | ----- | ------------------------- | ----------------------------------------------------------------------------------- |
| `mu`  | real double or single; n values  | L³/t² | Mass of each body times G | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive. |
| `pos` | real double or single; 3n values | L     | Positions, in body order  | Finite positions in L; three components per body, matching mu.                      |
| `vel` | real double or single; 3n values | L/t   | Velocities, in body order | Finite velocities in L/t; three components per body, matching mu.                   |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out_pos, out_vel. Position components have unit L. Velocity components have unit L/t. All positions come before all velocities.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.to_jacobi([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0]);
fprintf('%.12g ', out); fprintf('\n');
```

```text
0.000999000999001 0 0 1 0 0 0 0.000999000999001 0 0 1 0
```

**Method:** Builds each coordinate from the balance point of the earlier bodies.

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Call:** `out = ricemath.nbody.triple_jump6(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.triple_jump6([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.99995841679e-08 1.666658418e-10 0 0.999950000416 0.00999983333416 0 9.99983366746e-06 4.99995866679e-08 0 -0.00999983366746 0.999950000413 0 0.000999934833173 2.0639105597e-06 0 -0.999934833173 -0.0020639105597 0
```

**Method:** Sixth-order triple-jump composition built on `yoshida4`.

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Call:** `out = ricemath.nbody.triple_jump8(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.triple_jump8([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.9999584168e-08 1.66665840002e-10 0 0.999950000416 0.00999983333416 0 9.99983366748e-06 4.9999586668e-08 0 -0.00999983366748 0.999950000413 0 0.000999920809773 1.14197504304e-06 0 -0.999920809773 -0.00114197504304 0
```

**Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### version

**In plain words:** Tells you which version of the library you use.

**Call:** `out = ricemath.nbody.version()`

**Inputs:**

| Name | Type and size | Unit | Meaning  | Limits     |
| ---- | ------------- | ---- | -------- | ---------- |
| None | —             | —    | No input | No inputs. |

**Result:** Character row vector: the library version. It has no unit.

**Errors:** No numeric input errors.

**Example:**

```matlab
out = ricemath.nbody.version();
fprintf('%s\n', out);
```

```text
0.1.2
```

**Method:** Reads the version string from the library.

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Call:** `out = ricemath.nbody.virial_ratio(mu, pos, vel, softening)`

**Inputs:**

| Name        | Type and size                    | Unit  | Meaning                       | Limits                                                            |
| ----------- | -------------------------------- | ----- | ----------------------------- | ----------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t² | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.            |
| `pos`       | real double or single; 3n values | L     | Positions, in body order      | Finite positions in L; three components per body, matching mu.    |
| `vel`       | real double or single; 3n values | L/t   | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu. |
| `softening` | real double or single scalar     | L     | Length to soften close forces | Finite nonnegative Plummer length in L.                           |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: out. Result unit: 1.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.virial_ratio([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], 0);
fprintf('%.12g ', out); fprintf('\n');
```

```text
1
```

**Method:** Divides twice the motion energy by the size of the pull energy.

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Call:** `out = ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)`

**Inputs:**

| Name    | Type and size                    | Unit        | Meaning                      | Limits                                                                                       |
| ------- | -------------------------------- | ----------- | ---------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`    | real double or single; n values  | L³/t²       | Mass of each body times G    | Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive.          |
| `pos`   | real double or single; 3n values | L           | Positions, in body order     | Finite positions in L; three components per body, matching mu.                               |
| `vel`   | real double or single; 3n values | L/t         | Velocities, in body order    | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`   | real double or single; 3n values | L/t²        | Work accelerations           | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `jpos`  | real double or single; 3n values | L           | Work Jacobi positions        | Jacobi workspace in L; three components per body, contents unspecified.                      |
| `jvel`  | real double or single; 3n values | L/t         | Work Jacobi velocities       | Jacobi workspace in L/t; three components per body, contents unspecified.                    |
| `dt`    | real double or single scalar     | t           | Time step or search interval | Signed finite step size in t; zero allowed.                                                  |
| `steps` | real double or single scalar     | 1 (no unit) | Number of steps              | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc, jpos, jvel. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries. Then Jacobi positions (L) and velocities (L/t).

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.wisdom_holman([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.99995841681e-08 1.6666584e-10 0 0.999950000416 0.00999983333416 0 9.99983366748e-06 4.9999586668e-08 0 -0.00999983366748 0.999950000413 0 0.000999950100408 9.99983466746e-06 0 -0.999950100408 -0.00999983466746 0 0.000999000999001 9.99000999001e-06 0 0.999949950416 0.00999983316749 0 0 0.000999000999001 0 -0.0100098335011 0.999949950414 0
```

**Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Call:** `out = ricemath.nbody.yoshida4(mu, pos, vel, acc, softening, dt, steps)`

**Inputs:**

| Name        | Type and size                    | Unit        | Meaning                       | Limits                                                                                       |
| ----------- | -------------------------------- | ----------- | ----------------------------- | -------------------------------------------------------------------------------------------- |
| `mu`        | real double or single; n values  | L³/t²       | Mass of each body times G     | Nonempty finite nonnegative G times masses in L^3/t^2.                                       |
| `pos`       | real double or single; 3n values | L           | Positions, in body order      | Finite positions in L; three components per body, matching mu.                               |
| `vel`       | real double or single; 3n values | L/t         | Velocities, in body order     | Finite velocities in L/t; three components per body, matching mu.                            |
| `acc`       | real double or single; 3n values | L/t²        | Work accelerations            | Work accelerations in L/t^2; three components per body, matching mu; initial values ignored. |
| `softening` | real double or single scalar     | L           | Length to soften close forces | Finite Plummer length in L, at least zero.                                                   |
| `dt`        | real double or single scalar     | t           | Time step or search interval  | Signed finite step size in t; zero allowed.                                                  |
| `steps`     | real double or single scalar     | 1 (no unit) | Number of steps               | Dimensionless whole count in [0, 4294967295], checked before integration.                    |

**Result:** A real column vector of class `double`, or `single` when any input is `single`. column vector packed in this order: pos, vel, acc. Groups: positions (L), velocities (L/t), accelerations (L/t²). Each group has 3n entries.

**Errors:** `ricemath:nbody:invalid_input` means an input or size is wrong. Correct it to the limits above. `ricemath:nbody:no_value` means no finite result is available. A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. The binding discards a failed result and leaves your input arrays unchanged. Use two outputs for C status details; see [Errors](#errors).

**Example:** Use one length unit and one time unit.

```matlab
out = ricemath.nbody.yoshida4([1; 0.001], [0; 0; 0; 1; 0; 0], [0; 0; 0; 0; 1; 0], [0; 0; 0; 0; 0; 0], 0, 0.01, 1);
fprintf('%.12g ', out); fprintf('\n');
```

```text
4.9999583901e-08 1.66674363967e-10 0 0.999950000416 0.00999983332564 0 9.9998336226e-06 4.99995864009e-08 0 -0.0099998336226 0.999950000414 0 0.000999949061201 3.24391306466e-06 0 -0.999949061201 -0.00324391306466 0
```

**Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

## Errors

One output (`out = ricemath.nbody.f(...)`) throws an error with the identifier
`ricemath:nbody:<kind name>` (for example `ricemath:nbody:invalid_input`) and the Rust message.
Two outputs (`[out, err] = ricemath.nbody.f(...)`) never throw on a C status: `out` is `[]` and `err` holds
`status`, `kind_name`, `message`, and the detail fields `field` and `reason`. On success `err` is `[]`.

The wrapper can still throw for nonnumeric or complex inputs, wrong shapes, or invalid step counts, even with two outputs. Core failures use `invalid_input` or `no_value`. Boundary failures can use `null_pointer`, `panic` or `unknown`; check the installation and report those failures. Each identifier starts with `ricemath:nbody:`.

## Number types

`double` means 64-bit floating point. `single` means 32-bit floating point. Both use the same functions. A `single` input converts all numeric arguments to `single`. Large integer step counts may round in single precision. Results are packed columns; scalar and fixed-vector calls can expand over arrays. `version` returns text. The two-output error object has `status`, `kind_name`, `message` and any supplied `field` and `reason`. On success `err` is empty.

## Uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change: same signature, same error messages, same result and the same bits, and no new argument.

To add an uncertainty, replace a number by a scalar struct with the fields `value` and `std_dev`. You can mix structs and plain numbers; a plain number is an exact input (`std_dev` 0). The functions are `hill_radius`, `changeover_weight`, `changeover_weight_derivative`, `mutual_hill_radius` and `henon_units_hm86`. Plain call and uncertain call side by side:

```matlab
plain = ricemath.nbody.hill_radius(1, 0.1, 0.001, 1);
measured = ricemath.nbody.hill_radius(struct('value', 1, 'std_dev', 0.01), 0.1, 0.001, 1);
fprintf('%.6g\n', plain);
fprintf('%.6g %.6g\n', measured.value, measured.std_dev);
```

```text
0.0624025
0.0624025 0.000624025
```

- The result is a struct with `value`, `std_dev`, `gradient` (one partial derivative for each input, in the order of the plain function) and `warnings`. `value` has the same bits as the plain result.
- The inputs count as independent. If they are linked, use `gradient` with your own correlation matrix: the variance is the sum over i and j of `g(i) * g(j) * u(i) * u(j) * r(i,j)`.
- `std_dev` has the unit of its input. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.
- If an input plus or minus 2 standard deviations leaves its range, the call gives the full result, adds `near_limit: <input>` to `warnings` and calls `warning` with the identifier `ricemath:nbody:near_limit`. A nominal value outside the range is an error, as in the plain call.
- An output that cannot be given is `NaN`, and `unavailable` maps the output name to the reason.
- An array of structs is not supported and gives an error.
- An `Uncertain` value of the RiceMath uncertain library is a handle in a plain double. The call cannot recognize it, so its correlations are lost without a message. Pass a struct with `value` and `std_dev`.

The tests are in `matlab/tests/test_uncertain.m`; they compare with `tests/data/uncertain_reference.tsv`.

## Accuracy

The binding preserves the bits of the core calculation. Tests compare the results with calculations at 60 decimal digits and with NumPy and SciPy results. The report covers 19 functions. Its largest scaled error is 4.607 million for double precision and 470700 for single precision. These are multiples of machine precision times the case scale, not relative errors. Machine precision is about 2.22 × 10⁻¹⁶ for double and 1.19 × 10⁻⁷ for single. Difficult close pairs and large absolute coordinates can lose more digits.

The [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) gives the measured values. These checks do not measure long-run energy conservation or speed.

## Release notes

- Unreleased: MATLAB, Octave and Excel bindings are available in this repository. No package archive or store listing is released for these bindings.
- 0.1.1: package and documentation fixes. The bindings use library version 0.1.1.
- 0.1.0: gravity, energy, conserved quantities, fixed time steps, Jacobi coordinates, close-pair checks and time scales.

Read the full [change log](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

## Technical notes

The functions call the C library through `matlab/src/mex_core.c`. MATLAB `checkcode` is a manual check that needs a MATLAB licence.

The result has the bits of the Rust core, for both `double` and `single`.

**Lint and tests**

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric`) runs on `matlab/`. An exception is
  `% mh:ignore_style -- <reason>` and needs a reason.
- The gateway C file has its own strict C lint step.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` (`%!test` blocks), among them the replay of the
  fixture rows and the checks of this document.

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
