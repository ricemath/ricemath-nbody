# Swift binding for ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

Call the gravitational N-body library from Swift 6 on Linux. The package wraps the C library
`ricemath-nbody-capi`. It has no other dependency. The functions use the same native code as the Rust and C APIs.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not on a package index. Use it as a path dependency, as the next section shows.

## Install

You need Swift 6 or newer and the Rust tool `cargo`. Use a copy of the repository.
From its root, build the C library:

```sh
cargo build --release -p ricemath-nbody-capi
```

This makes `target/release/libricemath_nbody_capi.so`. Then use the `swift/` folder as a path dependency.
In the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "<path of the copy>/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathNbody", package: "swift"),
    ]),
]
```

Give the linker the folder of the C library when you build, and when you run:

```sh
swift build -Xlinker -L -Xlinker <path of the copy>/target/release \
    -Xlinker -rpath -Xlinker <path of the copy>/target/release
```

To test the package, run `bash swift/gate.sh` from the root of the repository. It builds the C library,
runs the tests and runs the example of this page.

## Example

This program is `swift/Sources/RiceMathNbodyExample/main.swift`. Two bodies are in the list: a heavy body and a light body.
The program reads the pull on the light body, moves the system 100 steps and checks the energy.

```swift
import RiceMathNbody

let mu: [Double] = [1.0, 0.001]
var pos: [Double] = [0, 0, 0, 1, 0, 0]
var vel: [Double] = [0, 0, 0, 0, 1, 0]
do {
    let acc = try accelerations(mu: mu, pos: pos, softening: 0.0)
    print("acceleration of body 1: \(acc[3]) \(acc[4]) \(acc[5])")
    let before = try energy(mu: mu, pos: pos, vel: vel, softening: 0.0)
    try leapfrogKdk(mu: mu, pos: &pos, vel: &vel, softening: 0.0, dt: 0.01, steps: 100)
    let after = try energy(mu: mu, pos: pos, vel: vel, softening: 0.0)
    print("energy before: \(before)")
    print("energy change is small: \(abs(after - before) < 1e-6)")
} catch let error as NBodyError {
    print("error: \(error.kind) \(error.field)")
}
```

The output is:

```text
acceleration of body 1: -1.0 0.0 0.0
energy before: -0.0005
energy change is small: true
```

## Use the API

Arrays are flat: positions, velocities and accelerations hold x, y, z for each body.
`mu` holds `G * mass` for each body. Use one set of units: length `L`, mass `M` and time `t`.
Positions and softening are `L`, velocities are `L/t`, accelerations are `L/t^2`, and `mu` is `L^3/t^2`.

Each function has a `Double` form and a `Float` form. Write the type of a number when the compiler cannot know it:
`hillRadius(a: Double(1), e: 0.1, muBody: 1e-3, muCentral: 1)`.
The names are the C names in camel case: `rm_nbody_accelerations_tiled_nhp07` is `accelerationsTiledNhp07`.
Counts such as `steps` and `tile` are `Int`. A step count must be in `0...4294967295`.

A function that computes a value returns it. The integrators change `pos` and `vel` in place
(`inout`). The frame changes and the unit conversions also change their arrays.
The Henon transform changes `mu`, `pos` and `vel` and returns the unit sizes.
Work arrays belong to each call, so you do not give them.
Results with more than one part are small `Sendable` structs, for example `CenterOfMass` with `position` and `velocity`.
Different threads can call the functions at the same time when they use different arrays.

### How to read an error

A function that fails throws `NBodyError`. Its `kind` is a `NBodyErrorKind`:
`invalidInput` (an input breaks a rule), `noValue` (the result does not exist),
`nullPointer`, `panic`, `unknownError`, and for the calls with a standard deviation `badStdDev`,
`badCorrelation` and `unavailable`. `field` names the input that failed, and `reason` says why.
`expected`, `found`, `index`, `expectedValue` and `foundValue` hold more detail when the library gives it.
A wrong array length is an `invalidInput` error before the C library is called.

```swift
do {
    _ = try energy(mu: [1.0], pos: [0.0, 0.0], vel: [0.0, 0.0, 0.0], softening: 0.0)
} catch let error as NBodyError {
    print(error.kind, error.field)   // invalidInput pos
}
```

### How to read a result with a standard deviation

Some functions take `Measured` inputs: a `value` and its `stdDev` (standard deviation).
They return a `MeasuredOut` with `value`, `stdDev` and `note`. A `nil` note means there is nothing to report.
Read `note` after each call.

- `nearLimit`: the result is good, but an input is within 2 standard deviations of a limit of the function.
- `unavailable`: `value` and `stdDev` are `nan`.

The note also gives `inputIndex` (the position of the input, counted from 0) and a `text`.
The `Propagate` form takes all inputs in arrays (`value`, `stdDev` and an optional `corr` matrix of
inputs times inputs, row by row). It gives `values`, `stdDevs`, `notes` and a `gradient` (one row for each output, one column for each input).
A bad standard deviation, or a bad correlation matrix, throws an error.

```swift
let e = Measured(value: 0.95, stdDev: 0.05)
let result = try hillRadius(a: Measured(value: 1.0, stdDev: 0.0), e: e,
                            muBody: Measured(value: 1e-3, stdDev: 0.0),
                            muCentral: Measured(value: 1.0, stdDev: 0.0))
