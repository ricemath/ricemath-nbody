# @ricemath/nbody, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

This package works in Node and in the browser. Every number comes from the packaged `nbody.wasm` file (WebAssembly is a compact program format that Node and browsers run). The JavaScript wrapper only copies the arguments and the results. The package has types for TypeScript.

## Install

```sh
npm install @ricemath/nbody
```

- Use Node 22 or later, or a browser that runs WebAssembly. Both work on every platform that they support.
- The package is an ES module only. It has no dependencies.
- Import line: `import { load, NbodyError, STATUS } from "@ricemath/nbody";`
- Release 0.1.1 is on npm.

## Quick start

Node. The program loads the module, then works out the total energy of two bodies. The printed result follows the program.

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const energy = m.f64.energy(2, 0, mu, pos, vel);
console.log(JSON.stringify(energy));
```

```text
-0.05
```

Errors. A bad input throws `NbodyError`. The program below gives a negative orbit size to `hillRadius`. It prints the status code, the status name, the name of the wrong argument and the reason.

```js
import { load, NbodyError } from "@ricemath/nbody";

const m = await load();
try {
  m.f64.hillRadius(-1, 0, 1, 1);
} catch (error) {
  if (!(error instanceof NbodyError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

```text
257 invalid_input a must be finite and above 0
```

Browser. `load()` with no argument fetches the `nbody.wasm` file next to `nbody.js`. Some bundlers move the file. In that case, pass the bytes or a compiled module:

```js
import { load } from "@ricemath/nbody";

const bytes = await (await fetch("/assets/nbody.wasm")).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
```

`load` accepts an `ArrayBuffer`, a typed array, a `DataView` or a `WebAssembly.Module`.

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The objects `f64` (64-bit numbers) and `f32` (32-bit numbers) have the same members. Arguments are passed separately, including the body count `n`. Vectors are flat arrays in body order, then x, y, z order. The member `call(name, args)` calls a module function by name with one flat argument list. The file `nbody.d.ts` has the types.

| Function | What it does |
|---|---|
| [`accelerations`](#accelerations) | Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything. |
| [`energy`](#energy) | Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy. |
| [`momentum`](#momentum) | Tells you the total push of the system in each direction. You need it to check that a run does not drift. |
| [`angularMomentum`](#angularmomentum) | Tells you how much the system spins about the origin. You need it to check that a run keeps its spin. |
| [`centerOfMass`](#centerofmass) | Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole. |
| [`toCenterOfMassFrame`](#tocenterofmassframe) | Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs. |
| [`momentOfInertia`](#momentofinertia) | Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks. |
| [`momentOfInertiaRate`](#momentofinertiarate) | Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in. |
| [`inertiaTensor`](#inertiatensor) | Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched. |
| [`leapfrogKdk`](#leapfrogkdk) | Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again. |
| [`leapfrogDkd`](#leapfrogdkd) | Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work. |
| [`leapfrogKdkCompensated`](#leapfrogkdkcompensated) | Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps. |
| [`yoshida4`](#yoshida4) | Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step. |
| [`yoshida6`](#yoshida6) | Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`. |
| [`tripleJump6`](#triplejump6) | Moves the bodies forward with a still more exact method, at more work for each step. |
| [`tripleJump8`](#triplejump8) | Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step. |
| [`suzuki4`](#suzuki4) | Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step. |
| [`suzuki6`](#suzuki6) | Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step. |
| [`toJacobi`](#tojacobi) | Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets. |
| [`fromJacobi`](#fromjacobi) | Turns the Jacobi coordinates back into the position and velocity of each body. |
| [`keplerDrift`](#keplerdrift) | Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit. |
| [`wisdomHolman`](#wisdomholman) | Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star. |
| [`closestPair`](#closestpair) | Tells you which two bodies are nearest to each other. You need it to find a close meeting. |
| [`linearClosestApproach`](#linearclosestapproach) | Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting. |
| [`linearCollisionTime`](#linearcollisiontime) | Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch. |
| [`mergePair`](#mergepair) | Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide. |
| [`changeoverWeight`](#changeoverweight) | Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows. |
| [`changeoverWeightDerivative`](#changeoverweightderivative) | Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover. |
| [`mutualHillRadius`](#mutualhillradius) | Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe. |
| [`minFreeFallTime`](#minfreefalltime) | Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size. |
| [`minCrossingTime`](#mincrossingtime) | Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size. |
| [`hillRadius`](#hillradius) | Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre. |
| [`virialRatio`](#virialratio) | Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state. |
| [`pairSemiMajorAxis`](#pairsemimajoraxis) | Tells you the size of the orbit of two bodies. It is negative when the pair is not bound. |
| [`pairEccentricity`](#paireccentricity) | Tells you how stretched the orbit of two bodies is. 0 is a circle. |
| [`minPairPeriod`](#minpairperiod) | Tells you the shortest orbit time among the bound pairs. You need it to choose a step size. |
| [`kick`](#kick) | Changes the velocities by the pull times a time step. It is the kick half of a step. |
| [`drift`](#drift) | Moves the positions by the velocity times a time step. It is the drift half of a step. |
| [`add`](#add) | Adds two 3-part vectors. |
| [`sub`](#sub) | Subtracts the second 3-part vector from the first. |
| [`scale`](#scale) | Multiplies a 3-part vector by one number. |
| [`dot`](#dot) | Gives the dot product of two 3-part vectors. |
| [`cross`](#cross) | Gives the cross product of two 3-part vectors. |
| [`norm`](#norm) | Gives the length of a 3-part vector. |

### `accelerations`

- **In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

- **Call:** `m.f64.accelerations(n, softening, mu, pos)`. For single precision use `m.f32.accelerations` with the same arguments. In TypeScript the declaration is `accelerations(n: number, softening: number, mu: Values, pos: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |

- **Result:** type `Vector`, an array of numbers. The pull on each body, written into `acc`, in length per time².

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const result = m.f64.accelerations(2, 0, mu, pos);
console.log(JSON.stringify(result));
```

```text
[0.1,0,0,-1,0,0]
```

- **Method:** Adds up the pull of every other body on each body, pair by pair.

### `energy`

- **In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

- **Call:** `m.f64.energy(n, softening, mu, pos, vel)`. For single precision use `m.f32.energy` with the same arguments. In TypeScript the declaration is `energy(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `number`, a number. One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.energy(2, 0, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
-0.05
```

- **Method:** Adds the motion energy of each body to the pull energy of each pair.

### `momentum`

- **In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

- **Call:** `m.f64.momentum(n, mu, vel)`. For single precision use `m.f32.momentum` with the same arguments. In TypeScript the declaration is `momentum(n: number, mu: Values, vel: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `Vector`, an array of numbers. Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.momentum(2, mu, vel);
console.log(JSON.stringify(result));
```

```text
[0,0.1,0]
```

- **Method:** Adds the mass times the velocity of every body.

### `angularMomentum`

- **In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

- **Call:** `m.f64.angularMomentum(n, mu, pos, vel)`. For single precision use `m.f32.angularMomentum` with the same arguments. In TypeScript the declaration is `angularMomentum(n: number, mu: Values, pos: Values, vel: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `Vector`, an array of numbers. Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.angularMomentum(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
[0,0,0.1]
```

- **Method:** Adds the mass times the cross product of position and velocity of every body.

### `centerOfMass`

- **In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

- **Call:** `m.f64.centerOfMass(n, mu, pos, vel)`. For single precision use `m.f32.centerOfMass` with the same arguments. In TypeScript the declaration is `centerOfMass(n: number, mu: Values, pos: Values, vel: Values): State;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `State`, an object with `pos` and `vel`, arrays of 3 numbers. Two triples: the balance point, then its velocity.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.centerOfMass(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.09090909090909091,0,0],"vel":[0,0.09090909090909091,0]}
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `toCenterOfMassFrame`

- **In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

- **Call:** `m.f64.toCenterOfMassFrame(n, mu, pos, vel)`. For single precision use `m.f32.toCenterOfMassFrame` with the same arguments. In TypeScript the declaration is `toCenterOfMassFrame(n: number, mu: Values, pos: Values, vel: Values): State;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |

- **Result:** type `State`, an object with `pos` and `vel`, arrays of 3 numbers. Nothing is returned. `pos` and `vel` hold the shifted values.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.toCenterOfMassFrame(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
{"pos":[-0.09090909090909091,0,0,0.9090909090909091,0,0],"vel":[0,-0.09090909090909091,0,0,0.9090909090909091,0]}
```

- **Method:** Subtracts the balance point from each position and its velocity from each velocity.

### `momentOfInertia`

- **In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

- **Call:** `m.f64.momentOfInertia(n, mu, pos)`. For single precision use `m.f32.momentOfInertia` with the same arguments. In TypeScript the declaration is `momentOfInertia(n: number, mu: Values, pos: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |

- **Result:** type `number`, a number. One number, in length⁵ per time².

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const result = m.f64.momentOfInertia(2, mu, pos);
console.log(JSON.stringify(result));
```

```text
0.09090909090909091
```

- **Method:** Adds the mass times the squared distance from the balance point.

### `momentOfInertiaRate`

- **In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

- **Call:** `m.f64.momentOfInertiaRate(n, mu, pos, vel)`. For single precision use `m.f32.momentOfInertiaRate` with the same arguments. In TypeScript the declaration is `momentOfInertiaRate(n: number, mu: Values, pos: Values, vel: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `number`, a number. One number, in length⁵ per time³.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.momentOfInertiaRate(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
0
```

- **Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### `inertiaTensor`

- **In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

- **Call:** `m.f64.inertiaTensor(n, mu, pos)`. For single precision use `m.f32.inertiaTensor` with the same arguments. In TypeScript the declaration is `inertiaTensor(n: number, mu: Values, pos: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |

- **Result:** type `Vector`, an array of numbers. A 3 by 3 table, in length⁵ per time².

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const result = m.f64.inertiaTensor(2, mu, pos);
console.log(JSON.stringify(result));
```

```text
[0,0,0,0,0.09090909090909091,0,0,0,0.09090909090909091]
```

- **Method:** Builds the table from the offsets of the bodies from the balance point.

### `leapfrogKdk`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

- **Call:** `m.f64.leapfrogKdk(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.leapfrogKdk` with the same arguments. In TypeScript the declaration is `leapfrogKdk(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.leapfrogKdk(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996698280624289,0.00001649865654579443,0,0.9950033017193757,0.09983501343454207,0],"vel":[0.0099865901090858,0.0004999245335862968,0,-0.09986590109085798,0.9950007546641371,0],"acc":[0.0995995445062134,0.009996824834382991,0,-0.995995445062134,-0.09996824834382989,0]}
```

- **Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### `leapfrogDkd`

- **In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

- **Call:** `m.f64.leapfrogDkd(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.leapfrogDkd` with the same arguments. In TypeScript the declaration is `leapfrogDkd(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.leapfrogDkd(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996511132874732,0.000016747699334623377,0,0.9950034888671253,0.0998325230066538,0],"vel":[0.00998641693556648,0.0004998983581612817,0,-0.09986416935566478,0.9950010164183872,0],"acc":[0.09963591828654128,0.009496775961014423,0,-0.9963591828654127,-0.09496775961014423,0]}
```

- **Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### `leapfrogKdkCompensated`

- **In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

- **Call:** `m.f64.leapfrogKdkCompensated(n, softening, dt, steps, mu, pos, vel, acc, pos_c, vel_c)`. For single precision use `m.f32.leapfrogKdkCompensated` with the same arguments. In TypeScript the declaration is `leapfrogKdkCompensated(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, pos_c: Values, vel_c: Values): CompensatedResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |
| `pos_c` | `number[]`, `Float32Array` or `Float64Array` | none | a work list of one `[x, y, z]` triple for each body | It holds the rounding correction of `pos`. Start it with zeros. |
| `vel_c` | `number[]`, `Float32Array` or `Float64Array` | none | a work list of one `[x, y, z]` triple for each body | It holds the rounding correction of `vel`. Start it with zeros. |

- **Result:** type `CompensatedResult`, an object with `pos`, `vel`, `acc`, `pos_c` and `vel_c`, arrays of `n * 3` numbers. Nothing is returned. `pos`, `vel` and `corr` hold the new state.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const pos_c = [0,  0,  0,  0,  0,  0];
const vel_c = [0,  0,  0,  0,  0,  0];
const result = m.f64.leapfrogKdkCompensated(2, 0, 0.01, 10, mu, pos, vel, acc, pos_c, vel_c);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996698280624289,0.000016498656545794426,0,0.9950033017193757,0.09983501343454206,0],"vel":[0.009986590109085796,0.0004999245335862969,0,-0.09986590109085795,0.9950007546641371,0],"acc":[0.09959954450621342,0.009996824834382991,0,-0.9959954450621342,-0.0999682483438299,0],"pos_c":[2.710505431213761e-20,-8.470329472543003e-22,0,-3.5344990823027445e-17,-1.734723475976807e-18,0],"vel_c":[-2.168404344971009e-19,4.743384504624082e-20,0,8.673617379884035e-19,3.426078865054194e-17,0]}
```

- **Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### `yoshida4`

- **In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

- **Call:** `m.f64.yoshida4(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.yoshida4` with the same arguments. In TypeScript the declaration is `yoshida4(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.yoshida4(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665272656696,0.000016665004473098792,0,0.9950033347273434,0.09983334995526899,0],"vel":[0.009986658447237838,0.0004999163186328765,0,-0.09986658447237842,0.9950008368136712,0],"acc":[0.0996469029196242,0.009321222110436827,0,-0.9964690291962421,-0.09321222110436826,0]}
```

- **Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### `yoshida6`

- **In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

- **Call:** `m.f64.yoshida6(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.yoshida6` with the same arguments. In TypeScript the declaration is `yoshida6(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.yoshida6(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665306107664,0.000016664995077770876,0,0.9950033346938928,0.09983335004922228,0],"vel":[0.00998665850442126,0.0004999163220650053,0,-0.09986658504421263,0.9950008367793503,0],"acc":[0.09962872851866855,0.009604609420964279,0,-0.9962872851866855,-0.09604609420964279,0]}
```

- **Method:** Seven-stage sixth-order composition of the leapfrog (Yoshida 1990, solution A), with the weights `w3, w2, w1, w0, w1, w2, w3`.

### `tripleJump6`

- **In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

- **Call:** `m.f64.tripleJump6(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.tripleJump6` with the same arguments. In TypeScript the declaration is `tripleJump6(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.tripleJump6(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665306095037,0.00001666499507973173,0,0.9950033346939053,0.09983335004920274,0],"vel":[0.009986658504397932,0.0004999163220637103,0,-0.09986658504397926,0.995000836779363,0],"acc":[0.09965376134543207,0.009203152656994387,0,-0.9965376134543207,-0.09203152656994386,0]}
```

- **Method:** Sixth-order triple-jump composition built on `yoshida4`.

### `tripleJump8`

- **In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

- **Call:** `m.f64.tripleJump8(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.tripleJump8` with the same arguments. In TypeScript the declaration is `tripleJump8(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.tripleJump8(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665306108058,0.00001666499507761884,0,0.9950033346938928,0.0998333500492238,0],"vel":[0.009986658504421904,0.0004999163220650474,0,-0.09986658504421901,0.9950008367793488,0],"acc":[0.09965882910255755,0.009110884629251624,0,-0.9965882910255754,-0.09110884629251623,0]}
```

- **Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### `suzuki4`

- **In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

- **Call:** `m.f64.suzuki4(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.suzuki4` with the same arguments. In TypeScript the declaration is `suzuki4(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.suzuki4(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665305441669,0.00001666499546758149,0,0.9950033346945583,0.09983335004532419,0],"vel":[0.009986658503415877,0.0004999163219876372,0,-0.09986658503415874,0.9950008367801235,0],"acc":[0.09961556121730833,0.00978955964401967,0,-0.9961556121730832,-0.09789559644019671,0]}
```

- **Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `suzuki6`

- **In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

- **Call:** `m.f64.suzuki6(n, softening, dt, steps, mu, pos, vel, acc)`. For single precision use `m.f32.suzuki6` with the same arguments. In TypeScript the declaration is `suzuki6(n: number, softening: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values): StepResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |

- **Result:** type `StepResult`, an object with `pos` (final positions), `vel` (final velocities) and `acc` (accelerations of the last step); each is an array of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.suzuki6(2, 0, 0.01, 10, mu, pos, vel, acc);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665306108063,0.000016664995077618505,0,0.9950033346938921,0.0998333500492238,0],"vel":[0.009986658504421918,0.0004999163220650486,0,-0.09986658504421922,0.9950008367793498,0],"acc":[0.09960570023189817,0.009919400807915589,0,-0.9960570023189816,-0.09919400807915589,0]}
```

- **Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### `toJacobi`

- **In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

- **Call:** `m.f64.toJacobi(n, mu, pos, vel)`. For single precision use `m.f32.toJacobi` with the same arguments. In TypeScript the declaration is `toJacobi(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `JacobiResult`, an object with `out_pos` and `out_vel`, arrays of `n * 3` numbers. Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.toJacobi(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
{"out_pos":[0.09090909090909091,0,0,1,0,0],"out_vel":[0,0.09090909090909091,0,0,1,0]}
```

- **Method:** Builds each coordinate from the balance point of the earlier bodies.

### `fromJacobi`

- **In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

- **Call:** `m.f64.fromJacobi(n, mu, pos, vel)`. For single precision use `m.f32.fromJacobi` with the same arguments. In TypeScript the declaration is `fromJacobi(n: number, mu: Values, pos: Values, vel: Values): JacobiResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the Jacobi positions from `to_jacobi` | `vel`: the Jacobi velocities. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. |

- **Result:** type `JacobiResult`, an object with `out_pos` and `out_vel`, arrays of `n * 3` numbers. Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.fromJacobi(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
{"out_pos":[-0.09090909090909091,0,0,0.9090909090909091,0,0],"out_vel":[0,-0.09090909090909091,0,0,0.9090909090909091,0]}
```

- **Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### `keplerDrift`

- **In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

- **Call:** `m.f64.keplerDrift(gm, dt, pos, vel)`. For single precision use `m.f32.keplerDrift` with the same arguments. In TypeScript the declaration is `keplerDrift(gm: number, dt: number, pos: Values, vel: Values): State;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gm` | `number` | length³ per time² | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dt` | `number` | time | the time to move on, in time units | It is finite. It may be negative. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the start position of one body relative to the other | It is finite and not all zero. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the start relative velocity | It is finite. |

- **Result:** type `State`, an object with `pos` and `vel`, arrays of 3 numbers. Two triples: the new relative position and the new relative velocity.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const pos = [1,  0,  0];
const vel = [0,  1,  0];
const result = m.f64.keplerDrift(1, 0.5, pos, vel);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.8775825618903728,0.479425538604203,0],"vel":[-0.479425538604203,0.8775825618903728,0]}
```

- **Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### `wisdomHolman`

- **In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

- **Call:** `m.f64.wisdomHolman(n, dt, steps, mu, pos, vel, acc, jpos, jvel)`. For single precision use `m.f32.wisdomHolman` with the same arguments. In TypeScript the declaration is `wisdomHolman(n: number, dt: number, steps: number, mu: Values, pos: Values, vel: Values, acc: Values, jpos: Values, jvel: Values): WisdomHolmanResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `dt` | `number` | time | the length of one time step, in time units | It is finite. It may be 0 or negative. |
| `steps` | `number` | none | how many steps to take, a whole number from 0 up | none |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. The first value is above 0. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. The function updates it. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. The function updates it. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | a work list of one `[x, y, z]` triple for each body | The function writes into it. Its start values do not matter. |
| `jpos` | `number[]`, `Float32Array` or `Float64Array` | length | work lists for Jacobi positions and velocities, one triple for each body | none |
| `jvel` | `number[]`, `Float32Array` or `Float64Array` | length per time | work lists for Jacobi positions and velocities, one triple for each body | none |

- **Result:** type `WisdomHolmanResult`, an object with `pos`, `vel`, `acc`, `jpos` and `jvel`, arrays of `n * 3` numbers. Nothing is returned. `pos` and `vel` hold the state after the steps.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const jpos = [0,  0,  0,  0,  0,  0];
const jvel = [0,  0,  0,  0,  0,  0];
const result = m.f64.wisdomHolman(2, 0.01, 10, mu, pos, vel, acc, jpos, jvel);
console.log(JSON.stringify(result));
```

```text
{"pos":[0.0004996665306107873,0.00001666499507761883,0,0.995003334693892,0.09983335004922379,0],"vel":[0.00998665850442192,0.0004999163220650304,0,-0.09986658504421919,0.9950008367793497,0],"acc":[0.09959959197638547,0.00999664598742945,0,-0.9959959197638546,-0.09996645987429448,0],"jpos":[0.09090909090909091,0.00909090909090909,0,0.9945036681632813,0.09981668505414618,0],"jvel":[0,0.09090909090909091,0,-0.10985324354864111,0.9945009204572847,0]}
```

- **Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

### `closestPair`

- **In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

- **Call:** `m.f64.closestPair(n, pos)`. For single precision use `m.f32.closestPair` with the same arguments. In TypeScript the declaration is `closestPair(n: number, pos: Values): ClosestPair;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list holds at least two bodies. |

- **Result:** type `ClosestPair`, an object with `i` and `j` (body indices, whole numbers) and `distance`. The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or there are fewer than two bodies, or the distance is not finite. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const pos = [0,  0,  0,  1,  0,  0];
const result = m.f64.closestPair(2, pos);
console.log(JSON.stringify(result));
```

```text
{"i":0,"j":1,"distance":1}
```

- **Method:** Compares the squared distance of every pair.

### `linearClosestApproach`

- **In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

- **Call:** `m.f64.linearClosestApproach(r1, v1, r2, v2, dt)`. For single precision use `m.f32.linearClosestApproach` with the same arguments. In TypeScript the declaration is `linearClosestApproach(r1: Values, v1: Values, r2: Values, v2: Values, dt: number): ClosestApproach;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `number[]`, `Float32Array` or `Float64Array` | none | the positions of the two bodies | Each is finite. |
| `v1` | `number[]`, `Float32Array` or `Float64Array` | none | their velocities | Each is finite. |
| `r2` | `number[]`, `Float32Array` or `Float64Array` | none | the positions of the two bodies | Each is finite. |
| `v2` | `number[]`, `Float32Array` or `Float64Array` | none | their velocities | Each is finite. |
| `dt` | `number` | time | the length of time to look at | It is finite and at least 0. |

- **Result:** type `ClosestApproach`, an object with `time` and `distance`. Two numbers: the time of the closest pass, and the distance then.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, `dt` is below 0, or the result is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const r1 = [0,  0,  0];
const v1 = [1,  0,  0];
const r2 = [5,  0,  0];
const v2 = [-1,  0,  0];
const result = m.f64.linearClosestApproach(r1, v1, r2, v2, 10);
console.log(JSON.stringify(result));
```

```text
{"time":2.5,"distance":0}
```

- **Method:** Finds the minimum of the distance on a straight path, within the time window.

### `linearCollisionTime`

- **In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

- **Call:** `m.f64.linearCollisionTime(r1, v1, r2, v2, radius_sum, dt)`. For single precision use `m.f32.linearCollisionTime` with the same arguments. In TypeScript the declaration is `linearCollisionTime(r1: Values, v1: Values, r2: Values, v2: Values, radius_sum: number, dt: number): number | null;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `number[]`, `Float32Array` or `Float64Array` | none | the positions of the centres | Each is finite. |
| `v1` | `number[]`, `Float32Array` or `Float64Array` | none | their velocities | Each is finite. |
| `r2` | `number[]`, `Float32Array` or `Float64Array` | none | the positions of the centres | Each is finite. |
| `v2` | `number[]`, `Float32Array` or `Float64Array` | none | their velocities | Each is finite. |
| `radius_sum` | `number` | length | the sum of the two radii | It is finite and at least 0. |
| `dt` | `number` | time | the length of time to look at | It is finite and at least 0. |

- **Result:** type `number | null`, a number, or `null` when the bodies do not collide in the time span. The time of the first touch, or no value (`None`) when they do not touch within `dt`.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const r1 = [0,  0,  0];
const v1 = [1,  0,  0];
const r2 = [5,  0,  0];
const v2 = [-1,  0,  0];
const result = m.f64.linearCollisionTime(r1, v1, r2, v2, 1, 10);
console.log(JSON.stringify(result));
```

```text
2
```

- **Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### `mergePair`

- **In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

- **Call:** `m.f64.mergePair(mu1, r1, v1, mu2, r2, v2)`. For single precision use `m.f32.mergePair` with the same arguments. In TypeScript the declaration is `mergePair(mu1: number, r1: Values, v1: Values, mu2: number, r2: Values, v2: Values): MergeResult;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu1` | `number` | length³ per time² | the mass of each body times `G` | Each is finite and at least 0. At least one is above 0. |
| `r1` | `number[]`, `Float32Array` or `Float64Array` | none | the positions | Each is finite. |
| `v1` | `number[]`, `Float32Array` or `Float64Array` | none | the velocities | Each is finite. |
| `mu2` | `number` | length³ per time² | the mass of each body times `G` | Each is finite and at least 0. At least one is above 0. |
| `r2` | `number[]`, `Float32Array` or `Float64Array` | none | the positions | Each is finite. |
| `v2` | `number[]`, `Float32Array` or `Float64Array` | none | the velocities | Each is finite. |

- **Result:** type `MergeResult`, an object with `mu` (combined mass times `G`), `pos` and `vel` (3 numbers each). Three values: the joined mass times `G`, the new position and the new velocity.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, a mass is below 0, or both masses are 0. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const r1 = [0,  0,  0];
const v1 = [0,  0,  0];
const r2 = [1,  0,  0];
const v2 = [0,  1,  0];
const result = m.f64.mergePair(1, r1, v1, 0.5, r2, v2);
console.log(JSON.stringify(result));
```

```text
{"mu":1.5,"pos":[0.3333333333333333,0,0],"vel":[0,0.3333333333333333,0]}
```

- **Method:** Takes the mass-weighted average of the positions and of the velocities.

### `changeoverWeight`

- **In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

- **Call:** `m.f64.changeoverWeight(r, r_crit)`. For single precision use `m.f32.changeoverWeight` with the same arguments. In TypeScript the declaration is `changeoverWeight(r: number, r_crit: number): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `number` | length | the distance between the bodies | It is finite and at least 0. |
| `r_crit` | `number` | length | the distance where the weight reaches 1 | It is finite and above 0. |

- **Result:** type `number`, a number. One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, `r` is below 0, or `r_crit` is not above 0. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const result = m.f64.changeoverWeight(0.5, 1);
console.log(JSON.stringify(result));
```

```text
0.39668749682467114
```

- **Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### `changeoverWeightDerivative`

- **In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

- **Call:** `m.f64.changeoverWeightDerivative(r, r_crit)`. For single precision use `m.f32.changeoverWeightDerivative` with the same arguments. In TypeScript the declaration is `changeoverWeightDerivative(r: number, r_crit: number): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `number` | length | the distance between the bodies | It is finite and at least 0. |
| `r_crit` | `number` | length | the distance where the weight reaches 1 | It is finite and above 0. |

- **Result:** type `number`, a number. One number: the slope, per length unit.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const result = m.f64.changeoverWeightDerivative(0.5, 1);
console.log(JSON.stringify(result));
```

```text
2.0322105370116343
```

- **Method:** Takes the exact slope of the same polynomial.

### `mutualHillRadius`

- **In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

- **Call:** `m.f64.mutualHillRadius(a1, a2, mu1, mu2, mu_central)`. For single precision use `m.f32.mutualHillRadius` with the same arguments. In TypeScript the declaration is `mutualHillRadius(a1: number, a2: number, mu1: number, mu2: number, mu_central: number): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `number` | length | the orbit sizes (semi-major axes) of the two bodies | Each is finite and above 0. |
| `a2` | `number` | length | the orbit sizes (semi-major axes) of the two bodies | Each is finite and above 0. |
| `mu1` | `number` | length³ per time² | the mass of each body times `G` | Each is finite and at least 0. |
| `mu2` | `number` | length³ per time² | the mass of each body times `G` | Each is finite and at least 0. |
| `mu_central` | `number` | length³ per time² | the mass of the central body times `G` | It is finite and above 0. |

- **Result:** type `number`, a number. One length.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const result = m.f64.mutualHillRadius(1, 1.5, 0.001, 0.002, 1);
console.log(JSON.stringify(result));
```

```text
0.125
```

- **Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

### `minFreeFallTime`

- **In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

- **Call:** `m.f64.minFreeFallTime(n, mu, pos)`. For single precision use `m.f32.minFreeFallTime` with the same arguments. In TypeScript the declaration is `minFreeFallTime(n: number, mu: Values, pos: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |

- **Result:** type `number`, a number. One time. It is 0 when two bodies sit at the same place.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const result = m.f64.minFreeFallTime(2, mu, pos);
console.log(JSON.stringify(result));
```

```text
0.9534625892455924
```

- **Method:** Takes the smallest pair time over all pairs with mass.

### `minCrossingTime`

- **In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

- **Call:** `m.f64.minCrossingTime(n, pos, vel)`. For single precision use `m.f32.minCrossingTime` with the same arguments. In TypeScript the declaration is `minCrossingTime(n: number, pos: Values, vel: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list holds at least one body. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `pos`. |

- **Result:** type `number`, a number. One time.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.minCrossingTime(2, pos, vel);
console.log(JSON.stringify(result));
```

```text
1
```

- **Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### `hillRadius`

- **In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

- **Call:** `m.f64.hillRadius(a, e, mu_body, mu_central)`. For single precision use `m.f32.hillRadius` with the same arguments. In TypeScript the declaration is `hillRadius(a: number, e: number, mu_body: number, mu_central: number): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | length | the orbit size (semi-major axis) | It is finite and above 0. |
| `e` | `number` | none | the orbit shape (eccentricity) | It is finite, at least 0 and below 1. |
| `mu_body` | `number` | length³ per time² | the body mass times `G` | It is finite and at least 0. |
| `mu_central` | `number` | length³ per time² | the central mass times `G` | It is finite and above 0. |

- **Result:** type `number`, a number. One length. It is 0 for a body with no mass.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or one is outside its range. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const result = m.f64.hillRadius(1, 0.1, 0.001, 1);
console.log(JSON.stringify(result));
```

```text
0.06240251469155712
```

- **Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### `virialRatio`

- **In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

- **Call:** `m.f64.virialRatio(n, softening, mu, pos, vel)`. For single precision use `m.f32.virialRatio` with the same arguments. In TypeScript the declaration is `virialRatio(n: number, softening: number, mu: Values, pos: Values, vel: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `softening` | `number` | length | a small length that keeps close pairs from giving huge forces | It is finite and at least 0. Use the same value for the whole run. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `number`, a number. One number without unit.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.virialRatio(2, 0, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
1
```

- **Method:** Divides twice the motion energy by the size of the pull energy.

### `pairSemiMajorAxis`

- **In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

- **Call:** `m.f64.pairSemiMajorAxis(mu_pair, dr, dv)`. For single precision use `m.f32.pairSemiMajorAxis` with the same arguments. In TypeScript the declaration is `pairSemiMajorAxis(mu_pair: number, dr: Values, dv: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `number` | length³ per time² | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dr` | `number[]`, `Float32Array` or `Float64Array` | none | the relative position of the two bodies | It is finite and not all zero. |
| `dv` | `number[]`, `Float32Array` or `Float64Array` | none | the relative velocity | It is finite. |

- **Result:** type `number`, a number. One length. It is positive for a bound pair and negative for a free pair.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Correct the input that `error.input` names. It throws `code` `no_value` when the inputs are valid but no finite result exists.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const dr = [1,  0,  0];
const dv = [0,  1,  0];
const result = m.f64.pairSemiMajorAxis(1.1, dr, dv);
console.log(JSON.stringify(result));
```

```text
0.9166666666666667
```

- **Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### `pairEccentricity`

- **In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

- **Call:** `m.f64.pairEccentricity(mu_pair, dr, dv)`. For single precision use `m.f32.pairEccentricity` with the same arguments. In TypeScript the declaration is `pairEccentricity(mu_pair: number, dr: Values, dv: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_pair` | `number` | length³ per time² | the gravity constant times the sum of the two masses | It is finite and above 0. |
| `dr` | `number[]`, `Float32Array` or `Float64Array` | none | the relative position of the two bodies | It is finite and not all zero. |
| `dv` | `number[]`, `Float32Array` or `Float64Array` | none | the relative velocity | It is finite. |

- **Result:** type `number`, a number. One number without unit.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, `mu_pair` is not above 0, or `dr` is zero. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const dr = [1,  0,  0];
const dv = [0,  1,  0];
const result = m.f64.pairEccentricity(1.1, dr, dv);
console.log(JSON.stringify(result));
```

```text
0.09090909090909098
```

- **Method:** Takes the length of the eccentricity vector of the pair.

### `minPairPeriod`

- **In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

- **Call:** `m.f64.minPairPeriod(n, mu, pos, vel)`. For single precision use `m.f32.minPairPeriod` with the same arguments. In TypeScript the declaration is `minPairPeriod(n: number, mu: Values, pos: Values, vel: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `mu` | `number[]`, `Float32Array` or `Float64Array` | length³ per time² | the mass of each body times the gravity constant `G`, in length³ per time² | Each value is finite and at least 0. The list holds at least one body. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body, in length units | Each part is finite. The list is as long as `mu`. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit | Each part is finite. The list is as long as `mu`. |

- **Result:** type `number`, a number. One time.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1,  0.1];
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.minPairPeriod(2, mu, pos, vel);
console.log(JSON.stringify(result));
```

```text
5.257759108750021
```

- **Method:** Computes the Kepler period of each bound pair and keeps the smallest.

Every function takes `f32` or `f64` numbers. A failure returns an `Error`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `kick`

- **In plain words:** Changes the velocities by the pull times a time step. It is the kick half of a step.

- **Call:** `m.f64.kick(n, h, vel, acc)`. For single precision use `m.f32.kick` with the same arguments. In TypeScript the declaration is `kick(n: number, h: number, vel: Values, acc: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `h` | `number` | time | the length of one time step, in time units | It is finite. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. |
| `acc` | `number[]`, `Float32Array` or `Float64Array` | length per time² | the acceleration of each body, one `[x, y, z]` triple for each body | Each part is finite. |

- **Result:** type `Vector`, an array of numbers. The new velocities.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const vel = [0,  0,  0,  0,  1,  0];
const acc = [0,  0,  0,  -1,  0,  0];
const result = m.f64.kick(2, 0.01, vel, acc);
console.log(JSON.stringify(result));
```

```text
[0,0,0,-0.01,1,0]
```

- **Method:** Adds `h` times the acceleration to each velocity.

### `drift`

- **In plain words:** Moves the positions by the velocity times a time step. It is the drift half of a step.

- **Call:** `m.f64.drift(n, h, pos, vel)`. For single precision use `m.f32.drift` with the same arguments. In TypeScript the declaration is `drift(n: number, h: number, pos: Values, vel: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | the number of bodies | At least 1. It equals the number of values in `mu`. |
| `h` | `number` | time | the length of one time step, in time units | It is finite. |
| `pos` | `number[]`, `Float32Array` or `Float64Array` | length | the position of each body, one `[x, y, z]` triple for each body | Each part is finite. |
| `vel` | `number[]`, `Float32Array` or `Float64Array` | length per time | the velocity of each body, one `[x, y, z]` triple for each body | Each part is finite. |

- **Result:** type `Vector`, an array of numbers. The new positions.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const pos = [0,  0,  0,  1,  0,  0];
const vel = [0,  0,  0,  0,  1,  0];
const result = m.f64.drift(2, 0.01, pos, vel);
console.log(JSON.stringify(result));
```

```text
[0,0,0,1,0.01,0]
```

- **Method:** Adds `h` times the velocity to each position.

### `add`

- **In plain words:** Adds two 3-part vectors.

- **Call:** `m.f64.add(a, b)`. For single precision use `m.f32.add` with the same arguments. In TypeScript the declaration is `add(a: Values, b: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]`, `Float32Array` or `Float64Array` | length | a vector with 3 finite values | none |
| `b` | `number[]`, `Float32Array` or `Float64Array` | none | a vector with 3 finite values | none |

- **Result:** type `Vector`, an array of numbers. The sum, 3 numbers.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const a = [1,  2,  3];
const b = [4,  5,  6];
const result = m.f64.add(a, b);
console.log(JSON.stringify(result));
```

```text
[5,7,9]
```

- **Method:** Adds the parts one by one.

### `sub`

- **In plain words:** Subtracts the second 3-part vector from the first.

- **Call:** `m.f64.sub(a, b)`. For single precision use `m.f32.sub` with the same arguments. In TypeScript the declaration is `sub(a: Values, b: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]`, `Float32Array` or `Float64Array` | length | a vector with 3 finite values | none |
| `b` | `number[]`, `Float32Array` or `Float64Array` | none | a vector with 3 finite values | none |

- **Result:** type `Vector`, an array of numbers. The difference, 3 numbers.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const a = [1,  2,  3];
const b = [4,  5,  6];
const result = m.f64.sub(a, b);
console.log(JSON.stringify(result));
```

```text
[-3,-3,-3]
```

- **Method:** Subtracts the parts one by one.

### `scale`

- **In plain words:** Multiplies a 3-part vector by one number.

- **Call:** `m.f64.scale(s, a)`. For single precision use `m.f32.scale` with the same arguments. In TypeScript the declaration is `scale(s: number, a: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | the factor | It is finite. |
| `a` | `number[]`, `Float32Array` or `Float64Array` | length | a vector with 3 finite values | none |

- **Result:** type `Vector`, an array of numbers. The scaled vector, 3 numbers.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const a = [1,  2,  3];
const result = m.f64.scale(2, a);
console.log(JSON.stringify(result));
```

```text
[2,4,6]
```

- **Method:** Multiplies each part by `s`.

### `dot`

- **In plain words:** Gives the dot product of two 3-part vectors.

- **Call:** `m.f64.dot(a, b)`. For single precision use `m.f32.dot` with the same arguments. In TypeScript the declaration is `dot(a: Values, b: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]`, `Float32Array` or `Float64Array` | length | a vector with 3 finite values | none |
| `b` | `number[]`, `Float32Array` or `Float64Array` | none | a vector with 3 finite values | none |

- **Result:** type `number`, a number. One number.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const a = [1,  2,  3];
const b = [4,  5,  6];
const result = m.f64.dot(a, b);
console.log(JSON.stringify(result));
```

```text
32
```

- **Method:** Adds the products of the matching parts.

### `cross`

- **In plain words:** Gives the cross product of two 3-part vectors.

- **Call:** `m.f64.cross(a, b)`. For single precision use `m.f32.cross` with the same arguments. In TypeScript the declaration is `cross(a: Values, b: Values): Vector;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]`, `Float32Array` or `Float64Array` | length | a vector with 3 finite values | none |
| `b` | `number[]`, `Float32Array` or `Float64Array` | none | a vector with 3 finite values | none |

- **Result:** type `Vector`, an array of numbers. The product vector, 3 numbers.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const a = [1,  2,  3];
const b = [4,  5,  6];
const result = m.f64.cross(a, b);
console.log(JSON.stringify(result));
```

```text
[-3,6,-3]
```

- **Method:** Uses the standard cross-product formula.

### `norm`

- **In plain words:** Gives the length of a 3-part vector.

- **Call:** `m.f64.norm(a)`. For single precision use `m.f32.norm` with the same arguments. In TypeScript the declaration is `norm(a: Values): number;`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]`, `Float32Array` or `Float64Array` | length | a vector with 3 finite values | none |

- **Result:** type `number`, a number. One number: the length.

- **Errors:** the function throws `NbodyError` with `code` `invalid_input` when this is true: a value is not finite, or an array has the wrong length. Correct the input that `error.input` names.

- **Example:**

```js
import { load } from "@ricemath/nbody";

const m = await load();
const a = [3,  4,  0];
const result = m.f64.norm(a);
console.log(JSON.stringify(result));
```

```text
5
```

- **Method:** Takes the square root of the sum of the squared parts.

## Errors

A bad input throws `NbodyError`. It extends `Error` and has these fields:

- `status`: the complete status code.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the argument that is wrong.
- `reason`: a short text, for example `a must be finite and above 0`.

The object `STATUS` has these values: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100. An unknown function name or a wrong argument count gives `BAD_CALL`. A panic in the module is a `WebAssembly.RuntimeError`, not an `NbodyError`.

## Number types

The plain functions take JavaScript `number` values. `f64` computes with 64-bit floats;
`f32` computes with 32-bit floats. Counts such as `n` and `steps` remain ordinary integers.
Use the same units throughout a call.

Add `F32` to an existing name to round every real input with `Math.fround`, compute in
single precision, and return single-precision values. This also rounds the elements of arrays.
A non-finite input or result, or a value outside the finite f32 range, throws `NbodyError`.

Add `Ratio` to take integers as `bigint`, or fractions as `{ num, den }` with bigint parts.
You can mix them, including inside arrays. Each part must fit a signed 64-bit integer.
The denominator cannot be zero. An integral value that cannot be held exactly as a JavaScript
number throws `NbodyError`; for example `9007199254740993n` (2^53 + 1) is rejected.
These registered forms give rounded numeric results, using the precision of their namespace.
They do not promise an exact fraction result. `Ratio` also supplies the integer form;
there is no separate integer suffix. Inputs are converted in JavaScript before the existing
binding copies them; the library needs no additional work allocation.

```js
import { load } from "@ricemath/nbody";

const m = await load();
console.log(m.f64.changeoverWeight(1, 1));
console.log(m.f64.changeoverWeightF32(1, 1));
console.log(m.f64.changeoverWeightRatio(1n, 1n));
console.log(m.f64.changeoverWeightRatio({ num: 1n, den: 2n }, 1n));
```

```text
1
1
1
0.5
```

The number-forms register has no ratio or integer form for `closestPair`, `minCrossingTime`,
`kick`, `drift`, `toHenon`, `add`, `sub`, `dot`, `cross` or `norm`: their native signatures
use vector or mutable slice parameters without a registered ratio conversion (the stages
also have a unit result). Their F32 forms remain available. `toPhysical` and `fromPhysical`
have no rows in the register, so they keep their existing precision namespaces only.
The native batch functions `changeover_weight_batch`, `changeover_weight_derivative_batch`
and `pair_semi_major_axis_batch` have no plain JavaScript binding: the existing slot interface
cannot carry their per-lane result and error arrays. Thus they have no number forms here.

## Uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

Plain calls do not change. The signature, the type hints, the error messages, the result type and the result bits are the same as before, and no argument is new.

To add an uncertainty, replace a number by a record `{ value, stdDev }`. You can mix records and plain numbers. A plain number is an exact input (`stdDev` 0). The next program makes the plain call and the uncertain call side by side for `hillRadius`.

```js
import { load } from "@ricemath/nbody";

const m = await load();
const plain = m.f64.hillRadius(1, 0.1, 0.001, 1);
const measured = m.f64.hillRadius({ value: 1, stdDev: 0.01 }, 0.1, 0.001, 1);
console.log(plain);
console.log(measured.value, measured.stdDev);
```

```text
0.06240251469155712
0.06240251469155712 0.0006240251469155712
```

- The `value` of the uncertain result has the same bits as the plain result.
- The result has `value`, `stdDev` and `gradient` (the partial derivative for each input, in the order of the plain function). The record is `{ value, stdDev, gradient, warnings }`.
- The inputs count as independent. If they are not, use `gradient` with your own correlation matrix: the variance is the sum over i and j of `gradient[i] * gradient[j] * u[i] * u[j] * r[i][j]`, with `u` the standard deviations and `r` the correlations.
- `stdDev` has the unit of its input. For a temperature it is a difference. A `stdDev` that is negative, infinite or NaN throws an `NbodyError` that names `std_dev`.
- When an input plus or minus 2 standard deviations leaves its range, the result is complete, `warnings` has `near_limit: <input>` and the call also runs `console.warn`. A nominal value outside the range is an error, as in the plain call.
- An output of `units.f64.henon` that cannot be given is `null`, and `unavailable` maps its name to the reason. A function with one output, or with no output left, throws an error.
- An `Uncertain` object of the RiceMath uncertain library throws an error, because its correlations would be lost. Pass `{ value, stdDev }`.
- Functions: `hillRadius`, `changeoverWeight`, `changeoverWeightDerivative`, `mutualHillRadius` and `units.f64.henon`.

## Accuracy

The Rust core was compared with reference values that were worked out with 60 digits of precision, and with numpy and SciPy results for the trajectory checks. The [validation report](https://github.com/ricemath/ricemath-nbody/blob/main/docs/validation-report.json) lists the compared cases of each function that has reference rows. Its errors are in units of `eps * scale` (`eps` is the rounding step of the number type, `scale` is the size of the result). The largest ones are for the integrators. High-order steps can have large rounding errors in sensitive systems. The checks measure agreement with the stated formulas. They do not measure long-run energy conservation or speed. This module gives the same bits as native Rust for the recorded test cases, including `f32` rounding, error statuses and NaN bits.

## Release notes

- Unreleased: the page of each function in this document. No change to the code.
- 0.1.1 (2026-12-11): the npm package `@ricemath/nbody` 0.1.1. It uses version 0.1.1 of the library. Fixes to the package files and the documentation.
- 0.1.0 (2026-12-08): first release of the Rust core on crates.io. The functions of the core are the base of this package.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-nbody/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue: https://github.com/ricemath/ricemath-nbody/issues

## Technical notes

- The wrapper has no numeric dispatch table. The module does all the work, and both precision objects have identical members.
- A list of arguments can hold at most 16,777,216 values. Use one module instance for each thread.
- The packaged `nbody.wasm` file comes from the `wasm/` crate of the repository. All functions, argument slots and error kinds are in [docs/wasm.md](https://github.com/ricemath/ricemath-nbody/blob/main/docs/wasm.md).
- Licence: MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
