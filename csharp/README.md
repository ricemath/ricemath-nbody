# C# and .NET binding for ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

Call the gravitational N-body library from C#, F# and Visual Basic. The assembly `RiceMath.Nbody` targets `net10.0` and has no third-party package. It calls the C library `ricemath_nbody_capi` and gives the same results as the Rust and C libraries.

## Install

Add the package. It holds the C library for each platform, so no library needs to be installed:

```sh
dotnet add package RiceMath.Nbody
```

The package has no dependency. It holds the C library in `runtimes/<rid>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.

The platform `win-arm64` is not in the package: the release workflows do not build the C library for it. On that platform, build the C library and set `RICEMATH_NBODY_LIB`.

To build from the source tree instead, build the C library, then the assembly, and add a project reference to `csharp/src/RiceMath.Nbody.csproj`:

```sh
cargo build --offline --locked --release -p ricemath-nbody-capi
dotnet build csharp/src/RiceMath.Nbody.csproj
```

The loader looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_NBODY_LIB`.
2. The file `runtimes/<rid>/native/<library>` next to your program.
3. The search path of the system.

The library file is `libricemath_nbody_capi.so` on Linux, `libricemath_nbody_capi.dylib` on macOS and `ricemath_nbody_capi.dll` on Windows. If none works, the error names the variable and the file name.

## Example

```csharp
using RiceMath.Nbody;

double[] mu = [1.0, 0.001];
double[] pos = [0, 0, 0, 1, 0, 0];
double[] acc = NBody.Accelerations(mu, pos, 0.0);
Console.WriteLine(string.Join(" ", acc));
```

Output:

```text
0.001 0 0 -1 0 0
```

Arrays are flat: positions, velocities and accelerations hold x, y, z for each body. `mu` holds `G * mass` for each body. Use consistent length, mass and time units: positions and softening are length, velocities are length per time, accelerations are length per time squared. Each method takes `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; the `float` overload calls the single-precision C function. Integrators change `pos` and `vel` in place. A C struct result is a `readonly record struct`, for example `CenterOfMassResult<double>` with `Position` and `Velocity`.

## Errors

A call that the C library rejects throws `NbodyException`. It has `Kind` (an `ErrorKind`), `Field`, `Reason`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. The process goes on and the next call works. A wrong flat-array length that the binding finds first throws `ArgumentException`.

```csharp
try
{
    NBody.Accelerations(mu, pos[..3], 0.0);
}
catch (NbodyException e)
{
    Console.WriteLine($"{e.Kind} {e.Field}: {e.Reason}");
}
```

Output:

```text
InvalidInput pos: must have one entry for each body
```

## F#

```fsharp
open RiceMath.Nbody

let mu = [| 1.0; 0.001 |]
let pos = [| 0.0; 0.0; 0.0; 1.0; 0.0; 0.0 |]
let acc = NBody.Accelerations(mu, pos, 0.0)
printfn "%A" acc
```

## Visual Basic

```vb
Imports RiceMath.Nbody

Module Demo
    Sub Main()
        Dim mu As Double() = {1.0, 0.001}
        Dim pos As Double() = {0, 0, 0, 1, 0, 0}
        Dim acc As Double() = NBody.Accelerations(mu, pos, 0.0)
        Console.WriteLine(String.Join(" ", acc))
    End Sub