print(result.value, result.stdDev, result.note?.text ?? "no note")
```

## Functions

The table has one line for each function of the library. The `Float` form and the form with a standard deviation
share the line of the function. The names of the Swift calls are in camel case.
See the [C page](../docs/c-api.md) for the argument order.

<!-- functions:begin -->
| Function | Swift call | Inputs with units | Result with unit | Forms |
| --- | --- | --- | --- | --- |
| `accelerations` | `accelerations(mu:pos:softening:)` | `mu` (length³ per time²), `pos` (length units), `softening` (length) | The pull on each body, in length per time². | `Double`, `Float` |
| `energy` | `energy(mu:pos:vel:softening:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length) | One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units. | `Double`, `Float` |
| `momentum` | `momentum(mu:vel:)` | `mu` (length³ per time²), `vel` (length units per time unit) | Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³. | `Double`, `Float` |
| `angular_momentum` | `angularMomentum(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit) | Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³. | `Double`, `Float` |
| `center_of_mass` | `centerOfMass(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit) | Two triples: the balance point, then its velocity. | `Double`, `Float` |
| `to_center_of_mass_frame` | `toCenterOfMassFrame(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit) | Nothing is returned. `pos` and `vel` hold the shifted values. | `Double`, `Float` |
| `moment_of_inertia` | `momentOfInertia(mu:pos:)` | `mu` (length³ per time²), `pos` (length units) | One number, in length⁵ per time². | `Double`, `Float` |
| `moment_of_inertia_rate` | `momentOfInertiaRate(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit) | One number, in length⁵ per time³. | `Double`, `Float` |
| `inertia_tensor` | `inertiaTensor(mu:pos:)` | `mu` (length³ per time²), `pos` (length units) | A 3 by 3 table, in length⁵ per time². | `Double`, `Float` |
| `leapfrog_kdk` | `leapfrogKdk(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `leapfrog_dkd` | `leapfrogDkd(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `leapfrog_kdk_compensated` | `leapfrogKdkCompensated(mu:pos:vel:posC:velC:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos`, `vel` and `corr` hold the new state. | `Double`, `Float` |
| `yoshida4` | `yoshida4(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `triple_jump6` | `tripleJump6(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `yoshida6` | `yoshida6(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `triple_jump8` | `tripleJump8(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `suzuki4` | `suzuki4(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `suzuki6` | `suzuki6(mu:pos:vel:softening:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `to_jacobi` | `toJacobi(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit) | `position` and `velocity` hold the new coordinates. Entry 0 is the balance point of the whole system. | `Double`, `Float` |
| `from_jacobi` | `fromJacobi(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units) | `position` and `velocity` hold the body coordinates. | `Double`, `Float` |
| `kepler_drift` | `keplerDrift(gm:pos:vel:dt:)` | `gm` (no unit), `pos` (length units), `vel` (length units per time unit), `dt` (time units) | Two triples: the new relative position and the new relative velocity. | `Double`, `Float` |
| `wisdom_holman` | `wisdomHolman(mu:pos:vel:dt:steps:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `dt` (time units), `steps` (no unit) | Nothing is returned. `pos` and `vel` hold the state after the steps. | `Double`, `Float` |
| `closest_pair` | `closestPair(pos:)` | `pos` (length units) | The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie. | `Double`, `Float` |
| `linear_closest_approach` | `linearClosestApproach(r1:v1:r2:v2:dt:)` | `dt` (length) | Two numbers: the time of the closest pass, and the distance then. | `Double`, `Float` |
| `linear_collision_time` | `linearCollisionTime(r1:v1:r2:v2:radiusSum:dt:)` | `radius_sum` (no unit), `dt` (length) | The time of the first touch, or no value (`None`) when they do not touch within `dt`. | `Double`, `Float` |
| `merge_pair` | `mergePair(mu1:r1:v1:mu2:r2:v2:)` | none | Three values: the joined mass times `G`, the new position and the new velocity. | `Double`, `Float` |
| `changeover_weight` | `changeoverWeight(r:rCrit:)` | `r` (no unit), `r_crit` (no unit) | One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`. | `Double`, `Float`, `Measured` form, `changeoverWeightPropagate` |
| `changeover_weight_derivative` | `changeoverWeightDerivative(r:rCrit:)` | `r` (no unit), `r_crit` (no unit) | One number: the slope, per length unit. | `Double`, `Float`, `Measured` form, `changeoverWeightDerivativePropagate` |
| `mutual_hill_radius` | `mutualHillRadius(a1:a2:mu1:mu2:muCentral:)` | `mu_central` (mass) | One length. | `Double`, `Float`, `Measured` form, `mutualHillRadiusPropagate` |
| `min_free_fall_time` | `minFreeFallTime(mu:pos:)` | `mu` (length³ per time²), `pos` (length units) | One time. It is 0 when two bodies sit at the same place. | `Double`, `Float` |
| `min_crossing_time` | `minCrossingTime(pos:vel:)` | `pos` (length units), `vel` (length units per time unit) | One time. | `Double`, `Float` |
| `hill_radius` | `hillRadius(a:e:muBody:muCentral:)` | `a` (no unit), `e` (no unit), `mu_body` (mass), `mu_central` (mass) | One length. It is 0 for a body with no mass. | `Double`, `Float`, `Measured` form, `hillRadiusPropagate` |
| `virial_ratio` | `virialRatio(mu:pos:vel:softening:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit), `softening` (length) | One number without unit. | `Double`, `Float` |
| `pair_semi_major_axis` | `pairSemiMajorAxis(muPair:dr:dv:)` | `mu_pair` (no unit), `dr` (no unit), `dv` (no unit) | One length. It is positive for a bound pair and negative for a free pair. | `Double`, `Float` |
| `pair_eccentricity` | `pairEccentricity(muPair:dr:dv:)` | `mu_pair` (no unit), `dr` (no unit), `dv` (no unit) | One number without unit. | `Double`, `Float` |
| `min_pair_period` | `minPairPeriod(mu:pos:vel:)` | `mu` (length³ per time²), `pos` (length units), `vel` (length units per time unit) | One time. | `Double`, `Float` |
| `add` | `add(a:b:)` | none | One vector of three numbers, `a + b`. | `Double`, `Float` |
| `dot` | `dot(a:b:)` | none | One number, `a.x b.x + a.y b.y + a.z b.z`. | `Double`, `Float` |
| `norm` | `norm(a:)` | `a` (no unit) | One number, the length of `a`, never below 0. | `Double`, `Float` |
| `kick` | `kick(vel:acc:h:)` | `vel` (length per time), `acc` (length per time²), `h` (time units) | `vel` holds `vel + h acc` for each body. | `Double`, `Float` |
| `drift` | `drift(pos:vel:h:)` | `pos` (length units), `vel` (length per time), `h` (time units) | `pos` holds `pos + h vel` for each body. | `Double`, `Float` |
| `accelerations_tiled_nhp07` | `accelerationsTiledNhp07(mu:pos:softening:tile:)` | `mu` (mass), `pos` (length units), `softening` (length), `tile` (no unit), `acc` (no unit) | The pull on each body, in length per time². It agrees with [accelerations](#accelerations) to the rounding of the sums. | `Double`, `Float` |
| `accelerations_tree_bh86` | `accelerationsTreeBh86(mu:pos:softening:theta:)` | `mu` (mass), `pos` (length units), `softening` (length), `theta` (no unit), `acc` (no unit) | The pull on each body, in length per time². | `Double`, `Float` |
| `hybrid_c99` | `hybridC99(mu:pos:vel:rCrit:dt:steps:substeps:)` | `mu` (mass), `r_crit` (no unit), `dt` (time units), `steps` (no unit), `substeps` (no unit) | `pos` and `vel` hold the state after `steps` steps. | `Double`, `Float` |
| `hybrid_dll98` | `hybridDll98(mu:pos:vel:rCrit:dt:steps:levels:substeps:ratio:)` | `levels` (no unit), `substeps` (no unit), `ratio` (no unit) | `pos` and `vel` hold the state after `steps` steps. | `Double`, `Float` |
| `henon_units_hm86` | `henonUnitsHm86(totalMass:virialRadius:g:)` | `total_mass` (mass), `virial_radius` (length), `g` (no unit) | Three numbers: the length unit, the mass unit and the time unit. The time is `sqrt(length³ / (g mass))`. | `Double`, `Float`, `Measured` form, `henonUnitsHm86Propagate` |
| `to_henon_hm86` | `toHenonHm86(mu:pos:vel:)` | none | The scaled state, and three numbers: the old length unit, the old mass unit and the old time unit. | `Double`, `Float` |
| `to_physical` | `toPhysical(length:mass:time:pos:vel:)` | none | `pos` times `length`, and `vel` times `length / time`. | `Double`, `Float` |
| `from_physical` | `fromPhysical(length:mass:time:pos:vel:)` | none | `pos` over `length`, and `vel` over `length / time`. | `Double`, `Float` |
| `cross` | `cross(a:b:)` | `a` and `b` (three numbers each, one unit) | Three numbers, in unit of `a` times unit of `b`. | `Double`, `Float` |
| `scale` | `scale(s:a:)` | `s` (no unit), `a` (three numbers, any unit) | Three numbers, in the unit of `a`. | `Double`, `Float` |
| `sub` | `sub(a:b:)` | `a` and `b` (three numbers each, one unit) | Three numbers: `a` minus `b`, in the unit of `a`. | `Double`, `Float` |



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

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

### yoshida6

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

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

### dot

**In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another.

### norm

**In plain words:** Gives the length of a vector. You need it for a distance or a speed.

### kick

**In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method.

### drift

**In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method.

### accelerations_tiled_nhp07

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor.

### accelerations_tree_bh86

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error.

### hybrid_c99

**In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings.

### hybrid_dll98

**In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth.

### henon_units_hm86

**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.

### to_henon_hm86

**In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size.

### to_physical

**In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds.

### from_physical

**In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds.

<!-- functions:end -->

## Release notes

This is the first release of the Swift package, for version 0.1.2 of the library. It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not on a package index: use it as a path dependency.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
