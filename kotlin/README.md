# Kotlin binding for ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

Call the gravitational N-body library from Kotlin.
The package is a thin layer over the [Java package](../java/README.md): the Kotlin functions call the Java methods, and the Java methods call the C library.
Kotlin adds named arguments, default values and results with field names. It does no calculation.
It runs on the desktop and server JVM, with Java 22 or later. It does not run on Android.

## Install

There is no package on a registry yet. Build it from the source folder. Use a copy of the repository.
You need `cargo`, `javac` and `kotlinc` (the Kotlin compiler), and Java 22 or later.
From the root of the repository, build the C library, the Java classes and the Kotlin classes:

```sh
cargo build --release -p ricemath-nbody-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/nbody/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/nbody/kotlin/*.kt
```

Put `target/kotlin/classes`, `target/kotlin/java` and the file `kotlin-stdlib.jar` of your Kotlin
installation on the class path. Set the system property `ricemath.nbody.lib` to the full path of the C library file,
for example `-Dricemath.nbody.lib=<path of the copy>/target/release/libricemath_nbody_capi.so` on Linux.
You can set the environment variable `RICEMATH_NBODY_LIB` instead. Run Java with `--enable-native-access=ALL-UNNAMED`.
The package is `com.ricemath.nbody.kotlin`. Each function is a top-level function of that package.

## Example

The program below makes a system of two bodies, computes the pull and the energy, moves the bodies
100 steps with `leapfrogKdk`, and reads one result with a standard deviation. It ends with a call that fails.

```kotlin
import com.ricemath.nbody.kotlin.Measured
import com.ricemath.nbody.kotlin.NBodyException
import com.ricemath.nbody.kotlin.accelerations
import com.ricemath.nbody.kotlin.energy
import com.ricemath.nbody.kotlin.hillRadius
import com.ricemath.nbody.kotlin.leapfrogKdk
import java.util.Locale

fun show(label: String, value: Double) =
    println(label + " " + String.format(Locale.ROOT, "%.6f", value))

fun main() {
    // Two bodies: a heavy body at rest and a light body on a circular orbit of radius 1.
    val mu = doubleArrayOf(1.0, 0.001)
    val pos = doubleArrayOf(0.0, 0.0, 0.0, 1.0, 0.0, 0.0)
    val vel = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 1.0, 0.0)

    val acc = accelerations(mu = mu, pos = pos)
    show("pull on body 1:", acc[3])
    show("energy before:", energy(mu, pos, vel))

    leapfrogKdk(mu, pos, vel, dt = 0.01, steps = 100)
    show("x of body 1 after 100 steps:", pos[3])
    show("energy after:", energy(mu, pos, vel))

    val radius = hillRadius(Measured(1.0, 0.01), Measured.exact(0.1), Measured.exact(0.001), Measured.exact(1.0))
    show("Hill radius:", radius.value)
    show("standard deviation:", radius.stdDev)
    println("notes: " + radius.warnings)

    try {
        accelerations(mu = doubleArrayOf(1.0, -1.0), pos = pos)
    } catch (e: NBodyException) {
        println("error: " + e.kind() + " in " + e.field())
    }
}
```

Output:

```text
pull on body 1: -1.000000
energy before: -0.000500
x of body 1 after 100 steps: 0.540246
energy after: -0.000500
Hill radius: 0.062403
standard deviation: 0.000624
notes: []
error: INVALID_INPUT in mu
```

Arrays are flat: positions, velocities and accelerations hold x, y, z for each body.
`mu` holds `G * mass` for each body. Use one set of units for length `L`, mass `M` and time `t`:
positions and softening are `L`, velocities are `L/t`, accelerations are `L/t²`, and `mu` is `L³/t²`.
Use `FloatArray` and `Float` for single precision, or `DoubleArray` and `Double` for double precision.
Integrators and frame changes change `pos` and `vel` in place. Other functions return their result.
A result with more than one number is a class with field names, for example `ClosestPair(first, second, distance)`
or `HenonUnits(length, mass, time)`.

## How to read an error

A failed call throws `NBodyException`. These calls give the detail:

- `kind()` is an `ErrorKind`. `INVALID_INPUT` means an input is not valid. `NO_VALUE` means the computation has no finite result.
  `BAD_STD_DEV` means a standard deviation is negative, infinite or not a number. `BAD_CORRELATION` means the correlation matrix is not valid.
  `LIBRARY_NOT_FOUND` means the C library did not load.
