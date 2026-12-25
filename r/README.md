# ricemath-nbody for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

The source is in the [r folder](https://github.com/ricemath/ricemath-nbody/tree/main/r).

## What the library does

`ricemath-nbody` works out how bodies move when they pull on each other with gravity. You give it
the mass, position and velocity of each body. It tells you where they go next. The R package is
named `ricemathnbody`, because `nbody` belongs to another author on CRAN.

## How to install it

You need R, a C compiler and Rust. Get the source of the library. In its folder, run these two
commands:

```sh
cargo build --release -p ricemath-nbody-capi
R CMD INSTALL r
```

## One complete example

A light body moves on a circle around a heavy body. The program takes 1000 steps.

```r
library(ricemathnbody)
mu  <- c(1, 0.000001)
pos <- c(0, 0, 0,  1, 0, 0)
vel <- c(0, 0, 0,  0, 1, 0)
end <- nbody_leapfrog_kdk(mu, pos, vel, dt = 0.001, steps = 1000)
print(round(end$pos[4:6], 3))
print(round(nbody_closest_pair(end$pos)$distance, 3))
```

It prints the new position of the light body, then the distance between the two bodies:

```text
[1] 0.540 0.841 0.000
[1] 1
```

## How to read an error

A function that cannot give an answer raises an R error. R keeps running, and you can catch the
error.

```r
err <- tryCatch(nbody_energy(c(1, 1), c(0, 0, 0), c(0, 0, 0)), nbody_error = function(e) e)
print(conditionMessage(err))
```

The message names the function, the kind of error, a code and, when there is one, the reason. The
error object also holds `status` (the code), `kind` (the kind of error), `field` (the input that
is wrong) and `reason`. The kind `BadArguments` means that an input has the wrong size for R to
pass it on, such as a list of positions whose length is not a multiple of 3, or a step count that
is not a whole number from 0 up.

## Common inputs

- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. There is at least one body.
- `pos`: the positions, as one numeric vector `x1, y1, z1, x2, y2, z2`, and so on, in length units. You can also give a matrix with one row for each body and 3 columns.
- `vel`: the velocities, in the same layout, in length units per time unit.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. The default is 0. Two bodies at the same place need a value above 0.
- `dt`: the length of one time step, in time units. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

Use one set of units in each call. Results that are lists of bodies come back as one numeric
vector in the same layout.

## Forces and energy

### nbody_accelerations(mu, pos, softening = 0)

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Result:** The pull on each body, in length per time².

### nbody_energy(mu, pos, vel, softening = 0)

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Result:** One number: the total energy times `G`, in length⁵ per time⁴.

## Conserved quantities and the centre-of-mass frame

### nbody_momentum(mu, vel)

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Result:** Three numbers: the total momentum times `G`, in length⁴ per time³.

### nbody_angular_momentum(mu, pos, vel)

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Result:** Three numbers: the spin times `G`, in length⁵ per time³.

### nbody_center_of_mass(mu, pos, vel)

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Result:** A list: `pos`, the balance point, and `vel`, its velocity.

### nbody_to_center_of_mass_frame(mu, pos, vel)

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Result:** A list: the shifted `pos` and `vel`.

### nbody_moment_of_inertia(mu, pos)

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Result:** One number, in length⁵ per time².

### nbody_moment_of_inertia_rate(mu, pos, vel)

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Result:** One number, in length⁵ per time³.

### nbody_inertia_tensor(mu, pos)

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Result:** A 3 by 3 matrix, in length⁵ per time².

## Moving bodies forward in time

The functions of this group take `mu, pos, vel, dt, steps, softening = 0, acc = NULL`. You can
leave out `acc`. Each one returns a list with the new `pos` and `vel`, and the work list `acc`.

### nbody_leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

### nbody_leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

### nbody_leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

It also takes `pos_c = NULL` and `vel_c = NULL`, which hold the rounding loss. The result has them
too. Leave them out in the first call, then pass them to the next call.

### nbody_yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

### nbody_yoshida6

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

### nbody_triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

### nbody_triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

### nbody_suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

### nbody_suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

## Jacobi coordinates and orbit steps

### nbody_to_jacobi(mu, pos, vel)

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

The first value of `mu` is above 0.

**Result:** A list: the Jacobi `pos` and `vel`. Entry 1 is the balance point of the whole system.

### nbody_from_jacobi(mu, pos, vel)

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Result:** A list: `pos` and `vel` of the bodies.

### nbody_kepler_drift(gm, pos, vel, dt)

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Inputs:** `gm` is `G` times the sum of the two masses, above 0. `pos` and `vel` are three numbers each: one body relative to the other. `pos` is not all zero.

**Result:** A list: the new relative `pos` and `vel`.

### nbody_wisdom_holman(mu, pos, vel, dt, steps, acc = NULL, jpos = NULL, jvel = NULL)

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

The first value of `mu` is above 0. You can leave out the three work lists.

**Result:** A list: the new `pos` and `vel`, and the work lists `acc`, `jpos` and `jvel`.

## Close encounters

### nbody_closest_pair(pos)

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Result:** A list: the body numbers `i` and `j`, counted from 1, and their `distance` in length units. There are at least two bodies.

### nbody_linear_closest_approach(r1, v1, r2, v2, dt)

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Inputs:** positions `r1`, `r2` and velocities `v1`, `v2`, three numbers each. `dt` is the length of time to look at, at least 0.

**Result:** A list: the `time` of the closest pass and the `distance` then.

### nbody_linear_collision_time(r1, v1, r2, v2, radius_sum, dt)

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Inputs:** as above. `radius_sum` is the sum of the two radii, at least 0.

**Result:** The time of the first touch, or `NA` when they do not touch within `dt`.

### nbody_merge_pair(mu1, r1, v1, mu2, r2, v2)

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Inputs:** `mu1`, `mu2` are masses times `G`, at least 0, and one is above 0. Positions and velocities are three numbers each.

**Result:** A list: the joined `mu`, `pos` and `vel`.

### nbody_changeover_weight(r, r_crit)

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Inputs:** `r` is the distance between the bodies, at least 0. `r_crit` is the distance where the weight reaches 1, above 0.

**Result:** One number from 0 to 1.

### nbody_changeover_weight_derivative(r, r_crit)

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Result:** One number: the slope, per length unit.

### nbody_mutual_hill_radius(a1, a2, mu1, mu2, mu_central)

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Inputs:** orbit sizes `a1`, `a2` above 0, masses times `G` `mu1`, `mu2` at least 0, and `mu_central` above 0.

**Result:** One length.

## Time scales and orbit measures

### nbody_min_free_fall_time(mu, pos)

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Result:** One time.

### nbody_min_crossing_time(pos, vel)

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Result:** One time.

### nbody_hill_radius(a, e, mu_body, mu_central)

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Inputs:** orbit size `a` above 0, eccentricity `e` from 0 to below 1, `mu_body` at least 0, `mu_central` above 0.

**Result:** One length.

### nbody_virial_ratio(mu, pos, vel, softening = 0)

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Result:** One number without unit.

### nbody_pair_semi_major_axis(mu_pair, dr, dv)

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Inputs:** `mu_pair` is `G` times the sum of the two masses, above 0. `dr` and `dv` are the relative position and velocity, three numbers each.

**Result:** One length.

### nbody_pair_eccentricity(mu_pair, dr, dv)

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Inputs:** as for `nbody_pair_semi_major_axis`.

**Result:** One number without unit.

### nbody_min_pair_period(mu, pos, vel)

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Result:** One time.

## Small helpers

- `nbody_add(a, b)`, `nbody_sub(a, b)`, `nbody_cross(a, b)`: two vectors of three numbers give one vector of three numbers.
- `nbody_scale(s, a)`: the vector `a` times the number `s`.
- `nbody_dot(a, b)`: one number. `nbody_norm(a)`: the length of `a`.
- `nbody_kick(vel, acc, h)`: the velocities `vel + acc * h`. `nbody_drift(pos, vel, h)`: the positions `pos + vel * h`.
- `nbody_version()`: the version of the library, as text.

## Release notes

### 0.1.1

- First R package.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change. `nbody_hill_radius`, `nbody_mutual_hill_radius`,
`nbody_changeover_weight` and `nbody_changeover_weight_derivative` also accept objects of the S3
class `uncertain` (with the functions `nominal()` and `std_dev()` visible to the caller).

```r
nbody_hill_radius(1, 0.1, 1e-3, 1)                       # plain call
nbody_hill_radius(u(1, 0.01), u(0.1, 0.01), 1e-3, 1)     # uncertain call, u(value, std_dev)
```

An input within 2 standard deviations of a limit gives the result and a warning of class
`nbody_near_limit` that names the input.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Added functions: tiled and tree forces, Henon and physical units, hybrid steps

New in this release. Each calls the C library function of the same name (`rm_nbody_<name>`).
Units: `mu` in L^3/t^2, positions in L, velocities in L/t, `softening` in L, `theta` and `ratio` without unit.
Errors: invalid input (not finite, wrong length, `tile` below 1, negative `softening` or `theta`, unit sizes not above 0) is an error of the language; no value is returned and the inputs stay as they were.

| Function | Result |
|---|---|
| `accelerations_tiled_nhp07(mu, pos, softening, tile)` | accelerations in L/t^2, as `accelerations` (same result for any `tile`) |
| `accelerations_tree_bh86(mu, pos, softening, theta)` | accelerations in L/t^2; `theta` 0 gives the direct sum |
| `to_henon_hm86(mu, pos, vel)` | the unit sizes (length, mass, time) and `mu`, `pos`, `vel` in Henon units |
| `to_physical(length, mass, time, pos, vel)` | `pos` in L and `vel` in L/t |
| `from_physical(length, mass, time, pos, vel)` | `pos` and `vel` in system units |
| `hybrid_c99(mu, pos, vel, r_crit, dt, steps, substeps)` | `pos` and `vel` after `steps` steps |
| `hybrid_dll98(mu, pos, vel, r_crit, dt, steps, levels, substeps, ratio)` | `pos` and `vel` after `steps` steps |

Example: unit sizes length 2, mass 1, time 4; one body at position (1, 0, 0) with velocity (1, 0, 0). `to_physical` gives position x = 2 and velocity x = 0.5; `from_physical` of that gives back 1 and 1 (the doctests of `UnitSystem::to_physical` and `from_physical` in `src/units.rs` show these values).

In R the names are `nbody_<name>`; results with several values are a list (`pos`, `vel`; `units` for `to_henon_hm86`), and an error is an R error. `nbody_henon_units_hm86(total_mass, virial_radius, g = 1)` gives `list(length, mass, time)`.

