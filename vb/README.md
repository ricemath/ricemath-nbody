# Visual Basic binding for ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

Call the gravitational N-body library from Visual Basic (VB.NET) on .NET 10 or newer. There is no second wrapper: Visual Basic calls the assembly `RiceMath.Nbody` of the [C# and .NET page](../csharp/README.md). It calls the C library `ricemath_nbody_capi` and gives the same results as the Rust and C libraries.

VBA in Office is not covered by this page. For Excel, use the [Excel page](../docs/excel.md).

## Install

```sh
dotnet add package RiceMath.Nbody --version 0.1.2
```

If the registry does not have this version, build it from the source: use a copy of the repository, build the C library and the assembly, and add a project reference to the assembly:

```sh
cargo build --release -p ricemath-nbody-capi
dotnet build csharp/src/RiceMath.Nbody.csproj
dotnet add reference <path of the copy>/csharp/src/RiceMath.Nbody.csproj
```

Set the environment variable `RICEMATH_NBODY_LIB` to the full path of the C library file, for example `<path of the copy>/target/release/libricemath_nbody_capi.so` on Linux. The library file is `libricemath_nbody_capi.dylib` on macOS and `ricemath_nbody_capi.dll` on Windows.

## Example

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

Output:

```text
0.001 0 0 -1 0 0
```

Arrays are flat: positions, velocities and accelerations hold x, y, z for each body. `mu` holds `G * mass` for each body. Use consistent length, mass and time units. Each method takes `Double()` or `Single()` arrays; the `Single` overload calls the single-precision C function. Integrators change `pos` and `vel` in place. A structure result is a `CenterOfMassResult(Of Double)` with `Position` and `Velocity`.

## Errors

A call that the C library rejects throws `NbodyException`. It has `Kind` (an `ErrorKind`), `Field`, `Reason`, `Expected`, `Found` and `Index`. The process goes on and the next call works. A wrong flat-array length that the binding finds first throws `ArgumentException`.

```vb
Try
    NBody.Accelerations(mu, pos.Take(3).ToArray(), 0.0)
Catch e As NbodyException
    Console.WriteLine($"{e.Kind} {e.Field}: {e.Reason}")
End Try
```

Output:

```text
InvalidInput pos: must have one entry for each body
```

## Numbers with an uncertainty

`HillRadius`, `ChangeoverWeight`, `ChangeoverWeightDerivative` and `MutualHillRadius` have a second overload. Each real argument is a `Measured(Value, StdDev)`. `Measured.Exact(x)` is an input with no uncertainty. The result is a `MeasuredResult` with `Value`, `StdDev`, `Gradient` and `Warnings`.

```vb
Dim u As MeasuredResult = NBody.HillRadius(New Measured(1.0, 0.01), New Measured(0.2, 0.02), New Measured(0.0003, 0.00001), New Measured(1.3, 0.03))
Console.WriteLine(u)
```

Output:

```text
0.03402322962263921 +/- 0.0010250134676349648
```

An input whose value plus or minus 2 standard deviations leaves its range gives the full result and a note (a warning) that names the input. It is not an error. `ToString` shows the note. A `StdDev` that is negative, infinite or NaN throws `NbodyException` with `Kind` `BadStdDev` and `Field` `std_dev`.

## Functions with no method

`error_kind` and `error_kind_name` have no method. A status code of the C library never goes back to you as a number: the error kind is the enum `ErrorKind` on `NbodyException`. The C library has no callback function, so no method takes a delegate.

## Functions

The table of functions is the table of the [C# and .NET page](../csharp/README.md). The Visual Basic method name is the C name in PascalCase. See the [C page](../docs/c-api.md) for argument order and the [function guide](../docs/pages/functions.md) for the definitions and limits. `version` is `NBody.Version`.

### accelerations

Visual Basic method: `NBody.Accelerations`.

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

### energy

Visual Basic method: `NBody.Energy`.

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

### momentum

Visual Basic method: `NBody.Momentum`.

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

### angular_momentum

Visual Basic method: `NBody.AngularMomentum`.

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

### center_of_mass

Visual Basic method: `NBody.CenterOfMass`.

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

### to_center_of_mass_frame

Visual Basic method: `NBody.ToCenterOfMassFrame`.

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

### moment_of_inertia

Visual Basic method: `NBody.MomentOfInertia`.

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

### moment_of_inertia_rate

Visual Basic method: `NBody.MomentOfInertiaRate`.

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

### inertia_tensor

Visual Basic method: `NBody.InertiaTensor`.

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

### leapfrog_kdk

Visual Basic method: `NBody.LeapfrogKdk`.

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

### leapfrog_dkd

Visual Basic method: `NBody.LeapfrogDkd`.

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

### leapfrog_kdk_compensated

Visual Basic method: `NBody.LeapfrogKdkCompensated`.

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

### yoshida4

Visual Basic method: `NBody.Yoshida4`.

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

### yoshida6

Visual Basic method: `NBody.Yoshida6`.

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

### triple_jump6

Visual Basic method: `NBody.TripleJump6`.

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

### triple_jump8

Visual Basic method: `NBody.TripleJump8`.

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

### suzuki4

Visual Basic method: `NBody.Suzuki4`.

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

### suzuki6

Visual Basic method: `NBody.Suzuki6`.

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

### to_jacobi

Visual Basic method: `NBody.ToJacobi`.

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

### from_jacobi

Visual Basic method: `NBody.FromJacobi`.

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

### kepler_drift

Visual Basic method: `NBody.KeplerDrift`.

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

### wisdom_holman

Visual Basic method: `NBody.WisdomHolman`.

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

### closest_pair

Visual Basic method: `NBody.ClosestPair`.

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

### linear_closest_approach

Visual Basic method: `NBody.LinearClosestApproach`.

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

### linear_collision_time

Visual Basic method: `NBody.LinearCollisionTime`.

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

### merge_pair

Visual Basic method: `NBody.MergePair`.

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

### changeover_weight

Visual Basic method: `NBody.ChangeoverWeight`.

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

### changeover_weight_derivative

Visual Basic method: `NBody.ChangeoverWeightDerivative`.

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

### mutual_hill_radius

Visual Basic method: `NBody.MutualHillRadius`.

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

### min_free_fall_time

Visual Basic method: `NBody.MinFreeFallTime`.

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

### min_crossing_time

Visual Basic method: `NBody.MinCrossingTime`.

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

### hill_radius

Visual Basic method: `NBody.HillRadius`.

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

### virial_ratio

Visual Basic method: `NBody.VirialRatio`.

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

### pair_semi_major_axis

Visual Basic method: `NBody.PairSemiMajorAxis`.

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

### pair_eccentricity

Visual Basic method: `NBody.PairEccentricity`.

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

### min_pair_period

Visual Basic method: `NBody.MinPairPeriod`.

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

### add

Visual Basic method: `NBody.Add`.

**In plain words:** Adds two 3-vectors and gives the sum. Inputs and result are in the same unit.

### cross

Visual Basic method: `NBody.Cross`.

**In plain words:** Gives the cross product of two 3-vectors, in the product of their units.

### dot

Visual Basic method: `NBody.Dot`.

**In plain words:** Gives the dot product of two 3-vectors, in the product of their units.

### drift

Visual Basic method: `NBody.Drift`.

**In plain words:** Changes each position by the velocity times a time step `h`. It changes `pos` in place. Velocity is length per time and `h` is time.

### kick

Visual Basic method: `NBody.Kick`.

**In plain words:** Changes each velocity by the acceleration times a time step `h`. It changes `vel` in place. Acceleration is length per time squared and `h` is time.

### norm

Visual Basic method: `NBody.Norm`.

**In plain words:** Gives the length of a 3-vector, in the unit of the vector.

### scale

Visual Basic method: `NBody.Scale`.

**In plain words:** Multiplies a 3-vector by a number and gives the new vector.

### sub

Visual Basic method: `NBody.Sub`.

**In plain words:** Subtracts the second 3-vector from the first and gives the difference.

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

In Visual Basic the methods are `NBody.AccelerationsTiledNhp07`, `AccelerationsTreeBh86`, `ToHenonHm86`, `ToPhysical`, `FromPhysical`, `HybridC99`, `HybridDll98` (`double` and `float`); the Henon, physical and hybrid methods change the spans in place, and an error throws `NbodyException`. `HenonUnitsHm86` is not added: it has no plain C# method (see the uncertainty section).

## Release notes

No release yet. The Visual Basic program calls the C# assembly, so it covers each function of the C# page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