- `field()` is the name of the input that is not valid, for example `mu`.
- `reason()` is a short text. `expected()`, `found()` and `index()` give the limit, the value and the place, when they apply.

A list with the wrong length is refused before the call. An integrator that fails has already copied the changed arrays back.

## How to read a result with a standard deviation

Give a `Measured(value, stdDev)` for each input. `Measured.exact(x)` is an input with a standard deviation of 0.
The call returns an `UncertainValue` with these fields:

- `value`: the value. It has the same bits as the call with plain numbers.
- `stdDev`: the standard deviation of the result.
- `gradient`: the change of the result for a change of each input, in the order of the inputs.
- `warnings`: the notes. A note `near_limit` names an input that is within 2 standard deviations of the edge of its valid range. The list is empty when there is no note.
- `available` and `reason`: when `available` is `false`, the formula has a jump near the nominal point. `value` and `stdDev` are not a number, and `reason` says why.

The `...Propagate` functions take arrays of values and standard deviations, and an optional correlation matrix (`corr`, with the default `null` for no correlation).

## Functions

The table has one line for each function. A line with `Double, Float` has a form for each precision: the
`Float` form takes `FloatArray` and `Float`. A line with `Measured` has a form with a standard deviation
for each input and an `UncertainValue` result. The units are length `L`, mass `M` and time `t`.
See the [function guide](../docs/pages/functions.md) for the mathematical definitions and limits.

