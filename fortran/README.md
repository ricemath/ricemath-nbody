# ricemath-nbody for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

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

### yoshida6

`call rm_yoshida6(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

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

## Vector helpers and single stages

These work on one vector of three numbers, or on `(3, n)` arrays of bodies. They check no value: a NaN goes through to the result and `status` stays 0.

### add

`call rm_add(a, b, out, status)`

**In plain words:** Adds two vectors of three numbers. You need it for your own step code, when you want the same rounding as the library.

`a`, `b` and `out` have 3 numbers. `out = a + b`.

### dot

`call rm_dot(a, b, out, status)`

**In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another.

`a` and `b` have 3 numbers. `out` is one number.

### norm

`call rm_norm(a, out, status)`

**In plain words:** Gives the length of a vector. You need it for a distance or a speed.

`a` has 3 numbers. `out` is its length, one number.

### kick

`call rm_kick(vel, acc, h, status)`

**In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method.

`vel` changes in place by `h * acc`, in length per time. `h` is a time and may be negative.

### drift

`call rm_drift(pos, vel, h, status)`

**In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method.

`pos` changes in place by `h * vel`, in length units. `h` is a time and may be negative.

## More integrators

The functions of this group change `pos`, `vel` and `acc` in place, as the group of the leapfrog does. `acc` is a work array of shape `(3, n)`.

### suzuki4

`call rm_suzuki4(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

A method of order 4, with 5 leapfrog stages in each step.

### suzuki6

`call rm_suzuki6(mu, pos, vel, acc, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

A method of order 6, with 25 leapfrog stages in each step.

### leapfrog_kdk_compensated

`call rm_leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps, status)`

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

`pos_c` and `vel_c` have the shape `(3, n)` and hold the lost low digits of the sums. Set them to 0 before the first call and keep them between calls.

### wisdom_holman

`call rm_wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps, status)`

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

Body 1 is the central body, with `mu` above 0. `acc`, `jpos` and `jvel` are work arrays of shape `(3, n)`. `dt` is a time.

### hybrid_c99

`call rm_hybrid_c99(mu, pos, vel, r_crit, dt, steps, substeps, status)`

**In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings.

Body 1 is the central body. `r_crit(n)` is one radius for each body, in length units. `substeps` is from 1 to 65535. The work arrays are made inside the call.

### hybrid_dll98

`call rm_hybrid_dll98(mu, pos, vel, r_crit, dt, steps, levels, substeps, ratio, status)`

**In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth.

`levels` is from 0 to 8, `substeps` at least 1 and `ratio` in (0, 1). The work arrays are made inside the call.

## Orbits and invariants of a pair

### kepler_drift

`call rm_kepler_drift(gm, pos, vel, dt, new_pos, new_vel, status)`

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

`gm` is `G` times the sum of the two masses. `pos` and `vel` are 3 numbers each, relative to the other body. `new_pos` and `new_vel` get the result.

### pair_semi_major_axis

`call rm_pair_semi_major_axis(mu_pair, dr, dv, axis, status)`

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

`mu_pair` is `G` times the sum of the two masses. `dr` and `dv` are the relative position and velocity. `axis` is one length.

### pair_eccentricity

`call rm_pair_eccentricity(mu_pair, dr, dv, ecc, status)`

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

The inputs are as for `rm_pair_semi_major_axis`. `ecc` is one number without unit.

### min_pair_period

`call rm_min_pair_period(mu, pos, vel, period, status)`

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

`period` is the shortest orbit period of a bound pair, in time units. With no bound pair the status is `rm_no_value`.

### moment_of_inertia

`call rm_moment_of_inertia(mu, pos, inertia, status)`

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

`inertia` is one number: the sum of `mu` times the squared distance from the balance point, in length⁵ per time².

### moment_of_inertia_rate

`call rm_moment_of_inertia_rate(mu, pos, vel, rate, status)`

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

`rate` is one number: how fast the moment of inertia changes, in length⁵ per time³.

### inertia_tensor

`call rm_inertia_tensor(mu, pos, tensor, status)`

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

`tensor` has the shape `(3, 3)` and is symmetric. Its trace is the moment of inertia.

## More close-encounter helpers

### linear_collision_time

`call rm_linear_collision_time(r1, v1, r2, v2, radius_sum, dt, present, time, status)`

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

`present` is `.true.` when the bodies touch within `dt`; then `time` is the time of the first touch. When `present` is `.false.`, `time` is 0. `radius_sum` is the sum of the two radii.

### merge_pair

`call rm_merge_pair(mu1, r1, v1, mu2, r2, v2, mu, r, v, status)`

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

`mu`, `r` and `v` are the joined mass times `G`, position and velocity.

### changeover_weight

`call rm_changeover_weight(r, r_crit, weight, status)`

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

`weight` is a number from 0 to 1.

### changeover_weight_derivative

`call rm_changeover_weight_derivative(r, r_crit, derivative, status)`

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

`derivative` is the slope of the weight, per length unit.

### mutual_hill_radius

`call rm_mutual_hill_radius(a1, a2, mu1, mu2, mu_central, radius, status)`

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

`radius` is one length.

## Faster forces

### accelerations_tiled_nhp07

`call rm_accelerations_tiled_nhp07(mu, pos, softening, tile, acc, status)`

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor.

`tile` is a whole number from 1 up. `acc` gets the pull on each body, in length per time².

### accelerations_tree_bh86

`call rm_accelerations_tree_bh86(mu, pos, softening, theta, acc, status)`

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error.

`theta` is from 0 up; 0 gives the exact sum. `acc` gets the pull on each body, in length per time². The tree cells are made and freed inside the call.

## Units

### henon_units_hm86

`call rm_henon_units_hm86(total_mass, virial_radius, g, units, status)`

**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.

`units` has 3 numbers: length, mass and time.

### to_henon_hm86

`call rm_to_henon_hm86(mu, pos, vel, units, status)`

**In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size.

`mu`, `pos` and `vel` change in place. `units` has 3 numbers: the old length, mass and time units.

### to_physical

`call rm_to_physical(length, mass, time, pos, vel, status)`

**In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds.

`pos` and `vel` change in place.

### from_physical

`call rm_from_physical(length, mass, time, pos, vel, status)`

**In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds.

`pos` and `vel` change in place.

## A second example: new functions with real output

This program calls five of the functions above. The lines after it are what it prints.

```fortran
program second
  use iso_c_binding, only: c_double
  use ricemath_nbody
  implicit none
  real(c_double) :: r, w, d, np(3), nv(3), u(3)
  integer :: s
  call rm_mutual_hill_radius(1.0d0, 1.1d0, 0.0003d0, 0.0002d0, 1.3d0, r, s)
  print '(a,i0,f10.6)', 'mutual_hill_radius ', s, r
  call rm_changeover_weight(0.5d0, 1.0d0, w, s)
  call rm_changeover_weight_derivative(0.5d0, 1.0d0, d, s)
  print '(a,i0,2f10.6)', 'changeover ', s, w, d
  call rm_kepler_drift(1.0d0, [1.0d0, 0.0d0, 0.0d0], [0.0d0, 1.0d0, 0.0d0], 1.0d0, np, nv, s)
  print '(a,i0,6f10.6)', 'kepler_drift ', s, np, nv
  call rm_henon_units_hm86(2.0d0, 3.0d0, 1.0d0, u, s)
  print '(a,i0,3f10.6)', 'henon_units ', s, u
  call rm_mutual_hill_radius(1.0d0, 1.1d0, 0.0003d0, 0.0002d0, 0.0d0, r, s)
  print '(a,i0,a,i0)', 'status ', s, ' kind ', rm_error_kind(s)