End Module
```

## Functions with no method

`error_kind` and `error_kind_name` have no method. A status code of the C library never goes back to you as a number: the error kind is the enum `ErrorKind` on `NbodyException`. The C library has no callback function, so no method takes a delegate.

## Functions

The C# method name is the C name in PascalCase. See the [C page](../docs/c-api.md) for argument order and the [function guide](../docs/pages/functions.md) for the definitions and limits. `version` is `NBody.Version`.

### accelerations

C# method: `NBody.Accelerations`.

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

### energy

C# method: `NBody.Energy`.

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

### momentum

C# method: `NBody.Momentum`.

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

### angular_momentum

C# method: `NBody.AngularMomentum`.

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

### center_of_mass

C# method: `NBody.CenterOfMass`.

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

### to_center_of_mass_frame

C# method: `NBody.ToCenterOfMassFrame`.

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

### moment_of_inertia

C# method: `NBody.MomentOfInertia`.

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

### moment_of_inertia_rate

C# method: `NBody.MomentOfInertiaRate`.

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

### inertia_tensor

C# method: `NBody.InertiaTensor`.

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

### leapfrog_kdk

C# method: `NBody.LeapfrogKdk`.

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

### leapfrog_dkd

C# method: `NBody.LeapfrogDkd`.

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

### leapfrog_kdk_compensated

C# method: `NBody.LeapfrogKdkCompensated`.

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

### yoshida4

C# method: `NBody.Yoshida4`.

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

### triple_jump6

C# method: `NBody.TripleJump6`.

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

### triple_jump8

C# method: `NBody.TripleJump8`.

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

### suzuki4

C# method: `NBody.Suzuki4`.

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

### suzuki6

C# method: `NBody.Suzuki6`.

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

### to_jacobi

C# method: `NBody.ToJacobi`.

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

### from_jacobi

C# method: `NBody.FromJacobi`.

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

### kepler_drift

C# method: `NBody.KeplerDrift`.

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

### wisdom_holman

C# method: `NBody.WisdomHolman`.

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

### closest_pair

C# method: `NBody.ClosestPair`.

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

### linear_closest_approach

C# method: `NBody.LinearClosestApproach`.

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

### linear_collision_time

C# method: `NBody.LinearCollisionTime`.

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

### merge_pair

C# method: `NBody.MergePair`.

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

### changeover_weight

C# method: `NBody.ChangeoverWeight`.

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

### changeover_weight_derivative

C# method: `NBody.ChangeoverWeightDerivative`.

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

### mutual_hill_radius

C# method: `NBody.MutualHillRadius`.

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

### min_free_fall_time

C# method: `NBody.MinFreeFallTime`.

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

### min_crossing_time

C# method: `NBody.MinCrossingTime`.

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

### hill_radius

C# method: `NBody.HillRadius`.

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

### virial_ratio

C# method: `NBody.VirialRatio`.

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

### pair_semi_major_axis

C# method: `NBody.PairSemiMajorAxis`.

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

### pair_eccentricity

C# method: `NBody.PairEccentricity`.

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

### min_pair_period

C# method: `NBody.MinPairPeriod`.

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

### add

C# method: `NBody.Add`.

**In plain words:** Adds two 3-vectors and gives the sum. Inputs and result are in the same unit.

### cross

C# method: `NBody.Cross`.

**In plain words:** Gives the cross product of two 3-vectors, in the product of their units.

### dot

C# method: `NBody.Dot`.

**In plain words:** Gives the dot product of two 3-vectors, in the product of their units.

### drift

C# method: `NBody.Drift`.

**In plain words:** Changes each position by the velocity times a time step `h`. It changes `pos` in place. Velocity is length per time and `h` is time.

### kick

C# method: `NBody.Kick`.

**In plain words:** Changes each velocity by the acceleration times a time step `h`. It changes `vel` in place. Acceleration is length per time squared and `h` is time.

### norm

C# method: `NBody.Norm`.

**In plain words:** Gives the length of a 3-vector, in the unit of the vector.

### scale

C# method: `NBody.Scale`.

**In plain words:** Multiplies a 3-vector by a number and gives the new vector.

### sub

C# method: `NBody.Sub`.

**In plain words:** Subtracts the second 3-vector from the first and gives the difference.

## Release notes

The C# binding covers every function of the C header `ricemath_nbody.h`, in double and single precision.

## Technical notes

The test program in `csharp/tests/` lists the functions of the header and fails when one has no method and no reason on this page. It replays the reference data of the repository and runs 4 threads. Run it with `RICEMATH_NBODY_LIB` set to the C library.

More: <https://github.com/ricemath/ricemath-nbody/tree/main/csharp>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The Java gate compiles every source with `--release 22 -Xlint:all -Werror`, builds a jar with the
local native library, and runs `NBodyTest` from that jar with no library override. It also checks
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

<!-- user-page -->
