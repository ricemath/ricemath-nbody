# @ricemath/nbody, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

This package runs in Node and in a browser. It has a type file for TypeScript. Every number comes from the packaged `nbody.wasm` file. The JavaScript wrapper only copies the arguments and the results.

## Install

```sh
npm install @ricemath/nbody
```

- Use Node 22 or later, or a browser that runs WebAssembly and ES modules.
- The package is an ES module only. It has no dependencies.
- The package runs on every system that has such a Node or browser.
- The import line is `import { load } from "@ricemath/nbody";`.
- The version on npm today is 0.1.1.

## Quick start

### In Node

This program makes a result:

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1, 0.1];
const pos = [0, 0, 0, 1, 0, 0];
const vel = [0, 0, 0, 0, 1, 0];

console.log("energy", m.f64.energy(2, 0, mu, pos, vel));
console.log("angularMomentum", ...m.f64.angularMomentum(2, mu, pos, vel));
console.log("norm_f32", m.f32.norm([3, 4, 0]));
```

It prints:

```text
energy -0.05
angularMomentum 0 0 0.1
norm_f32 5
```

This program shows an error:

```js
import { load, NbodyError } from "@ricemath/nbody";

const m = await load();
try {
  m.f64.hillRadius(1, 1, 0.1, 1);
} catch (error) {
  if (!(error instanceof NbodyError)) throw error;
  console.log(error.code, error.status, error.input, error.reason);
}
```

It prints:

```text
invalid_input 513 e must be finite, at least 0 and below 1
```

### In a browser

`load()` with no argument fetches the `nbody.wasm` file next to `nbody.js`. Some bundlers move the file. In that case, pass the bytes or a compiled module:

```js
import { load } from "@ricemath/nbody";

const bytes = await (await fetch("/assets/nbody.wasm")).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
```

`load` accepts an `ArrayBuffer`, a typed array, a `DataView` or a `WebAssembly.Module`.

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The objects `f64` and `f32` have the same members. Arguments are passed separately, including the body count `n`. A vector list is a flat array in body order, then x, y, z order. The function `m.f64.call(name, args)` calls a module function by name with one flat list of numbers. The package also exports `STATUS`, `NbodyError` and `load`; the file `nbody.d.ts` has the types.

Each example below uses these values:

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1, 0.1];                    // two bodies: mass times G
const pos = [0, 0, 0, 1, 0, 0];         // body 0 at the origin, body 1 at x = 1
const vel = [0, 0, 0, 0, 1, 0];         // body 1 moves along y
const acc = m.f64.accelerations(2, 0, mu, pos);
const zeros = [0, 0, 0, 0, 0, 0];
const a = [1, 2, 3], b = [4, 5, 6];
const r1 = [0, 0, 0], v1 = [1, 0, 0], r2 = [5, 0, 0], v2 = [-1, 0, 0];
const dr = [1, 0, 0], dv = [0, 1, 0];
const kpos = [1, 0, 0], kvel = [0, 1, 0];
```

