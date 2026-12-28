# PHP binding for ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

Call the gravitational N-body library from PHP. The package uses the FFI extension of PHP to call the C library of this project.
It needs PHP 8.2 or newer with `ext-ffi`, and a 64-bit system. It has no Composer dependency.
The calls use the same native computations as the Rust and C APIs.

## Install

The package is not on a package index. Build it from the source:

1. Copy the `php/` folder to your project (or use the whole repository).
2. Build the C library with cargo. From the root of the repository:

```sh
cargo build --release -p ricemath-nbody-capi
```

3. Add the folder as a Composer path repository in the `composer.json` of your project, and require the package by its name:

```json
{
    "repositories": [{"type": "path", "url": "../ricemath-nbody/php"}],
    "require": {"ricemath/nbody": "*"}
}
```

   Without Composer, load the classes with `require 'php/src/autoload.php';`.
4. Tell the loader where the C library is. It tries, in this order: the environment variable `RICEMATH_NBODY_LIB` (the full path of the library file), then the folder `php/lib/` of the package, then the system search of the operating system. When none works, the exception `NbodyException` (kind `Library`) names each place that it tried.

The library file is `libricemath_nbody_capi.so` on Linux, `libricemath_nbody_capi.dylib` on macOS and `ricemath_nbody_capi.dll` on Windows.

### The setting ffi.enable

PHP lets a program use FFI only when `ffi.enable` allows it. The default value `preload` allows FFI only in scripts that run from the command line and in preloaded files. For a command line program, run `php -d ffi.enable=1 script.php`, or set `ffi.enable=1` in `php.ini`.
For a web server (PHP-FPM or Apache), the value `1` is not safe if other users can run scripts on the same server. Keep the default `preload` and load the package in a preload file:

```ini
ffi.enable=preload
opcache.preload=/path/to/php/preload.php
```

In `preload.php`, call `require '/path/to/php/src/autoload.php';` and `RiceMath\Nbody\NBody::version();`. This opens the library one time. Later requests use the loaded classes. Set `RICEMATH_NBODY_LIB` in the server environment.

## Use the API

Each function of the C library is one static method of `RiceMath\Nbody\NBody`. The name is the C name in camel case, without the prefix: `rm_nbody_leapfrog_kdk` is `NBody::leapfrogKdk`. A single precision (`float`) call has the ending `F32` (`NBody::leapfrogKdkF32`). A call with uncertainty ends with `U`, and the call for arrays with `Propagate`.
Arrays are flat lists of numbers: positions, velocities and accelerations hold x, y, z for each body. `mu` holds `G * mass` for each body. Use one consistent set of units: positions and softening are `L`, velocities are `L/t`, accelerations are `L/t^2`, and `mu` is `L^3/t^2`.
A call does not change its arguments. A call that moves a system gives the new arrays in a `Result` object: read `$result->pos` and `$result->vel`.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Nbody\Measured;
use RiceMath\Nbody\NBody;
use RiceMath\Nbody\NbodyException;

$mu = [1.0, 0.001];
$pos = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0];
$vel = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

$acc = NBody::accelerations($mu, $pos, 0.0);
printf("acceleration of body 1: %.6f %.6f %.6f\n", $acc[3], $acc[4], $acc[5]);

$state = NBody::leapfrogKdk($mu, $pos, $vel, 0.0, 0.01, 10);
printf("position of body 1 after 10 steps: %.6f %.6f %.6f\n", ...array_slice($state->pos, 3, 3));

$hill = NBody::hillRadiusU(
    new Measured(1.0, 0.01),
    Measured::exact(0.1),
    new Measured(1e-3, 1e-5),
    Measured::exact(1.0),
);
printf("Hill radius %.6f +/- %.6f (note %d)\n", $hill->value, $hill->stdDev, $hill->note);

