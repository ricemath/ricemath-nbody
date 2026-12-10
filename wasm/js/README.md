# @ricemath/nbody

This package calculates gravitational N-body quantities: energies, momenta, accelerations, time scales, encounter data, orbit conversions and time steps. Every number comes from the packaged `nbody.wasm` file. The JavaScript wrapper only copies the arguments and the results.

## Install

```sh
npm install @ricemath/nbody
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { load } from "@ricemath/nbody";

const m = await load();
const mu = [1, 0.1];
const pos = [0, 0, 0, 1, 0, 0];
const vel = [0, 0, 0, 0, 1, 0];

console.log("energy", m.f64.energy(2, 0, mu, pos, vel)); // energy -0.05
console.log("angularMomentum", ...m.f64.angularMomentum(2, mu, pos, vel)); // angularMomentum 0 0 0.1
console.log("norm_f32", m.f32.norm([3, 4, 0])); // norm_f32 5
```

## Example (browser)

`load()` with no argument fetches the `nbody.wasm` file next to `nbody.js`.
Some bundlers move the file. In that case, pass the bytes or a compiled module:

```js
import { load } from "@ricemath/nbody";

const bytes = await (await fetch("/assets/nbody.wasm")).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
```

`load` accepts an `ArrayBuffer`, a typed array, a `DataView` or a `WebAssembly.Module`.

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. The objects `f64` and `f32` have the same members. Arguments are passed separately, including the body count `n`. Vectors are flat arrays in body order, then x, y, z order.

| Function or group | What it does |
|---|---|
| `call(name, args)` | Calls a module function by name with one flat argument list. |
| `accelerations` | Gravitational acceleration of each body. |
| `energy`, `virialRatio` | Total energy and virial ratio. |
| `momentum`, `angularMomentum` | Linear and angular momentum. |
| `centerOfMass`, `toCenterOfMassFrame` | Centre of mass, and a shift to its frame. |
| `momentOfInertia`, `momentOfInertiaRate`, `inertiaTensor` | Moment of inertia, its rate and the tensor. |
| `minFreeFallTime`, `minCrossingTime`, `minPairPeriod` | Shortest time scales of the system. |
| `hillRadius`, `mutualHillRadius` | Hill radius of one body, and mutual Hill radius of two bodies. |
| `pairSemiMajorAxis`, `pairEccentricity` | Orbit elements of one pair. |
| `leapfrogKdk`, `leapfrogDkd`, `leapfrogKdkCompensated` | Leapfrog steps. |
| `yoshida4`, `tripleJump6`, `tripleJump8`, `suzuki4`, `suzuki6` | Higher-order steps. |
| `wisdomHolman`, `keplerDrift` | Wisdom-Holman step and Kepler drift. |
| `kick`, `drift` | The kick and the drift parts of a step. |
| `toJacobi`, `fromJacobi` | Jacobi coordinate conversion. |
| `closestPair`, `linearClosestApproach`, `linearCollisionTime` | Encounter search and timing. |
| `mergePair` | Merge of two bodies. |
| `changeoverWeight`, `changeoverWeightDerivative` | Changeover function and its derivative. |
| `add`, `sub`, `scale`, `dot`, `cross`, `norm` | Vector operations. |

The exports `STATUS`, `NbodyError` and `load` come from the package. The file `nbody.d.ts` has the types.

## Errors

A bad input throws `NbodyError`. It extends `Error` and has these fields:

- `status`: the complete status code.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the argument that is wrong.
- `reason`: a short text, for example `a must be finite and above 0`.

The object `STATUS` has these values: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100. An unknown function name or a wrong argument count gives `BAD_CALL`. A panic in the module is a `WebAssembly.RuntimeError`, not an `NbodyError`.

## Numbers and accuracy

All numbers are JavaScript numbers. The `f64` members compute in 64-bit floats. The `f32` members round the inputs to 32-bit floats, compute in 32-bit floats and widen the results. Counts are integers. The functions have no unit system: use one consistent set of units for all inputs. The mass inputs are the products `mu = G * m`.

Native Rust and this module give the same bits for the recorded test cases, including `f32` rounding, error statuses and NaN bits. A list of arguments can hold at most 16,777,216 values. Use one module instance for each thread.

## Documentation

All functions, argument slots and error kinds: https://github.com/ricemath/ricemath-nbody/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
