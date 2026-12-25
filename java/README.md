# Java binding for ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

Call the gravitational N-body library from Java through the Foreign Function and Memory API.
It needs JDK 22 or newer on a supported 64-bit system. The jar includes the C shared library. There is no Java runtime dependency.
The methods use the same native computations as the Rust and C APIs.

## Install

Until then, build it from the source. Use a copy of the repository. From its root, build the C library, compile the classes and make a jar:

```sh
cargo build --release -p ricemath-nbody-capi
mkdir -p target/java
javac --release 22 -d target/java java/src/main/java/com/ricemath/nbody/*.java
jar --create --file target/ricemath-nbody.jar -C target/java .
```

Put the jar on the class path. Set the system property `ricemath.nbody.lib` to the full path of the C library file, for example `-Dricemath.nbody.lib=<path of the copy>/target/release/libricemath_nbody_capi.so` on Linux. You can set the environment variable `RICEMATH_NBODY_LIB` instead. Run with `--enable-native-access=ALL-UNNAMED`.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-nbody</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin DSL):

```kotlin
implementation("com.ricemath:ricemath-nbody:0.1.2")
```

The single jar contains Linux x86_64 and aarch64 (glibc), macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not bundled. No separate C library installation is needed.
Run with `--enable-native-access=ALL-UNNAMED`. The loader extracts
`native/<os>-<arch>/<library>` into a private temporary directory and removes it at process exit.
For an absent platform, the error names the platform and the `ricemath.nbody.lib` override property.

## Build and run

