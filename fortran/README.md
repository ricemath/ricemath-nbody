# ricemath-nbody for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

The source is in the [fortran folder](https://github.com/ricemath/ricemath-nbody/tree/main/fortran).

## What the library does

`ricemath-nbody` works out how bodies move when they pull on each other with gravity. You give it the mass, position and velocity of each body. It tells you where they go next. The Fortran module is named `ricemath_nbody`. It calls the C library of the package.

## How to install it

You need gfortran, fpm and Rust. Get the source of the library. In its folder, run these commands:

```sh
cargo build --release -p ricemath-nbody-capi
cd fortran
export LIBRARY_PATH=../target/release LD_LIBRARY_PATH=../target/release
fpm test
```

To use the module in your own fpm project, add the `fortran` folder to your `fpm.toml` as a path dependency, and keep `LIBRARY_PATH` as above.

## One complete example

A light body moves on a circle around a heavy body. The program takes 1000 steps.

```fortran
program example
  use iso_c_binding, only: c_double
  use ricemath_nbody
  implicit none
  real(c_double) :: mu(2), pos(3, 2), vel(3, 2), acc(3, 2), dist
  integer :: i, j, status
  mu = [1.0_c_double, 0.000001_c_double]
  pos = reshape([0.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double, 0.0_c_double], [3, 2])
  vel = reshape([0.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double, 0.0_c_double], [3, 2])
  acc = 0
  call rm_leapfrog_kdk(mu, pos, vel, acc, 0.0_c_double, 0.001_c_double, 1000, status)
  if (status /= 0) stop 1
  call rm_closest_pair(pos, i, j, dist, status)
  print '(3F7.3)', pos(:, 2)
  print '(F7.3)', dist
end program
```

It prints the new position of the light body, then the distance between the two bodies:

```text
  0.540  0.841  0.000
  1.000
```

## How to read an error

A function does not stop your program. It sets the last argument, `status`. The value 0 (`rm_ok`) means success. Any other value means that the function gave no answer, and the output arguments hold no result. Call `rm_error_kind(status)` to get the kind: `rm_invalid_input` (1) means that an input is not allowed, and `rm_no_value` (2) means that there is no answer for these inputs.

```fortran
call rm_energy(mu, pos, vel, 0.0_c_double, e, status)
if (status /= 0) print *, 'error kind', rm_error_kind(status)
```

## Common inputs

- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. There is at least one body.
- `pos`: the positions, an array of shape `(3, n)`: one column for each body, in length units.
- `vel`: the velocities, in the same shape, in length units per time unit.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Two bodies at the same place need a value above 0.
- `dt`: the length of one time step, in time units. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

Use one set of units in each call. All real numbers are `real(c_double)`.

## Forces and energy

### accelerations

`call rm_accelerations(mu, pos, softening, acc, status)`

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

`acc` gets the pull on each body, in length per time².

### energy

`call rm_energy(mu, pos, vel, softening, energy, status)`

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

`energy` is the total energy times `G`, in length⁵ per time⁴.

## Conserved quantities and the centre-of-mass frame

### momentum

`call rm_momentum(mu, vel, momentum, status)`

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

`momentum` is three numbers: the total momentum times `G`, in length⁴ per time³.

### angular_momentum

`call rm_angular_momentum(mu, pos, vel, momentum, status)`

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

`momentum` is three numbers: the spin times `G`, in length⁵ per time³.

### center_of_mass

`call rm_center_of_mass(mu, pos, vel, com_pos, com_vel, status)`

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

`com_pos` is the balance point and `com_vel` its velocity.

### to_center_of_mass_frame

`call rm_to_center_of_mass_frame(mu, pos, vel, status)`

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

`pos` and `vel` are changed in place.

## Moving bodies forward in time

The functions of this group change `pos`, `vel` and `acc` in place. `steps` is a whole number from 0 up. `acc` is a work array of the same shape as `pos`. Its start values do not matter.

### leapfrog_kdk

`call rm_leapfrog_kdk(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

### leapfrog_dkd

`call rm_leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

### yoshida4

`call rm_yoshida4(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

### triple_jump6

`call rm_triple_jump6(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

### triple_jump8

`call rm_triple_jump8(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

## Jacobi coordinates

### to_jacobi

`call rm_to_jacobi(mu, pos, vel, jpos, jvel, status)`

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

`jpos` and `jvel` get the Jacobi coordinates. Entry 1 is the balance point of the whole system. The first value of `mu` is above 0.

### from_jacobi

`call rm_from_jacobi(mu, jpos, jvel, pos, vel, status)`

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

`pos` and `vel` get the position and velocity of each body.

## Close encounters

### closest_pair

`call rm_closest_pair(pos, i, j, distance, status)`

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

`i` and `j` are the body numbers, counted from 1. `distance` is their distance in length units. There are at least two bodies.

### linear_closest_approach

`call rm_linear_closest_approach(r1, v1, r2, v2, dt, result, status)`

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

Inputs: positions `r1`, `r2` and velocities `v1`, `v2`, three numbers each. `dt` is the length of time to look at, at least 0. `result(1)` is the time of the closest pass and `result(2)` the distance then.

## Time scales and orbit measures

### min_free_fall_time

`call rm_min_free_fall_time(mu, pos, time, status)`

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

`time` is one time.

### min_crossing_time

`call rm_min_crossing_time(pos, vel, time, status)`

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

`time` is one time.

### hill_radius

`call rm_hill_radius(a, e, mu_body, mu_central, radius, status)`

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

Inputs: orbit size `a` above 0, eccentricity `e` from 0 to below 1, `mu_body` at least 0, `mu_central` above 0. `radius` is one length.

### virial_ratio

`call rm_virial_ratio(mu, pos, vel, softening, ratio, status)`

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

`ratio` is one number without unit.

## Small helpers

- `rm_version()`: the version of the library, as text.
- `rm_error_kind(status)`: the kind of a status, as a whole number.

Not in this language: suzuki4, suzuki6, changeover_weight, changeover_weight_derivative, linear_collision_time, merge_pair, mutual_hill_radius, inertia_tensor, moment_of_inertia, moment_of_inertia_rate, kepler_drift, wisdom_holman, leapfrog_kdk_compensated, min_pair_period, pair_eccentricity, pair_semi_major_axis

## Release notes

### 0.1.1

- First Fortran module.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is optional. Plain calls do not change: same arguments, same result, same status.

The type `measured` holds a value and a standard deviation (`std_dev`; 0 is an exact input). The name `rm_hill_radius` is a generic name: with plain reals it is the plain procedure, with `measured` arguments it is the uncertain one. Give one `measured` for each input, in the order of the plain procedure. The optional last argument `corr` is the 4 x 4 correlation matrix (the identity when it is missing).

```fortran
use ricemath_nbody
real(c_double) :: radius
type(measured_out) :: out
integer :: status

! Plain call.
call rm_hill_radius(1.0d0, 0.2d0, 0.0003d0, 1.3d0, radius, status)

! Uncertain call.
call rm_hill_radius(measured(1.0d0, 0.01d0), measured(0.2d0, 0.02d0), &
                    measured(0.0003d0, 1.0d-5), measured(1.3d0, 0.03d0), out, status)
! out%value, out%std_dev, out%gradient(1:4), out%note
```

The value of the uncertain result has the same bits as the plain result. A std_dev that is negative, infinite or NaN gives a status of kind 6 (`rm_bad_std_dev`).

### How to read the note

`out%note` is 0 when there is nothing to report. A near_limit note means that an input is within 2 standard deviations of its limit: the result is complete and `status` is 0. `rm_note_text(out%note)` gives the text, for example `near_limit: input 2` (inputs are counted from 1). Read the note after every call.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