- [`accelerations`](#accelerations): Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are.
- [`energy`](#energy): Tells you the total energy of the system: the motion energy plus the pull energy.
- [`momentum`](#momentum): Tells you the total push of the system in each direction.
- [`angularMomentum`](#angularmomentum): Tells you how much the system spins about the origin.
- [`centerOfMass`](#centerofmass): Tells you the balance point of the system and how fast it moves.
- [`toCenterOfMassFrame`](#tocenterofmassframe): Moves the system so that its balance point sits at the origin and does not move.
- [`minFreeFallTime`](#minfreefalltime): Tells you the shortest time in which two bodies would fall together.
- [`minCrossingTime`](#mincrossingtime): Tells you the shortest time in which two bodies would reach each other at their present speeds.
- [`hillRadius`](#hillradius): Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- [`virialRatio`](#virialratio): Tells you whether a system is in balance.
- [`leapfrogKdk`](#leapfrogkdk): Moves the bodies forward in time with a simple, steady method.
- [`leapfrogDkd`](#leapfrogdkd): Moves the bodies forward in time with a simple, steady method.
- [`yoshida4`](#yoshida4): Moves the bodies forward with a more exact method.
- [`tripleJump6`](#triplejump6): Moves the bodies forward with a still more exact method, at more work for each step.
- [`tripleJump8`](#triplejump8): Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- [`toJacobi`](#tojacobi): Describes each body relative to the group of bodies before it.
- [`fromJacobi`](#fromjacobi): Turns the Jacobi coordinates back into the position and velocity of each body.
- [`closestPair`](#closestpair): Tells you which two bodies are nearest to each other.
- [`linearClosestApproach`](#linearclosestapproach): Tells you when two bodies pass closest, when you let them fly straight.
- [`kick`](#kick): Changes each velocity by the pull times a time span.
- [`drift`](#drift): Moves each body by its velocity times a time span.
- [`add`](#add): Adds two vectors of three parts.
- [`sub`](#sub): Subtracts one vector of three parts from another.
- [`scale`](#scale): Multiplies a vector of three parts by a number.
- [`dot`](#dot): Gives the dot product of two vectors of three parts.
- [`cross`](#cross): Gives the cross product of two vectors of three parts.
- [`norm`](#norm): Gives the length of a vector of three parts.
- [`linearCollisionTime`](#linearcollisiontime): Tells you when two balls first touch, when you let them fly straight.
- [`mergePair`](#mergepair): Joins two bodies into one and keeps the total mass and the total push.
- [`changeoverWeight`](#changeoverweight): Tells you how much of a force to treat as a close force and how much as a far force.
- [`changeoverWeightDerivative`](#changeoverweightderivative): Tells you how fast `changeover_weight` changes with distance.
- [`mutualHillRadius`](#mutualhillradius): Tells you how close two planets must be before their pull on each other matters more than the star.
- [`suzuki4`](#suzuki4): Moves the bodies forward with a fourth-order method of another family.
- [`suzuki6`](#suzuki6): Moves the bodies forward with a sixth-order method of the Suzuki family.
- [`momentOfInertia`](#momentofinertia): Tells you how spread out the mass is around the balance point.
- [`momentOfInertiaRate`](#momentofinertiarate): Tells you how fast the spread of the mass changes.
- [`inertiaTensor`](#inertiatensor): Tells you the shape of the mass cloud as a 3 by 3 table.
- [`keplerDrift`](#keplerdrift): Tells you where two bodies are after some time, when only their own pull counts.
- [`wisdomHolman`](#wisdomholman): Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps.
- [`leapfrogKdkCompensated`](#leapfrogkdkcompensated): Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs.
- [`pairSemiMajorAxis`](#pairsemimajoraxis): Tells you the size of the orbit of two bodies.
- [`pairEccentricity`](#paireccentricity): Tells you how stretched the orbit of two bodies is.
- [`minPairPeriod`](#minpairperiod): Tells you the shortest orbit time among the bound pairs.

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
- **Call:** `m.f64.accelerations(n, softening, mu, pos)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `Vector`, an array of numbers. The pull on each body, written into `acc`, in length per time².
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.accelerations` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.accelerations(2, 0, mu, pos)));
console.log(JSON.stringify(m.f32.accelerations(2, 0, mu, pos)));
```

```text
[0.1,0,0,-1,0,0]
[0.10000000149011612,0,0,-1,0,0]
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
- **Call:** `m.f64.energy(n, softening, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `number`, a number. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.energy` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.energy(2, 0, mu, pos, vel)));
console.log(JSON.stringify(m.f32.energy(2, 0, mu, pos, vel)));
```

```text
-0.05
-0.05000000074505806
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
- **Call:** `m.f64.momentum(n, mu, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `Vector`, an array of numbers. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.momentum` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.momentum(2, mu, vel)));
console.log(JSON.stringify(m.f32.momentum(2, mu, vel)));
```

```text
[0,0.1,0]
[0,0.10000000149011612,0]
```

- **Method:** Adds the mass times the velocity of every body.

### `angularMomentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
- **Call:** `m.f64.angularMomentum(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `Vector`, an array of numbers. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.angularMomentum` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.angularMomentum(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.angularMomentum(2, mu, pos, vel)));
```

```text
[0,0,0.1]
[0,0,0.10000000149011612]
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `centerOfMass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
- **Call:** `m.f64.centerOfMass(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `State`, an object `{pos, vel}` with arrays of numbers. Two triples: the balance point, then its velocity.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.centerOfMass` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.centerOfMass(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.centerOfMass(2, mu, pos, vel)));
```

```text
{"pos":[0.09090909090909091,0,0],"vel":[0,0.09090909090909091,0]}
{"pos":[0.09090909361839294,0,0],"vel":[0,0.09090909361839294,0]}
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `toCenterOfMassFrame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
- **Call:** `m.f64.toCenterOfMassFrame(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** `State`, an object `{pos, vel}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the shifted values.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.toCenterOfMassFrame` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.toCenterOfMassFrame(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.toCenterOfMassFrame(2, mu, pos, vel)));
```

```text
{"pos":[-0.09090909090909091,0,0,0.9090909090909091,0,0],"vel":[0,-0.09090909090909091,0,0,0.9090909090909091,0]}
{"pos":[-0.09090909361839294,0,0,0.9090908765792847,0,0],"vel":[0,-0.09090909361839294,0,0,0.9090908765792847,0]}
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `minFreeFallTime`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
- **Call:** `m.f64.minFreeFallTime(n, mu, pos)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `number`, a number. One time. It is 0 when two bodies sit at the same place.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.minFreeFallTime` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.minFreeFallTime(2, mu, pos)));
console.log(JSON.stringify(m.f32.minFreeFallTime(2, mu, pos)));
```

```text
0.9534625892455924
0.9534626007080078
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `minCrossingTime`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
- **Call:** `m.f64.minCrossingTime(n, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list holds at least one body. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `pos`. |

- **Result:** `number`, a number. One time.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.minCrossingTime` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.minCrossingTime(2, pos, vel)));
console.log(JSON.stringify(m.f32.minCrossingTime(2, pos, vel)));
```

```text
1
1
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hillRadius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
- **Call:** `m.f64.hillRadius(a, e, mu_body, mu_central)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | the orbit size (semi-major axis) | It is finite and above 0. |
| `e` | `number` | none | the orbit shape (eccentricity) | It is finite, at least 0 and below 1. |
| `mu_body` | `number` | none | the body mass times `G` | It is finite and at least 0. |
| `mu_central` | `number` | none | the central mass times `G` | It is finite and above 0. |

- **Result:** `number`, a number. One length. It is 0 for a body with no mass.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, or one is outside its range. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.hillRadius` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.hillRadius(1, 0.1, 0.1, 1)));
console.log(JSON.stringify(m.f32.hillRadius(1, 0.1, 0.1, 1)));
```

```text
0.2896468153816889
0.28964680433273315
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virialRatio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
- **Call:** `m.f64.virialRatio(n, softening, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `number`, a number. One number without unit.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.virialRatio` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.virialRatio(2, 0, mu, pos, vel)));
console.log(JSON.stringify(m.f32.virialRatio(2, 0, mu, pos, vel)));
```

```text
1
1
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `leapfrogKdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
- **Call:** `m.f64.leapfrogKdk(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.leapfrogKdk` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.leapfrogKdk(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.leapfrogKdk(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996698280624289,0.00001649865654579443,0,0.9950033017193757,0.09983501343454207,0],"vel":[0.0099865901090858,0.0004999245335862968,0,-0.09986590109085798,0.9950007546641371,0],"acc":[0.0995995445062134,0.009996824834382991,0,-0.995995445062134,-0.09996824834382989,0]}
{"pos":[0.0004996699281036854,0.000016498657714691944,0,0.9950032234191895,0.09983500093221664,0],"vel":[0.009986591525375843,0.0004999245866201818,0,-0.09986590594053268,0.9950006008148193,0],"acc":[0.09959955513477325,0.009996825829148293,0,-0.9959955811500549,-0.09996825456619263,0]}
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrogDkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
- **Call:** `m.f64.leapfrogDkd(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.leapfrogDkd` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.leapfrogDkd(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.leapfrogDkd(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996511132874732,0.000016747699334623377,0,0.9950034888671253,0.0998325230066538,0],"vel":[0.00998641693556648,0.0004998983581612817,0,-0.09986416935566478,0.9950010164183872,0],"acc":[0.09963591828654128,0.009496775961014423,0,-0.9963591828654127,-0.09496775961014423,0]}
{"pos":[0.0004996511270292103,0.000016747704648878425,0,0.9950034022331238,0.09983252733945847,0],"vel":[0.009986418299376965,0.0004998985677957535,0,-0.0998641774058342,0.9950010180473328,0],"acc":[0.09963593631982803,0.009496779181063175,0,-0.9963593482971191,-0.0949677899479866,0]}
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
- **Call:** `m.f64.yoshida4(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.yoshida4` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.yoshida4(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.yoshida4(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996665272656696,0.000016665004473098792,0,0.9950033347273434,0.09983334995526899,0],"vel":[0.009986658447237838,0.0004999163186328765,0,-0.09986658447237842,0.9950008368136712,0],"acc":[0.0996469029196242,0.009321222110436827,0,-0.9964690291962421,-0.09321222110436826,0]}
{"pos":[0.0004996664938516915,0.000016665000657667406,0,0.9950034618377686,0.09983334690332413,0],"vel":[0.00998665764927864,0.0004999162047170103,0,-0.09986656159162521,0.995000958442688,0],"acc":[0.09964687377214432,0.009321218356490135,0,-0.996468722820282,-0.09321217238903046,0]}
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `tripleJump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
- **Call:** `m.f64.tripleJump6(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.tripleJump6` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.tripleJump6(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.tripleJump6(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996665306095037,0.00001666499507973173,0,0.9950033346939053,0.09983335004920274,0],"vel":[0.009986658504397932,0.0004999163220637103,0,-0.09986658504397926,0.995000836779363,0],"acc":[0.09965376134543207,0.009203152656994387,0,-0.9965376134543207,-0.09203152656994386,0]}
{"pos":[0.000499666843097657,0.000016665004295646213,0,0.9950031638145447,0.09983333200216293,0],"vel":[0.009986663237214088,0.0004999165539629757,0,-0.09986664354801178,0.9950008988380432,0],"acc":[0.09965379536151886,0.009203155525028706,0,-0.9965379238128662,-0.0920315533876419,0]}
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `tripleJump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
- **Call:** `m.f64.tripleJump8(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.tripleJump8` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.tripleJump8(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.tripleJump8(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996665306108058,0.00001666499507761884,0,0.9950033346938928,0.0998333500492238,0],"vel":[0.009986658504421904,0.0004999163220650474,0,-0.09986658504421901,0.9950008367793488,0],"acc":[0.09965882910255755,0.009110884629251624,0,-0.9965882910255754,-0.09110884629251623,0]}
{"pos":[0.0004996666684746742,0.000016664989743730985,0,0.9950035214424133,0.09983333945274353,0],"vel":[0.009986653923988342,0.0004999160883016884,0,-0.09986654669046402,0.9950007796287537,0],"acc":[0.0996587947010994,0.00911087915301323,0,-0.9965879321098328,-0.0911087915301323,0]}
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `toJacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
- **Call:** `m.f64.toJacobi(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `JacobiResult`, an object `{out_pos, out_vel}` with arrays of numbers. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.toJacobi` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.toJacobi(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.toJacobi(2, mu, pos, vel)));
```

```text
{"out_pos":[0.09090909090909091,0,0,1,0,0],"out_vel":[0,0.09090909090909091,0,0,1,0]}
{"out_pos":[0.09090909361839294,0,0,1,0,0],"out_vel":[0,0.09090909361839294,0,0,1,0]}
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `fromJacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
- **Call:** `m.f64.fromJacobi(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `Values` (array of numbers) | none | the Jacobi positions from `to_jacobi` | `vel`: the Jacobi velocities. |
| `vel` | `Values` (array of numbers) | none | vel | finite |

- **Result:** `JacobiResult`, an object `{out_pos, out_vel}` with arrays of numbers. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.fromJacobi` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.fromJacobi(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.fromJacobi(2, mu, pos, vel)));
```

```text
{"out_pos":[-0.09090909090909091,0,0,0.9090909090909091,0,0],"out_vel":[0,-0.09090909090909091,0,0,0.9090909090909091,0]}
{"out_pos":[-0.09090909361839294,0,0,0.9090908765792847,0,0],"out_vel":[0,-0.09090909361839294,0,0,0.9090908765792847,0]}
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `closestPair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
- **Call:** `m.f64.closestPair(n, pos)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list holds at least two bodies. |

- **Result:** `ClosestPair`, an object `{i, j, distance}`. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, or there are fewer than two bodies, or the distance is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.closestPair` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.closestPair(2, pos)));
console.log(JSON.stringify(m.f32.closestPair(2, pos)));
```

```text
{"i":0,"j":1,"distance":1}
{"i":0,"j":1,"distance":1}
```

- **Method:** Compares the squared distance of every pair.

### `linearClosestApproach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
- **Call:** `m.f64.linearClosestApproach(r1, v1, r2, v2, dt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Values` (array of numbers) | none | the positions of the two bodies | Each is finite. |
| `v1` | `Values` (array of numbers) | none | their velocities | Each is finite. |
| `r2` | `Values` (array of numbers) | none | the positions of the two bodies | Each is finite. |
| `v2` | `Values` (array of numbers) | none | their velocities | Each is finite. |
| `dt` | `number` | none | the length of time to look at | It is finite and at least 0. |

- **Result:** `ClosestApproach`, an object `{time, distance}`. Two numbers: the time of the closest pass, and the distance then.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, `dt` is below 0, or the result is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.linearClosestApproach` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.linearClosestApproach(r1, v1, r2, v2, 10)));
console.log(JSON.stringify(m.f32.linearClosestApproach(r1, v1, r2, v2, 10)));
```

```text
{"time":2.5,"distance":0}
{"time":2.5,"distance":0}
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `kick`

- **In plain words:** Changes each velocity by the pull times a time span.
- **Call:** `m.f64.kick(n, h, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `h` | `number` | time | the time span | finite |
| `vel` | `Values` (array of numbers) | none | vel | finite |
| `acc` | `Values` (array of numbers) | as `pos` | a work list, one `[x, y, z]` triple for each body | as long as `pos` |

- **Result:** `Vector`, an array of numbers. The new velocity of each body.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list is too short, or a value is not a number. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.kick` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.kick(2, 0.1, vel, acc)));
console.log(JSON.stringify(m.f32.kick(2, 0.1, vel, acc)));
```

```text
[0.010000000000000002,0,0,-0.1,1,0]
[0.010000000707805157,0,0,-0.10000000149011612,1,0]
```

- **Method:** Adds `acc * h` to each velocity.

### `drift`

- **In plain words:** Moves each body by its velocity times a time span.
- **Call:** `m.f64.drift(n, h, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `h` | `number` | time | the time span | finite |
| `pos` | `Values` (array of numbers) | none | pos | finite |
| `vel` | `Values` (array of numbers) | none | vel | finite |

- **Result:** `Vector`, an array of numbers. The new position of each body.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list is too short, or a value is not a number. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.drift` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.drift(2, 0.1, pos, vel)));
console.log(JSON.stringify(m.f32.drift(2, 0.1, pos, vel)));
```

```text
[0,0,0,1,0.1,0]
[0,0,0,1,0.10000000149011612,0]
```

- **Method:** Adds `vel * h` to each position.

### `add`

- **In plain words:** Adds two vectors of three parts.
- **Call:** `m.f64.add(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Values` (array of numbers) | none | the vector | three parts, finite |
| `b` | `Values` (array of numbers) | none | the second vector | three parts, finite |

- **Result:** `Vector`, an array of numbers. The sum, three parts.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list does not have three parts. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.add` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.add(a, b)));
console.log(JSON.stringify(m.f32.add(a, b)));
```

```text
[5,7,9]
[5,7,9]
```

- **Method:** Adds the parts one by one.

### `sub`

- **In plain words:** Subtracts one vector of three parts from another.
- **Call:** `m.f64.sub(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Values` (array of numbers) | none | the vector | three parts, finite |
| `b` | `Values` (array of numbers) | none | the second vector | three parts, finite |

- **Result:** `Vector`, an array of numbers. The difference, three parts.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list does not have three parts. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.sub` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.sub(a, b)));
console.log(JSON.stringify(m.f32.sub(a, b)));
```

```text
[-3,-3,-3]
[-3,-3,-3]
```

- **Method:** Subtracts the parts one by one.

### `scale`

- **In plain words:** Multiplies a vector of three parts by a number.
- **Call:** `m.f64.scale(s, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | the factor | finite |
| `a` | `Values` (array of numbers) | none | the vector | three parts, finite |

- **Result:** `Vector`, an array of numbers. The scaled vector, three parts.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list does not have three parts. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.scale` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.scale(2, a)));
console.log(JSON.stringify(m.f32.scale(2, a)));
```

```text
[2,4,6]
[2,4,6]
```

- **Method:** Multiplies each part by `s`.

### `dot`

- **In plain words:** Gives the dot product of two vectors of three parts.
- **Call:** `m.f64.dot(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Values` (array of numbers) | none | the vector | three parts, finite |
| `b` | `Values` (array of numbers) | none | the second vector | three parts, finite |

- **Result:** `number`, a number. One number.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list does not have three parts. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.dot` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.dot(a, b)));
console.log(JSON.stringify(m.f32.dot(a, b)));
```

```text
32
32
```

- **Method:** Adds the products of the parts.

### `cross`

- **In plain words:** Gives the cross product of two vectors of three parts.
- **Call:** `m.f64.cross(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Values` (array of numbers) | none | the vector | three parts, finite |
| `b` | `Values` (array of numbers) | none | the second vector | three parts, finite |

- **Result:** `Vector`, an array of numbers. A vector of three parts, at right angles to both inputs.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list does not have three parts. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.cross` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.cross(a, b)));
console.log(JSON.stringify(m.f32.cross(a, b)));
```

```text
[-3,6,-3]
[-3,6,-3]
```

- **Method:** Uses the standard cross product formula.

### `norm`

- **In plain words:** Gives the length of a vector of three parts.
- **Call:** `m.f64.norm(a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Values` (array of numbers) | none | the vector | three parts, finite |

- **Result:** `number`, a number. One number, at least 0.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list does not have three parts. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.norm` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.norm(a)));
console.log(JSON.stringify(m.f32.norm(a)));
```

```text
3.7416573867739413
3.7416574954986572
```

- **Method:** Takes the square root of the dot product of the vector with itself.

### `linearCollisionTime`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
- **Call:** `m.f64.linearCollisionTime(r1, v1, r2, v2, radius_sum, dt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `Values` (array of numbers) | none | the positions of the centres | Each is finite. |
| `v1` | `Values` (array of numbers) | none | their velocities | Each is finite. |
| `r2` | `Values` (array of numbers) | none | the positions of the centres | Each is finite. |
| `v2` | `Values` (array of numbers) | none | their velocities | Each is finite. |
| `radius_sum` | `number` | none | the sum of the two radii | It is finite and at least 0. |
| `dt` | `number` | none | the length of time to look at | It is finite and at least 0. |

- **Result:** `number | null`, a number, or `null`. The time of the first touch, or no value (`None`) when they do not touch within `dt`.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.linearCollisionTime` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.linearCollisionTime(r1, v1, r2, v2, 1, 10)));
console.log(JSON.stringify(m.f32.linearCollisionTime(r1, v1, r2, v2, 1, 10)));
```

```text
2
2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `mergePair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
- **Call:** `m.f64.mergePair(mu1, r1, v1, mu2, r2, v2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu1` | `number` | none | the mass of each body times `G` | Each is finite and at least 0. At least one is above 0. |
| `r1` | `Values` (array of numbers) | none | the positions | Each is finite. |
| `v1` | `Values` (array of numbers) | none | the velocities | Each is finite. |
| `mu2` | `number` | none | the mass of each body times `G` | Each is finite and at least 0. At least one is above 0. |
| `r2` | `Values` (array of numbers) | none | the positions | Each is finite. |
| `v2` | `Values` (array of numbers) | none | the velocities | Each is finite. |

- **Result:** `MergeResult`, an object `{mu, pos, vel}`. Three values: the joined mass times `G`, the new position and the new velocity.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, a mass is below 0, or both masses are 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.mergePair` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.mergePair(1, r1, v1, 0.1, r2, v2)));
console.log(JSON.stringify(m.f32.mergePair(1, r1, v1, 0.1, r2, v2)));
```

```text
{"mu":1.1,"pos":[0.4545454545454546,0,0],"vel":[0.8181818181818181,0,0]}
{"mu":1.100000023841858,"pos":[0.4545454680919647,0,0],"vel":[0.8181818127632141,0,0]}
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeoverWeight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
- **Call:** `m.f64.changeoverWeight(r, r_crit)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `number` | none | the distance between the bodies | It is finite and at least 0. |
| `r_crit` | `number` | none | the distance where the weight reaches 1 | It is finite and above 0. |

- **Result:** `number`, a number. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, `r` is below 0, or `r_crit` is not above 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.changeoverWeight` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.changeoverWeight(1.5, 2)));
console.log(JSON.stringify(m.f32.changeoverWeight(1.5, 2)));
```

```text
0.865048519026571
0.8650484085083008
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeoverWeightDerivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
- **Call:** `m.f64.changeoverWeightDerivative(r, r_crit)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `number` | none | the distance between the bodies | It is finite and at least 0. |
| `r_crit` | `number` | none | the distance where the weight reaches 1 | It is finite and above 0. |

- **Result:** `number`, a number. One number: the slope, per length unit.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.changeoverWeightDerivative` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.changeoverWeightDerivative(1.5, 2)));
console.log(JSON.stringify(m.f32.changeoverWeightDerivative(1.5, 2)));
```

```text
0.6707882436620436
0.670788586139679
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutualHillRadius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
- **Call:** `m.f64.mutualHillRadius(a1, a2, mu1, mu2, mu_central)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `number` | none | the orbit sizes (semi-major axes) of the two bodies | Each is finite and above 0. |
| `a2` | `number` | none | the orbit sizes (semi-major axes) of the two bodies | Each is finite and above 0. |
| `mu1` | `number` | none | the mass of each body times `G` | Each is finite and at least 0. |
| `mu2` | `number` | none | the mass of each body times `G` | Each is finite and at least 0. |
| `mu_central` | `number` | none | the mass of the central body times `G` | It is finite and above 0. |

- **Result:** `number`, a number. One length.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.mutualHillRadius` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.mutualHillRadius(1, 2, 0.1, 0.1, 1)));
console.log(JSON.stringify(m.f32.mutualHillRadius(1, 2, 0.1, 0.1, 1)));
```

```text
0.60822019955734
0.6082202196121216
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
- **Call:** `m.f64.suzuki4(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.suzuki4` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.suzuki4(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.suzuki4(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996665305441669,0.00001666499546758149,0,0.9950033346945583,0.09983335004532419,0],"vel":[0.009986658503415877,0.0004999163219876372,0,-0.09986658503415874,0.9950008367801235,0],"acc":[0.09961556121730833,0.00978955964401967,0,-0.9961556121730832,-0.09789559644019671,0]}
{"pos":[0.0004996664356440306,0.000016664993381709792,0,0.9950034022331238,0.09983337670564651,0],"vel":[0.00998665764927864,0.0004999163211323321,0,-0.09986654669046402,0.9950007796287537,0],"acc":[0.09961555153131485,0.009789561852812767,0,-0.9961555004119873,-0.09789561480283737,0]}
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
- **Call:** `m.f64.suzuki6(n, softening, dt, steps, mu, pos, vel, acc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** `StepResult`, an object `{pos, vel, acc}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.suzuki6` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.suzuki6(2, 0, 0.01, 10, mu, pos, vel, acc)));
console.log(JSON.stringify(m.f32.suzuki6(2, 0, 0.01, 10, mu, pos, vel, acc)));
```

```text
{"pos":[0.0004996665306108063,0.000016664995077618505,0,0.9950033346938921,0.0998333500492238,0],"vel":[0.009986658504421918,0.0004999163220650486,0,-0.09986658504421922,0.9950008367793498,0],"acc":[0.09960570023189817,0.009919400807915589,0,-0.9960570023189816,-0.09919400807915589,0]}
{"pos":[0.0004996663774363697,0.000016664989743730985,0,0.9950034618377686,0.09983333945274353,0],"vel":[0.009986655786633492,0.0004999161465093493,0,-0.09986656904220581,0.995000958442688,0],"acc":[0.09960567951202393,0.009919396601617336,0,-0.9960567951202393,-0.09919396787881851,0]}
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `momentOfInertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
- **Call:** `m.f64.momentOfInertia(n, mu, pos)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `number`, a number. One number, in length⁵ per time².
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.momentOfInertia` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.momentOfInertia(2, mu, pos)));
console.log(JSON.stringify(m.f32.momentOfInertia(2, mu, pos)));
```

```text
0.09090909090909091
0.09090909361839294
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `momentOfInertiaRate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
- **Call:** `m.f64.momentOfInertiaRate(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `number`, a number. One number, in length⁵ per time³.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.momentOfInertiaRate` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.momentOfInertiaRate(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.momentOfInertiaRate(2, mu, pos, vel)));
```

```text
0
0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertiaTensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
- **Call:** `m.f64.inertiaTensor(n, mu, pos)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `Vector`, an array of numbers. A 3 by 3 table, in length⁵ per time².
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.inertiaTensor` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.inertiaTensor(2, mu, pos)));
console.log(JSON.stringify(m.f32.inertiaTensor(2, mu, pos)));
```

```text
[0,0,0,0,0.09090909090909091,0,0,0,0.09090909090909091]
[0,0,0,0,0.09090909361839294,0,0,0,0.09090909361839294]
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `keplerDrift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
- **Call:** `m.f64.keplerDrift(gm, dt, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gm` | `number` | none | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dt` | `number` | time units | the time to move on | It is finite. It may be negative. |
| `pos` | `Values` (array of numbers) | none | the start position of one body relative to the other | It is finite and not all zero. |
| `vel` | `Values` (array of numbers) | none | the start relative velocity | It is finite. |

- **Result:** `State`, an object `{pos, vel}` with arrays of numbers. Two triples: the new relative position and the new relative velocity.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.keplerDrift` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.keplerDrift(1, 0.5, kpos, kvel)));
console.log(JSON.stringify(m.f32.keplerDrift(1, 0.5, kpos, kvel)));
```

```text
{"pos":[0.8775825618903728,0.479425538604203,0],"vel":[-0.479425538604203,0.8775825618903728,0]}
{"pos":[0.8775825500488281,0.4794255495071411,0],"vel":[-0.4794255495071411,0.8775825500488281,0]}
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdomHolman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
- **Call:** `m.f64.wisdomHolman(n, dt, steps, mu, pos, vel, acc, jpos, jvel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |
| `jpos` | `Values` (array of numbers) | none | work lists for Jacobi positions and velocities, one triple for each body | none |
| `jvel` | `Values` (array of numbers) | none | work lists for Jacobi positions and velocities, one triple for each body | none |

- **Result:** `WisdomHolmanResult`, an object `{pos, vel, acc, jpos, jvel}` with arrays of numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.wisdomHolman` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.wisdomHolman(2, 0.01, 10, mu, pos, vel, acc, zeros, zeros)));
console.log(JSON.stringify(m.f32.wisdomHolman(2, 0.01, 10, mu, pos, vel, acc, zeros, zeros)));
```

```text
{"pos":[0.0004996665306107873,0.00001666499507761883,0,0.995003334693892,0.09983335004922379,0],"vel":[0.00998665850442192,0.0004999163220650304,0,-0.09986658504421919,0.9950008367793497,0],"acc":[0.09959959197638547,0.00999664598742945,0,-0.9959959197638546,-0.09996645987429448,0],"jpos":[0.09090909090909091,0.00909090909090909,0,0.9945036681632813,0.09981668505414618,0],"jvel":[0,0.09090909090909091,0,-0.10985324354864111,0.9945009204572847,0]}
{"pos":[0.0004996731877326965,0.000016664154827594757,0,0.9950032830238342,0.09983335435390472,0],"vel":[0.009986658580601215,0.000499919056892395,0,-0.09986657649278641,0.9950007796287537,0],"acc":[0.09959959983825684,0.009996647946536541,0,-0.9959959983825684,-0.09996647387742996,0],"jpos":[0.09090909361839294,0.00909090880304575,0,0.9945036172866821,0.0998166874051094,0],"jvel":[0,0.09090909361839294,0,-0.10985323786735535,0.9945008754730225,0]}
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `leapfrogKdkCompensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
- **Call:** `m.f64.leapfrogKdkCompensated(n, softening, dt, steps, mu, pos, vel, acc, pos_c, vel_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `softening` | `number` | none | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time units | the length of one time step | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `Values` (array of numbers) | none | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |
| `pos_c` | `Values` (array of numbers) | as `pos` | a work list, one `[x, y, z]` triple for each body | as long as `pos` |
| `vel_c` | `Values` (array of numbers) | as `pos` | a work list, one `[x, y, z]` triple for each body | as long as `pos` |

- **Result:** `CompensatedResult`, an object `{pos, vel, acc, pos_c, vel_c}` with arrays of numbers. Nothing is returned. `pos`, `vel` and `corr` hold the new state.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.leapfrogKdkCompensated` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.leapfrogKdkCompensated(2, 0, 0.01, 10, mu, pos, vel, acc, zeros, zeros)));
console.log(JSON.stringify(m.f32.leapfrogKdkCompensated(2, 0, 0.01, 10, mu, pos, vel, acc, zeros, zeros)));
```

```text
{"pos":[0.0004996698280624289,0.000016498656545794426,0,0.9950033017193757,0.09983501343454206,0],"vel":[0.009986590109085796,0.0004999245335862969,0,-0.09986590109085795,0.9950007546641371,0],"acc":[0.09959954450621342,0.009996824834382991,0,-0.9959954450621342,-0.0999682483438299,0],"pos_c":[2.710505431213761e-20,-8.470329472543003e-22,0,-3.5344990823027445e-17,-1.734723475976807e-18,0],"vel_c":[-2.168404344971009e-19,4.743384504624082e-20,0,8.673617379884035e-19,3.426078865054194e-17,0]}
{"pos":[0.0004996698116883636,0.00001649865589570254,0,0.9950032830238342,0.09983500838279724,0],"vel":[0.009986589662730694,0.0004999245284125209,0,-0.09986589848995209,0.9950007796287537,0],"acc":[0.09959954768419266,0.009996824897825718,0,-0.9959955215454102,-0.09996825456619263,0],"pos_c":[0,0,0,-1.8742866814136505e-8,-2.7939677238464355e-9,0],"vel_c":[-4.0745362639427185e-10,1.4551915228366852e-11,0,1.862645149230957e-9,2.468004822731018e-8,0]}
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `pairSemiMajorAxis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
- **Call:** `m.f64.pairSemiMajorAxis(mu_pair, dr, dv)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `number` | none | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dr` | `Values` (array of numbers) | none | the relative position of the two bodies | It is finite and not all zero. |
| `dv` | `Values` (array of numbers) | none | the relative velocity | It is finite. |

- **Result:** `number`, a number. One length. It is positive for a bound pair and negative for a free pair.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.pairSemiMajorAxis` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.pairSemiMajorAxis(1.1, dr, dv)));
console.log(JSON.stringify(m.f32.pairSemiMajorAxis(1.1, dr, dv)));
```

```text
0.9166666666666667
0.9166666269302368
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pairEccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
- **Call:** `m.f64.pairEccentricity(mu_pair, dr, dv)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `number` | none | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dr` | `Values` (array of numbers) | none | the relative position of the two bodies | It is finite and not all zero. |
| `dv` | `Values` (array of numbers) | none | the relative velocity | It is finite. |

- **Result:** `number`, a number. One number without unit.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.pairEccentricity` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.pairEccentricity(1.1, dr, dv)));
console.log(JSON.stringify(m.f32.pairEccentricity(1.1, dr, dv)));
```

```text
0.09090909090909098
0.09090910851955414
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `minPairPeriod`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
- **Call:** `m.f64.minPairPeriod(n, mu, pos, vel)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | a whole number, at least 1; the lists match it |
| `mu` | `Values` (array of numbers) | length³ per time² | the mass of each body times the gravity constant `G` | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `Values` (array of numbers) | length units | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |
| `vel` | `Values` (array of numbers) | length units per time unit | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. The list is as long as `mu`. |

- **Result:** `number`, a number. One time.
- **Errors:** throws `NbodyError`, with `code` `invalid_input` (or `no_value` when the input is valid but has no result). Cause: Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Fix: correct the argument that `error.input` names.
- **Single precision:** `m.f32.minPairPeriod` takes the same arguments. It rounds them to 32-bit floats, computes in 32-bit floats and gives back numbers.
- **Example:** the first printed line is `f64`, the second line is `f32`.

```js
console.log(JSON.stringify(m.f64.minPairPeriod(2, mu, pos, vel)));
console.log(JSON.stringify(m.f32.minPairPeriod(2, mu, pos, vel)));
```

```text
5.257759108750021
5.257758617401123
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

## Errors

A bad input throws `NbodyError`. It extends `Error` and has these fields:

- `status`: the complete status code.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the argument that is wrong.
- `reason`: a short text, for example `a must be finite and above 0`.

The object `STATUS` has these values: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100. An unknown function name or a wrong argument count gives `BAD_CALL`. A panic in the module is a `WebAssembly.RuntimeError`, not an `NbodyError`.

## Number types

- All numbers are JavaScript numbers. Counts are whole numbers.
- A list is an array of numbers, a `Float32Array` or a `Float64Array` (the type `Values`). The package copies it.
- The `f64` members compute in 64-bit floats.
- The `f32` members round the inputs to 32-bit floats, compute in 32-bit floats and widen the results.
- The functions have no unit system. Use one consistent set of units for all inputs. The mass inputs are the products `mu = G * m`.
- A list of arguments can hold at most 16,777,216 values. Use one module instance for each thread.

## Accuracy

The tests compare the results with high-precision reference values (60 digits) and with simple checks in 64-bit floats. The error is measured in units of `eps * scale`: `eps` is the size of one rounding step of the number type, and `scale` is the size of the values in that case. The largest error in the validation report is 4.607e+06 units of `eps * scale`. It is the largest of 38 groups of cases. High-order steps can have large rounding errors in sensitive systems. The tests do not measure speed or the energy over a very long run.

Native Rust and this module give the same bits for the recorded test cases, including `f32` rounding, error statuses and NaN bits.

## Release notes

- **0.1.1** (2026-12-11): the first release of `@ricemath/nbody` on npm. It uses version 0.1.1 of the library.
- **Unreleased**: the plain-language page for every function (this page).

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The file `nbody.wasm` is built from the Rust crate. All functions, argument slots and error kinds are in [docs/wasm.md](https://github.com/ricemath/ricemath-nbody/blob/main/docs/wasm.md). The module has one call entry for `f64` and one for `f32`. The wrapper writes the arguments into the module memory and reads the results back.