From the repository root, build the native library and Java classes:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-nbody-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/nbody/*.java tests/java/*.java
java --enable-native-access=ALL-UNNAMED -Dricemath.nbody.lib="$PWD/target/release/libricemath_nbody_capi.so" -cp target/java com.ricemath.nbody.NBodyTest
```

On macOS use `libricemath_nbody_capi.dylib`; on Windows use `ricemath_nbody_capi.dll`.
Set `ricemath.nbody.lib` to the absolute library path, or set `RICEMATH_NBODY_LIB`.
The property takes precedence. Without either setting, the loader reads the matching `native/<os>-<arch>/` library from the jar. Native access must be enabled with `--enable-native-access=ALL-UNNAMED`.

## Use the API

```java
import com.ricemath.nbody.NBody;

double[] mu = {1.0, 0.001};
double[] pos = {0, 0, 0, 1, 0, 0};
double[] vel = {0, 0, 0, 0, 1, 0};
double[] acc = NBody.accelerations(mu, pos, 0.0);
NBody.leapfrogKdk(mu, pos, vel, 0.0, 0.01, 10);
```

Arrays are flat: positions, velocities and accelerations hold x, y, z for each body.
`mu` holds `G * mass` for each body. Use consistent length `L`, mass `M` and time `t` units:
positions and softening are `L`, velocities are `L/t`, accelerations are `L/t^2`,
and `mu` is `L^3/t^2`. Energy and momentum are multiplied by `G`.
Use `float[]` and `float` arguments for single precision, or `double[]` and `double` for double precision.
Counts use `long`; integration step counts must be in `0..4294967295`.

C names map to camel case: `rm_nbody_accelerations_tiled_nhp07_f32` is the float overload of
`NBody.accelerationsTiledNhp07`. Only the no-argument tree layout methods use a `F32` suffix.
`version`, `errorKind` and `errorKindName` expose the corresponding C helpers.

Functions that compute values return them. Integrators change `pos` and `vel` in place;
frame changes and unit conversions also change their input arrays. The Henon transform changes `mu`
and returns unit sizes in `[length, mass, time]` order. Coordinate transforms return records with
`position()` and `velocity()` arrays. The closest-pair, closest-approach and collision methods return
records with their named fields. Acceleration, integrator and tree workspaces are private to each call.
Do not share arrays across simultaneous writes.

Errors throw `NBodyException`. Its `kind()`, `argument()`, `field()`, `reason()`, `expected()`, `found()`
and `index()` accessors carry the native detail, with `expectedValue()` and `foundValue()` for numeric
limits. `INVALID_INPUT` names an invalid field; `NO_VALUE` means the computation has no finite result.
`LIBRARY_NOT_FOUND` names a loader failure. Incorrect flat-array lengths are rejected before a call.
Changed arrays are copied back before a native error is thrown, as in the C API.

## Functions

The descriptions below use the C spelling. The Java method uses camel case and precision overloads.
See the [C page](../docs/c-api.md) for argument order and the [function guide](../docs/pages/functions.md)
for the mathematical definitions and limits.

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

### yoshida6

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

### add

**In plain words:** Adds two vectors of three numbers. You need it for your own step code, when you want the same rounding as the library.

**Call:** `public static double[] add(double[] a, double[] b)`. It returns a new array of 3 numbers.

**Inputs:**
- `a`, `b`: two vectors of three numbers.

**Result:** One vector of three numbers, `a + b`.

**Errors:** It does not check its input. A value that is not finite gives a result that is not finite. The method throws `NBodyException`.

### dot

**In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another.

**Call:** `public static double dot(double[] a, double[] b)`.

**Inputs:**
- `a`, `b`: two vectors of three numbers.

**Result:** One number, `a.x b.x + a.y b.y + a.z b.z`.

**Errors:** It does not check its input. A value that is not finite gives a result that is not finite. The method throws `NBodyException`.

### norm

**In plain words:** Gives the length of a vector. You need it for a distance or a speed.

**Call:** `public static double norm(double[] a)`.

**Inputs:**
- `a`: a vector of three numbers.

**Result:** One number, the length of `a`, never below 0.

**Errors:** It does not check its input. A value that is not finite gives a result that is not finite. The method throws `NBodyException`.

### kick

**In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method.

**Call:** `public static void kick(double[] vel, double[] acc, double h)`. `vel` is changed in place.

**Inputs:**
- `vel`: the velocity of each body, changed in place, in length per time.
- `acc`: the pull on each body, in length per time². The list is as long as `vel`.
- `h`: the time, in time units. It may be negative.

**Result:** `vel` holds `vel + h acc` for each body.

**Errors:** It does not check its input. A value that is not finite gives a value that is not finite. Only the first bodies of the shorter list are used. The method throws `NBodyException`.

### drift

**In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method.

**Call:** `public static void drift(double[] pos, double[] vel, double h)`. `pos` is changed in place.

**Inputs:**
- `pos`: the position of each body, changed in place, in length units.
- `vel`: the velocity of each body, in length per time. The list is as long as `pos`.
- `h`: the time, in time units. It may be negative.

**Result:** `pos` holds `pos + h vel` for each body.

**Errors:** It does not check its input. A value that is not finite gives a value that is not finite. Only the first bodies of the shorter list are used. The method throws `NBodyException`.

### accelerations_tiled_nhp07

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor.

**Call:** `public static double[] accelerationsTiledNhp07(double[] mu, double[] pos, double softening, long tile)`. It returns the pull on each body, 3 values for each body.

**Inputs:**
- `mu`: the mass of each body times `G`. Each is finite and at least 0.
- `pos`: the position of each body.
- `softening`: a length, finite and at least 0.
- `tile`: the number of bodies in one block. It is at least 1.
- `acc`: the result, one triple for each body.

**Result:** The pull on each body, in length per time². It agrees with [accelerations](#accelerations) to the rounding of the sums.

**Errors:** A list has the wrong length. A value is not finite. `mu` or `softening` is negative. `tile` is 0. Two bodies sit at the same place and `softening` is 0. The method throws `NBodyException`.

### accelerations_tree_bh86

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error.

**Call:** `public static double[] accelerationsTreeBh86(double[] mu, double[] pos, double softening, double theta)`. It returns the pull on each body, 3 values for each body.

**Inputs:**
- `mu`: the mass of each body times `G`. Each is finite and at least 0.
- `pos`: the position of each body.
- `softening`: a length, finite and at least 0.
- `theta`: the opening angle. It is finite and at least 0. With 0 no lump is used and the result is the exact sum.
- `acc`: the result, one triple for each body.

**Result:** The pull on each body, in length per time².

**Errors:** A list has the wrong length. A value is not finite. `mu` or `softening` is negative. `theta` is not finite or is negative. Two bodies sit at the same place and `softening` is 0. The method throws `NBodyException`.

### hybrid_c99

**In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings.

**Call:** `public static void hybridC99(double[] mu, double[] pos, double[] vel, double[] rCrit, double dt, long steps, long substeps)`. `pos` and `vel` are changed in place.

**Inputs:**
- `mu`: the mass of each body times `G`. Body 1 is the central body and is above 0.
- `pos`, `vel`: the state of each body, changed in place.
- `r_crit`: one radius for each body: a pair that comes closer than this is treated with fine steps. A few Hill radii is usual.
- `dt`: the step, in time units. It may be negative.
- `steps`: the number of steps, from 0 up.
- `substeps`: the number of fine steps for a close pair, from 1 to 65535.

**Result:** `pos` and `vel` hold the state after `steps` steps.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or the central mass is not above 0. `r_crit` is not above 0. `substeps` is out of range. A Kepler step does not converge. The method throws `NBodyException`.

### hybrid_dll98

**In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth.

**Call:** `public static void hybridDll98(double[] mu, double[] pos, double[] vel, double[] rCrit, double dt, long steps, long substeps, int levels, double ratio)`. `pos` and `vel` are changed in place.

**Inputs:**
- `mu`, `pos`, `vel`, `r_crit`, `dt`, `steps`: as for [hybrid_c99](#hybrid_c99).
- `levels`: the number of shells, from 0 to 8.
- `substeps`: the number of finer steps in each level, at least 1.
- `ratio`: the ratio of the radii of two shells, above 0 and below 1.

**Result:** `pos` and `vel` hold the state after `steps` steps.

**Errors:** The same as for [hybrid_c99](#hybrid_c99). Also `levels` above 8, `substeps` below 1, or `ratio` outside the range. The method throws `NBodyException`.

### henon_units_hm86

**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.

**Call:** `public static double[] henonUnitsHm86(double totalMass, double virialRadius, double g)`. It returns `[length, mass, time]`.

**Inputs:**
- `total_mass`: the total mass. It is finite and above 0.
- `virial_radius`: the length of one length unit. It is finite and above 0.
- `g`: the gravity constant in your units. It is finite and above 0.

**Result:** Three numbers: the length unit, the mass unit and the time unit. The time is `sqrt(length³ / (g mass))`.

**Errors:** A value is not finite or is not above 0, or the time is not finite. The method throws `NBodyException`.

### to_henon_hm86

**In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size.

**Call:** `public static double[] toHenonHm86(double[] mu, double[] pos, double[] vel)`. The three arrays are changed in place. It returns the old unit sizes `[length, mass, time]`.

**Inputs:**
- `mu`, `pos`, `vel`: the system, changed in place. The total of `mu` is above 0 and the system is bound (its energy is below 0).

**Result:** The scaled state, and three numbers: the old length unit, the old mass unit and the old time unit.

**Errors:** A value is not finite, `mu` has a negative value or its total is 0, two bodies sit at the same place, or the energy is not below 0. The method throws `NBodyException`.

### to_physical

**In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds.

**Call:** `public static void toPhysical(double length, double mass, double time, double[] pos, double[] vel)`. `pos` and `vel` are changed in place.

**Inputs:**
- `length`, `mass`, `time`: the sizes of the base units. Each is finite and above 0.
- `pos`, `vel`: the state, changed in place.

**Result:** `pos` times `length`, and `vel` times `length / time`.

**Errors:** A size is not finite or is not above 0, or a result is not finite. The method throws `NBodyException`.

### from_physical

**In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds.

**Call:** `public static void fromPhysical(double length, double mass, double time, double[] pos, double[] vel)`. `pos` and `vel` are changed in place.

**Inputs:**
- `length`, `mass`, `time`: the sizes of the base units. Each is finite and above 0.
- `pos`, `vel`: the state, changed in place.

**Result:** `pos` over `length`, and `vel` over `length / time`.

**Errors:** A size is not finite or is not above 0, or a result is not finite. The method throws `NBodyException`.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change: same signatures, same results, no new argument. If you want an uncertainty,
give one `Measured(value, stdDev)` for each input, in the order of the plain method.

```java
double plain = NBody.hillRadius(1.0, 0.1, 1e-3, 1.0);
Uncertain u = NBody.hillRadius(new Measured(1.0, 0.01), Measured.exact(0.1),
    new Measured(1e-3, 1e-5), Measured.exact(1.0));
System.out.println(u.value() + " +/- " + u.stdDev()); // value has the bits of the plain call
```

The same names work for `hillRadius`, `changeoverWeight`, `changeoverWeightDerivative`,
`mutualHillRadius` and `henonUnitsHm86` (which gives a `UnitSystemUncertain`). The ending `Propagate`
takes arrays and an optional correlation matrix. `u.warnings()` holds a near_limit warning when an input
is within 2 standard deviations of its limit; `u.isAvailable()` is false for an output that jumps, and
reading it throws `NBodyException` with the reason. A bad `stdDev` throws an exception of kind `BAD_STD_DEV`.

## Release notes

The Java binding covers all C functions, including tiled and tree forces, hybrid integrators and Henon units.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The Java gate compiles every source with `--release 22 -Xlint:all -Werror`, builds a jar with the
local native library, and runs `NBodyTest` and `UncertainTest` from that jar with no library override. It also checks
missing-platform errors, extraction cleanup, Maven metadata and the Cargo version.
The tests compare every exported function in the C headers with reflected Java signatures, replay
independent O/X fixtures without changing their bounds, and check tree, unit and hybrid reference data.
A negative compilation test executes the exact Java gate block with an invalid source file.

Binding specification: the native C functions define the mathematical operations and validation order.
Every numeric overload calls its corresponding C symbol, with `float` selecting `_f32`.
Tree node size and alignment are queried from the library before allocating a confined workspace;
65 cells per body bound the tree depth. Henon methods return `[length, mass, time]`.
`hybridC99` uses uint32 steps and substeps. `hybridDll98` uses uint32 steps, uint8 substeps,
levels from 0 to 8, and ratio in (0, 1). Unit sizes must be finite and positive.
Tiled forces require positive tile size. Tree opening angle must be finite and nonnegative.
All formulas and citations remain those of the core specifications and module documentation.