end program
```

```text
mutual_hill_radius 0  0.052945
changeover 0  0.396687  2.032211
kepler_drift 0  0.540302  0.841471  0.000000 -0.841471  0.540302  0.000000
henon_units 0  3.000000  2.000000  3.674235
status 1281 kind 1
```

A circular orbit of radius 1 around a body with `gm = 1` turns by one radian in one time unit, so `kepler_drift` gives `cos 1` and `sin 1`. A central mass of 0 is not allowed: the status holds the kind `rm_invalid_input` (1) and the number of the input that failed (5), as `1 + 256 * 5`.

## Small helpers

- `rm_version()`: the version of the library, as text.
- `rm_error_kind(status)`: the kind of a status, as a whole number.


## Release notes

### 0.1.1

- First Fortran module.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is optional. Plain calls do not change: same arguments, same result, same status.

The type `measured` holds a value and a standard deviation (`std_dev`; 0 is an exact input). The names `rm_hill_radius`, `rm_changeover_weight`, `rm_changeover_weight_derivative`, `rm_mutual_hill_radius` and `rm_henon_units_hm86` are generic names: with plain reals each is the plain procedure, with `measured` arguments it is the uncertain one (also callable as `..._u`). Give one `measured` for each input, in the order of the plain procedure. The optional last argument `corr` is the correlation matrix, n x n for n inputs (the identity when it is missing). `rm_henon_units_hm86` gives `out(3)`: length, mass and time, each with its own gradient.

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
! out%gradient has 5 entries; the entries after the last input are 0.
```

The value of the uncertain result has the same bits as the plain result. A std_dev that is negative, infinite or NaN gives a status of kind 6 (`rm_bad_std_dev`).

### How to read the note

`out%note` is 0 when there is nothing to report. A near_limit note means that an input is within 2 standard deviations of its limit: the result is complete and `status` is 0. `rm_note_text(out%note)` gives the text, for example `near_limit: input 2` (inputs are counted from 1). Read the note after every call.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### cross

`call rm_cross(a, b, out, status)` returns the cross product of two three-component vectors.
The output unit is the product of the input units. The call follows the C vector arithmetic without input range checks.

### scale

`call rm_scale(factor, a, out, status)` multiplies each of the three components by `factor`.
The output unit is the vector unit times the factor unit. The call follows the C vector arithmetic without input range checks.