try {
    NBody::hillRadius(-1.0, 0.1, 1.0, 1.0);
} catch (NbodyException $e) {
    printf("error: %s (kind %s, C argument %d)\n", $e->getMessage(), $e->kind->name, $e->argument);
}
```

The output of this example is:

```text
acceleration of body 1: -1.000000 0.000000 0.000000
position of body 1 after 10 steps: 0.995004 0.099835 0.000000
Hill radius 0.062403 +/- 0.000658 (note 0)
error: InvalidInput, field a: must be finite and above 0 (kind InvalidInput, C argument 0)
```

## How to read an error

A call that fails throws `RiceMath\Nbody\NbodyException`. It has these read-only fields:

- `kind`: an `ErrorKind` value (`InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable` or `Library`).
- `argument`: the position of the bad input (the first is 0), or -1.
- `field`: the name of the bad input, and `reason`: a short text.
- `expected`, `found`, `index`, `expectedValue`, `foundValue`: the numbers that the library gives, or `null` when it gives none.

`InvalidInput` means that an input is wrong (for example a negative length). `NoValue` means that the inputs are correct but the result does not exist (for example no closing approach). A length that does not fit (for example 4 values for a vector of 3) is `InvalidInput` and is found before the C call.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change. If you want a standard deviation, give one `Measured(value, stdDev)` for each input, in the order of the plain call. Use `Measured::exact($x)` for an input that has no uncertainty. The call that ends with `U` gives a `Measured` with `value`, `stdDev` and `note`.

- `note` is 0 when there is nothing to report. Read it after each call.
- Note kind 1 (`near_limit`): the result is valid, but an input is within 2 standard deviations of a limit.
- Note kind 2 (`unavailable`): `value` and `stdDev` are NaN. `isAvailable()` is false.
- `noteText()` gives the text of the note.
- A bad `stdDev` (negative, infinite or NaN) throws an exception of kind `BadStdDev`.

The calls that end with `Propagate` take the arrays `value`, `stdDev` and an optional correlation matrix `corr` (n by n, row by row, or `null` for independent inputs). They give a `Result` with `value`, `stdDev`, `note` and `grad`.

## Functions

Each line is one function. The `float` form (ending `F32`) and the forms with uncertainty (ending `U` and `Propagate`) are on the same line. The `float` form takes and gives `float` numbers with the same units. Units: `L` length, `M` mass, `t` time. See the [C page](../docs/c-api.md) for the argument order and the [function guide](../docs/pages/functions.md) for the definitions and limits.

<!-- functions-table:begin -->
| PHP calls (precisions and forms) | Inputs (units) | Result (unit) | In plain words |
|---|---|---|---|
| `NBody::accelerations`, `NBody::accelerationsF32` | mu (L^3/t^2), pos (L), softening (L) | acc (L/t^2), 3 per body | **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything. |
| `NBody::energy`, `NBody::energyF32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L) | energy (M L^2/t^2 with mu = G m: L^2/t^2) | **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy. |
| `NBody::momentum`, `NBody::momentumF32` | mu (L^3/t^2), vel (L/t) | momentum (L/t), 3 values | **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift. |
| `NBody::angularMomentum`, `NBody::angularMomentumF32` | mu (L^3/t^2), pos (L), vel (L/t) | angular momentum (L^2/t), 3 values | **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin. |
| `NBody::centerOfMass`, `NBody::centerOfMassF32` | mu (L^3/t^2), pos (L), vel (L/t) | Result: pos (L), vel (L/t) | **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole. |
| `NBody::toCenterOfMassFrame`, `NBody::toCenterOfMassFrameF32` | mu (L^3/t^2), pos (L), vel (L/t) | Result: pos (L), vel (L/t) | **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs. |
| `NBody::minFreeFallTime`, `NBody::minFreeFallTimeF32` | mu (L^3/t^2), pos (L) | time (t) | **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size. |
| `NBody::minCrossingTime`, `NBody::minCrossingTimeF32` | pos (L), vel (L/t) | time (t) | **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size. |
| `NBody::hillRadius`, `NBody::hillRadiusF32`, `NBody::hillRadiusU`, `NBody::hillRadiusPropagate`, `NBody::hillRadiusF32U`, `NBody::hillRadiusF32Propagate` | a (L or vector), e (no unit), mu_body (L^3/t^2), mu_central (L^3/t^2) | radius (L) | **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre. |
| `NBody::virialRatio`, `NBody::virialRatioF32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L) | ratio (no unit) | **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state. |
| `NBody::leapfrogKdk`, `NBody::leapfrogKdkF32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again. |
| `NBody::leapfrogDkd`, `NBody::leapfrogDkdF32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work. |
| `NBody::yoshida4`, `NBody::yoshida4F32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step. |
| `NBody::yoshida6`, `NBody::yoshida6F32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`. |
| `NBody::tripleJump6`, `NBody::tripleJump6F32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step. |
| `NBody::tripleJump8`, `NBody::tripleJump8F32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step. |
| `NBody::toJacobi`, `NBody::toJacobiF32` | mu (L^3/t^2), pos (L), vel (L/t) | Result: pos (L), vel (L/t) | **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets. |
| `NBody::fromJacobi`, `NBody::fromJacobiF32` | mu (L^3/t^2), pos (L), vel (L/t) | Result: pos (L), vel (L/t) | **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body. |
| `NBody::closestPair`, `NBody::closestPairF32` | pos (L) | Result: i, j (index), distance (L) | **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting. |
| `NBody::linearClosestApproach`, `NBody::linearClosestApproachF32` | r1 (L), v1 (L/t), r2 (L), v2 (L/t), dt (t) | time (t) and distance (L) | **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting. |
| `NBody::add`, `NBody::addF32` | a (L or vector), b (same as a) | vector (same unit as input) | **In plain words:** Adds two vectors of three numbers. You need it for your own step code, when you want the same rounding as the library. |
| `NBody::sub`, `NBody::subF32` | a (L or vector), b (same as a) | vector (same unit as input) |  |
| `NBody::scale`, `NBody::scaleF32` | s (no unit), a (L or vector) | vector (same unit as input) |  |
| `NBody::dot`, `NBody::dotF32` | a (L or vector), b (same as a) | number (product of units) | **In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another. |
| `NBody::cross`, `NBody::crossF32` | a (L or vector), b (same as a) | vector (product of units) |  |
| `NBody::norm`, `NBody::normF32` | a (L or vector) | length (same unit as input) | **In plain words:** Gives the length of a vector. You need it for a distance or a speed. |
| `NBody::kick`, `NBody::kickF32` | vel (L/t), acc (L/t^2), h (t) | vel (L/t) | **In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method. |
| `NBody::drift`, `NBody::driftF32` | pos (L), vel (L/t), h (t) | pos (L) | **In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method. |
| `NBody::changeoverWeight`, `NBody::changeoverWeightF32`, `NBody::changeoverWeightU`, `NBody::changeoverWeightPropagate`, `NBody::changeoverWeightF32U`, `NBody::changeoverWeightF32Propagate` | r (L), r_crit (L) | weight (no unit) | **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows. |
| `NBody::changeoverWeightDerivative`, `NBody::changeoverWeightDerivativeF32`, `NBody::changeoverWeightDerivativeU`, `NBody::changeoverWeightDerivativePropagate`, `NBody::changeoverWeightDerivativeF32U`, `NBody::changeoverWeightDerivativeF32Propagate` | r (L), r_crit (L) | derivative (1/L) | **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover. |
| `NBody::mutualHillRadius`, `NBody::mutualHillRadiusF32`, `NBody::mutualHillRadiusU`, `NBody::mutualHillRadiusPropagate`, `NBody::mutualHillRadiusF32U`, `NBody::mutualHillRadiusF32Propagate` | a1 (L), a2 (L), mu1 (L^3/t^2), mu2 (L^3/t^2), mu_central (L^3/t^2) | radius (L) | **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe. |
| `NBody::linearCollisionTime`, `NBody::linearCollisionTimeF32` | r1 (L), v1 (L/t), r2 (L), v2 (L/t), radius_sum (L), dt (t) | Result: present (0 or 1), value (t) | **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch. |
| `NBody::mergePair`, `NBody::mergePairF32` | mu1 (L^3/t^2), r1 (L), v1 (L/t), mu2 (L^3/t^2), r2 (L), v2 (L/t) | mu (L^3/t^2), pos (L), vel (L/t): 7 values | **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide. |
| `NBody::suzuki4`, `NBody::suzuki4F32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step. |
| `NBody::suzuki6`, `NBody::suzuki6F32` | mu (L^3/t^2), pos (L), vel (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step. |
| `NBody::errorKind` | code | kind number |  |
| `NBody::errorKindName` | code | text |  |
| `NBody::version` | none | text |  |
| `NBody::momentOfInertia`, `NBody::momentOfInertiaF32` | mu (L^3/t^2), pos (L) | moment (M L^2; with mu: L^5/t^2) | **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks. |
| `NBody::momentOfInertiaRate`, `NBody::momentOfInertiaRateF32` | mu (L^3/t^2), pos (L), vel (L/t) | rate (L^5/t^3 with mu) | **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in. |
| `NBody::inertiaTensor`, `NBody::inertiaTensorF32` | mu (L^3/t^2), pos (L) | 9 values (row-major) | **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched. |
| `NBody::pairSemiMajorAxis`, `NBody::pairSemiMajorAxisF32` | mu_pair (L^3/t^2), dr (L), dv (L/t) | axis (L) | **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound. |
| `NBody::pairEccentricity`, `NBody::pairEccentricityF32` | mu_pair (L^3/t^2), dr (L), dv (L/t) | eccentricity (no unit) | **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle. |
| `NBody::minPairPeriod`, `NBody::minPairPeriodF32` | mu (L^3/t^2), pos (L), vel (L/t) | period (t) | **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size. |
| `NBody::keplerDrift`, `NBody::keplerDriftF32` | gm (L^3/t^2), pos (L), vel (L/t), dt (t) | pos (L), vel (L/t): 6 values | **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit. |
| `NBody::wisdomHolman`, `NBody::wisdomHolmanF32` | mu (L^3/t^2), pos (L), vel (L/t), dt (t), steps (count) | number | **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star. |
| `NBody::leapfrogKdkCompensated`, `NBody::leapfrogKdkCompensatedF32` | mu (L^3/t^2), pos (L), vel (L/t), pos_c (L), vel_c (L/t), softening (L), dt (t), steps (count) | number | **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps. |
| `NBody::hybridC99`, `NBody::hybridC99F32` | mu (L^3/t^2), pos (L), vel (L/t), r_crit (L), dt (t), steps (count), substeps | number | **In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings. |
| `NBody::hybridDll98`, `NBody::hybridDll98F32` | mu (L^3/t^2), pos (L), vel (L/t), r_crit (L), dt (t), steps (count), levels, substeps, ratio | number | **In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth. |
| `NBody::noteText` | note | text |  |
| `NBody::henonUnitsHm86U`, `NBody::henonUnitsHm86Propagate`, `NBody::henonUnitsHm86F32U`, `NBody::henonUnitsHm86F32Propagate`, `NBody::henonUnitsHm86`, `NBody::henonUnitsHm86F32` | total_mass (M), virial_radius (L), g (L^3/(M t^2)) | length (L), mass (M), time (t) | **In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units. |
| `NBody::treeNodeSize`, `NBody::treeNodeSizeF32` | none | bytes |  |
| `NBody::treeNodeAlign`, `NBody::treeNodeAlignF32` | none | number |  |
| `NBody::accelerationsTiledNhp07`, `NBody::accelerationsTiledNhp07F32` | mu (L^3/t^2), pos (L), softening (L), tile (count) | acc (L/t^2), 3 per body | **In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor. |
| `NBody::accelerationsTreeBh86`, `NBody::accelerationsTreeBh86F32` | mu (L^3/t^2), pos (L), softening (L), theta (no unit) | acc (L/t^2), 3 per body | **In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error. |
| `NBody::toHenonHm86`, `NBody::toHenonHm86F32` | mu (L^3/t^2), pos (L), vel (L/t) | Result: mu, pos, vel in Henon units, unit sizes | **In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size. |
| `NBody::toPhysical`, `NBody::toPhysicalF32` | length (L per unit), mass (M per unit), time (t per unit), pos (L), vel (L/t) | Result: pos (L), vel (L/t) | **In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds. |
| `NBody::fromPhysical`, `NBody::fromPhysicalF32` | length (L per unit), mass (M per unit), time (t per unit), pos (L), vel (L/t) | Result: pos (system L), vel (system L/t) | **In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds. |
<!-- functions-table:end -->

## Release notes

The PHP package covers all functions of the C library: the plain and `float` calls, the calls with uncertainty, the tiled and tree forces, the hybrid integrators and the Henon units. It is a source package: it is not on Packagist.

## Technical notes

The gate `php/gate.sh` builds the C library, checks that the generated files are current, checks the syntax of each file, and runs five test programs with PHP: coverage (each C function has a PHP call or a reason in `php/not-in-this-package.tsv`), replay (the reference data of the other languages, in double and in float), errors, the loader and this page (the example and its output).
The code runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and gives no message.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