<!-- generated:functions begin -->
| Function | Inputs, with units | Result | Forms |
| --- | --- | --- | --- |
| `version` | none | A value of type String | Double |
| `accelerations` | `mu` (L³/t²), `pos` (L), `softening` (L) | The pull on each body, written into `acc`, in length per time² | Double, Float |
| `energy` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L) | One number: the total energy times `G`, in length⁵ per time⁴ | Double, Float |
| `momentum` | `mu` (L³/t²), `vel` (L/t) | Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³ | Double, Float |
| `angularMomentum` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³ | Double, Float |
| `centerOfMass` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | Two triples: the balance point, then its velocity | Double, Float |
| `toCenterOfMassFrame` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | Nothing is returned | Double, Float |
| `minFreeFallTime` | `mu` (L³/t²), `pos` (L) | One time | Double, Float |
| `minCrossingTime` | `pos` (L), `vel` (L/t) | One time | Double, Float |
| `hillRadius` | `a` (L), `e`, `muBody`, `muCentral` | One length | Double, Float, Measured |
| `virialRatio` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L) | One number without unit | Double, Float |
| `leapfrogKdk` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `leapfrogDkd` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `yoshida4` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `yoshida6` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `tripleJump6` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `tripleJump8` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `toJacobi` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | Nothing is returned | Double, Float |
| `fromJacobi` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | Nothing is returned | Double, Float |
| `closestPair` | `pos` (L) | The two body numbers `(i, j)` with `i` below `j`, and their distance | Double, Float |
| `linearClosestApproach` | `r1`, `v1`, `r2`, `v2`, `dt` (t) | Two numbers: the time of the closest pass, and the distance then | Double, Float |
| `add` | `a` (L), `b` | One vector of three numbers, `a + b` | Double, Float |
| `sub` | `a` (L), `b` | A value of type DoubleArray | Double, Float |
| `scale` | `s`, `a` (L) | A value of type DoubleArray | Double, Float |
| `dot` | `a` (L), `b` | One number, `a.x b.x + a.y b.y + a.z b.z` | Double, Float |
| `cross` | `a` (L), `b` | A value of type DoubleArray | Double, Float |
| `norm` | `a` (L) | One number, the length of `a`, never below 0 | Double, Float |
| `kick` | `vel` (L/t), `acc`, `h` (t) | `vel` holds `vel + h acc` for each body | Double, Float |
| `drift` | `pos` (L), `vel` (L/t), `h` (t) | `pos` holds `pos + h vel` for each body | Double, Float |
| `changeoverWeight` | `r` (L), `rCrit` (L) | One number from 0 to 1 | Double, Float, Measured |
| `changeoverWeightDerivative` | `r` (L), `rCrit` (L) | One number: the slope, per length unit | Double, Float, Measured |
| `mutualHillRadius` | `a1`, `a2`, `mu1`, `mu2`, `muCentral` | One length | Double, Float, Measured |
| `linearCollisionTime` | `r1`, `v1`, `r2`, `v2`, `radiusSum`, `dt` (t) | The time of the first touch, or no value (`None`) when they do not touch within `dt` | Double, Float |
| `mergePair` | `mu1`, `r1`, `v1`, `mu2`, `r2`, `v2` | Three values: the joined mass times `G`, the new position and the new velocity | Double, Float |
| `suzuki4` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `suzuki6` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `momentOfInertia` | `mu` (L³/t²), `pos` (L) | One number, in length⁵ per time² | Double, Float |
| `momentOfInertiaRate` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | One number, in length⁵ per time³ | Double, Float |
| `inertiaTensor` | `mu` (L³/t²), `pos` (L) | A 3 by 3 table, in length⁵ per time² | Double, Float |
| `pairSemiMajorAxis` | `muPair`, `dr`, `dv` | One length | Double, Float |
| `pairEccentricity` | `muPair`, `dr`, `dv` | One number without unit | Double, Float |
| `minPairPeriod` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | One time | Double, Float |
| `keplerDrift` | `gm` (L³/t²), `pos` (L), `vel` (L/t), `dt` (t) | Two triples: the new relative position and the new relative velocity | Double, Float |
| `wisdomHolman` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `leapfrogKdkCompensated` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `posC`, `velC`, `softening` (L), `dt` (t), `steps` | Nothing is returned | Double, Float |
| `errorKind` | `code` | A value of type Int | Double |
| `errorKindName` | `code` | A value of type String | Double |
| `treeNodeSize` | none | A value of type Long | Double |
| `treeNodeAlign` | none | A value of type Long | Double |
| `accelerationsTiledNhp07` | `mu` (L³/t²), `pos` (L), `softening` (L), `tile` | The pull on each body, in length per time² | Double, Float |
| `accelerationsTreeBh86` | `mu` (L³/t²), `pos` (L), `softening` (L), `theta` | The pull on each body, in length per time² | Double, Float |
| `henonUnitsHm86` | `totalMass`, `virialRadius`, `g` | Three numbers: the length unit, the mass unit and the time unit | Double, Float, Measured |
| `toHenonHm86` | `mu` (L³/t²), `pos` (L), `vel` (L/t) | The scaled state, and three numbers: the old length unit, the old mass unit and the old time unit | Double, Float |
| `fromPhysical` | `length` (L), `mass` (M), `time` (t), `pos` (L), `vel` (L/t) | `pos` over `length`, and `vel` over `length / time` | Double, Float |
| `toPhysical` | `length` (L), `mass` (M), `time` (t), `pos` (L), `vel` (L/t) | `pos` times `length`, and `vel` times `length / time` | Double, Float |
| `hybridC99` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `rCrit` (L), `dt` (t), `steps`, `substeps` | `pos` and `vel` hold the state after `steps` steps | Double, Float |
| `hybridDll98` | `mu` (L³/t²), `pos` (L), `vel` (L/t), `rCrit` (L), `dt` (t), `steps`, `substeps`, `levels`, `ratio` | `pos` and `vel` hold the state after `steps` steps | Double, Float |
| `treeNodeSizeF32` | none | A value of type Long | Double |
| `treeNodeAlignF32` | none | A value of type Long | Double |
| `hillRadiusPropagate` | `values`, `stdDevs`, `corr` | A value of type UncertainValue | Double |
| `changeoverWeightPropagate` | `values`, `stdDevs`, `corr` | A value of type UncertainValue | Double |
| `changeoverWeightDerivativePropagate` | `values`, `stdDevs`, `corr` | A value of type UncertainValue | Double |
| `mutualHillRadiusPropagate` | `values`, `stdDevs`, `corr` | A value of type UncertainValue | Double |
| `henonUnitsHm86Propagate` | `values`, `stdDevs`, `corr` | A value of type UnitSystemValue | Double |

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Call:** `fun accelerations(mu: DoubleArray, pos: DoubleArray, softening: Double = 0.0): DoubleArray`

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Call:** `fun energy(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0): Double`

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Call:** `fun momentum(mu: DoubleArray, vel: DoubleArray): DoubleArray`

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Call:** `fun angularMomentum(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): DoubleArray`

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Call:** `fun centerOfMass(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): CenterOfMass`

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Call:** `fun toCenterOfMassFrame(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): Unit`

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Call:** `fun minFreeFallTime(mu: DoubleArray, pos: DoubleArray): Double`

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Call:** `fun minCrossingTime(pos: DoubleArray, vel: DoubleArray): Double`

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Call:** `fun hillRadius(a: Double, e: Double, muBody: Double, muCentral: Double): Double`

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Call:** `fun virialRatio(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0): Double`

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Call:** `fun leapfrogKdk(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Call:** `fun leapfrogDkd(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Call:** `fun yoshida4(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### yoshida6

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

**Call:** `fun yoshida6(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Call:** `fun tripleJump6(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Call:** `fun tripleJump8(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Call:** `fun toJacobi(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): JacobiResult`

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Call:** `fun fromJacobi(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): JacobiResult`

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Call:** `fun closestPair(pos: DoubleArray): ClosestPair`

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Call:** `fun linearClosestApproach(r1: DoubleArray, v1: DoubleArray, r2: DoubleArray, v2: DoubleArray, dt: Double): ClosestApproach`

### add

**In plain words:** Adds two vectors of three numbers. You need it for your own step code, when you want the same rounding as the library.

**Call:** `fun add(a: DoubleArray, b: DoubleArray): DoubleArray`

### dot

**In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another.

**Call:** `fun dot(a: DoubleArray, b: DoubleArray): Double`

### norm

**In plain words:** Gives the length of a vector. You need it for a distance or a speed.

**Call:** `fun norm(a: DoubleArray): Double`

### kick

**In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method.

**Call:** `fun kick(vel: DoubleArray, acc: DoubleArray, h: Double): Unit`

### drift

**In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method.

**Call:** `fun drift(pos: DoubleArray, vel: DoubleArray, h: Double): Unit`

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Call:** `fun changeoverWeight(r: Double, rCrit: Double): Double`

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Call:** `fun changeoverWeightDerivative(r: Double, rCrit: Double): Double`

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Call:** `fun mutualHillRadius(a1: Double, a2: Double, mu1: Double, mu2: Double, muCentral: Double): Double`

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Call:** `fun linearCollisionTime(r1: DoubleArray, v1: DoubleArray, r2: DoubleArray, v2: DoubleArray, radiusSum: Double, dt: Double): CollisionTime`

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Call:** `fun mergePair(mu1: Double, r1: DoubleArray, v1: DoubleArray, mu2: Double, r2: DoubleArray, v2: DoubleArray): DoubleArray`

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Call:** `fun suzuki4(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Call:** `fun suzuki6(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Call:** `fun momentOfInertia(mu: DoubleArray, pos: DoubleArray): Double`

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Call:** `fun momentOfInertiaRate(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): Double`

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Call:** `fun inertiaTensor(mu: DoubleArray, pos: DoubleArray): DoubleArray`

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Call:** `fun pairSemiMajorAxis(muPair: Double, dr: DoubleArray, dv: DoubleArray): Double`

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Call:** `fun pairEccentricity(muPair: Double, dr: DoubleArray, dv: DoubleArray): Double`

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Call:** `fun minPairPeriod(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): Double`

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Call:** `fun keplerDrift(gm: Double, pos: DoubleArray, vel: DoubleArray, dt: Double): DoubleArray`

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Call:** `fun wisdomHolman(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, dt: Double, steps: Long): Unit`

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Call:** `fun leapfrogKdkCompensated(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, posC: DoubleArray, velC: DoubleArray, softening: Double = 0.0, dt: Double, steps: Long): Unit`

### accelerations_tiled_nhp07

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor.

**Call:** `fun accelerationsTiledNhp07(mu: DoubleArray, pos: DoubleArray, softening: Double = 0.0, tile: Long): DoubleArray`

### accelerations_tree_bh86

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error.

**Call:** `fun accelerationsTreeBh86(mu: DoubleArray, pos: DoubleArray, softening: Double = 0.0, theta: Double): DoubleArray`

### henon_units_hm86

**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.

**Call:** `fun henonUnitsHm86(totalMass: Double, virialRadius: Double, g: Double): HenonUnits`

### to_henon_hm86

**In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size.

**Call:** `fun toHenonHm86(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray): HenonUnits`

### from_physical

**In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds.

**Call:** `fun fromPhysical(length: Double, mass: Double, time: Double, pos: DoubleArray, vel: DoubleArray): Unit`

### to_physical

**In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds.

**Call:** `fun toPhysical(length: Double, mass: Double, time: Double, pos: DoubleArray, vel: DoubleArray): Unit`

### hybrid_c99

**In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings.

**Call:** `fun hybridC99(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, rCrit: DoubleArray, dt: Double, steps: Long, substeps: Long): Unit`

### hybrid_dll98

**In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth.

**Call:** `fun hybridDll98(mu: DoubleArray, pos: DoubleArray, vel: DoubleArray, rCrit: DoubleArray, dt: Double, steps: Long, substeps: Long, levels: Int, ratio: Double): Unit`
<!-- generated:functions end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
