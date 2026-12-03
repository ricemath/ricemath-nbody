# WebAssembly module and JavaScript wrapper

## Status

| Part | Scope | Status |
|---|---|---|
| 1 | Workspace crate, module ABI, stages, vectors, encounters, gravity and compositions | done |
| 2 | Remaining numbered calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate integration, types check and fixture replay | done |
| 5 | Wrapper documentation and example | done |

## Build

The module is not published. The owner installs the target once:

```sh
rustup target add wasm32-unknown-unknown
```

Build from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-nbody-wasm
```

The artifact is `target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm`.
The native Rust interface also exposes `call<T: Float>`
for testing against direct core calls.

## Use from Node

Use Node 22 or later. From the repository root, load the built bytes:

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/nbody.js";

const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm"));
console.log(m.f64.norm([3, 4, 0]));
```

Save this in an `.mjs` file at the repository root, or pass it on standard input
to `node --input-type=module`. Use `m.f64` or `m.f32` for the named members
listed below. See [Example](#example) for a runnable script and its output.

## Rules

- Use one module instance per thread. Each instance owns a single argument list,
  result list and error record; finish each call before starting another.
- The WebAssembly import list is empty (`[]`); no host functions, WASI or imported
  memory are required. `load` instantiates the module with `{}` and does no fetching.
- `f32` rounds floating inputs to f32 inside the module, computes in f32, then
  widens results to JavaScript numbers (f64). Counts remain integers.
- A flat argument list may contain at most 16,777,216 values, including counts
  and scalars. Larger lists fail with status 100 (`bad_call`). This is a value
  count, not a body count; available linear memory can impose a lower limit.
- A panic traps as a `WebAssembly.RuntimeError`; it is not a caught `NbodyError`.
- The JavaScript package is private (`"private": true`) and is not published.
  Use the wrapper and built module from this checkout; no npm install is needed.

## Module ABI

All addresses are unsigned 32-bit byte offsets into exported `memory`.
Argument and result slots are little-endian f64 values, including for the f32
entry point. That entry point rounds each floating input to f32 and widens each
floating result to f64. Counts and step counts remain integers.

| Export | Arguments | Return |
|---|---|---|
| `rm_nbody_wasm_args` | `count: u32` | Argument address, or 0 if count exceeds 16777216 |
| `rm_nbody_wasm_call` | `function: u32` | `status: i32`, f64 computation |
| `rm_nbody_wasm_call_f32` | `function: u32` | `status: i32`, f32 computation |
| `rm_nbody_wasm_result_ptr` | None | Result address |
| `rm_nbody_wasm_result_len` | None | Result slot count |
| `rm_nbody_wasm_error_ptr` | None | Detail record address |
| `rm_nbody_wasm_function_count` | None | 43 |
| `rm_nbody_wasm_function_name` | `function: u32` | NUL-terminated name address, or 0 for unknown number |
| `rm_nbody_wasm_status_name` | `status: i32` | NUL-terminated status name address |
| `rm_nbody_wasm_version` | None | NUL-terminated version address |

Call order:

1. Call `rm_nbody_wasm_args(count)` to allocate and zero the argument list.
2. Obtain a view of the current `memory.buffer` and write the argument slots.
3. Call one computation entry point with a function number from the table below.
4. Read status, then the result list on success or the detail record on failure.

Allocation or computation can grow memory. Refresh JavaScript views after either
operation. Copy results before another call replaces them. Argument allocation
replaces the previous argument list. Computation replaces results and details.
The module keeps one argument list, result list and detail record per thread.

### Record layout and status codes

The error record is the C library's `RmNbodyErrorDetail`, 208 bytes with 8-byte
alignment. Integer fields and floating fields are little-endian.

| Byte offset | Type | Field |
|---|---|---|
| 0 | i32 | code |
| 4 | u32 | set |
| 8 | u64 | expected |
| 16 | u64 | found |
| 24 | u64 | index |
| 32 | f64 | expected_value |
| 40 | f64 | found_value |
| 48 | char[32] | field, NUL-terminated UTF-8 |
| 80 | char[128] | reason, NUL-terminated UTF-8 |

The `set` bits 1, 2, 4, 8 and 16 mark valid `expected`, `found`, `index`,
`expected_value` and `found_value` fields, respectively. Read u64 fields as
JavaScript BigInt values to preserve all bits.

Status 0 means success and clears the detail record. Status 100
(`RM_NBODY_WASM_BAD_CALL`, name `bad_call`) means a wrong argument count, an
unknown function number, an invalid integer count, or an argument
list longer than 16777216 values. A failure leaves an empty result list.
Core errors use the C library's status and detail conversion: the status is
`kind + 256 * (k + 1)` when C argument position `k` is identified, or `kind`
otherwise. See [C status codes](c-api.md#status-codes-and-outputs).
The `field` identifies the core argument; `reason` describes the error.
Stages and vector functions have no fallible core return value.

### Function numbers and lists

Numbers 0–18 follow the current C export order. Numbers 19–42 append missing
functions in root re-export order. All 43 numbered calls are implemented.

`a`, `b`, `r1`, `v1`, `r2`, `v2`, `dr` and `dv` each denote three consecutive
slots. For `kepler_drift`, `pos` and `vel` each have three slots.
`n` is the common body count; `mu` has n slots and `pos`, `vel`, `acc` each
have 3n slots, in body order and x, y, z order. `jpos`, `jvel`, `pos_c`
and `vel_c` also have 3n slots. The compensated call represents `corr` as
`pos_c`, then `vel_c`. Work arrays are inputs and their final values are results.
Jacobi output arrays are allocated by the module; they are not argument slots.
Slice calls put n first, then scalar arguments, then arrays as shown. `steps` is a whole number in the
u32 range. Indices in this part fit in numeric f64 slots. Future integers
wider than 53 bits use their bit pattern in an f64 slot, decoded as BigInt.

| Number | Function | JavaScript | Argument slots | Result slots |
|---|---|---|---|---|
| 0 | accelerations | `accelerations` | n, softening, mu, pos | acc |
| 1 | energy | `energy` | n, softening, mu, pos, vel | energy |
| 2 | momentum | `momentum` | n, mu, vel | vector |
| 3 | angular_momentum | `angularMomentum` | n, mu, pos, vel | vector |
| 4 | center_of_mass | `centerOfMass` | n, mu, pos, vel | center position, center velocity |
| 5 | to_center_of_mass_frame | `toCenterOfMassFrame` | n, mu, pos, vel | pos, vel |
| 6 | min_free_fall_time | `minFreeFallTime` | n, mu, pos | scalar |
| 7 | min_crossing_time | `minCrossingTime` | n, pos, vel | scalar |
| 8 | hill_radius | `hillRadius` | a, e, mu_body, mu_central | scalar |
| 9 | virial_ratio | `virialRatio` | n, softening, mu, pos, vel | scalar |
| 10 | leapfrog_kdk | `leapfrogKdk` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 11 | leapfrog_dkd | `leapfrogDkd` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 12 | yoshida4 | `yoshida4` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 13 | triple_jump6 | `tripleJump6` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 14 | triple_jump8 | `tripleJump8` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 15 | to_jacobi | `toJacobi` | n, mu, pos, vel | out_pos, out_vel |
| 16 | from_jacobi | `fromJacobi` | n, mu, pos, vel | out_pos, out_vel |
| 17 | closest_pair | `closestPair` | n, pos | i, j, distance |
| 18 | linear_closest_approach | `linearClosestApproach` | r1, v1, r2, v2, dt | time, distance |
| 19 | kick | `kick` | n, h, vel, acc | vel |
| 20 | drift | `drift` | n, h, pos, vel | pos |
| 21 | add | `add` | a, b | vector |
| 22 | sub | `sub` | a, b | vector |
| 23 | scale | `scale` | s, a | vector |
| 24 | dot | `dot` | a, b | scalar |
| 25 | cross | `cross` | a, b | vector |
| 26 | norm | `norm` | a | scalar |
| 27 | linear_collision_time | `linearCollisionTime` | r1, v1, r2, v2, radius_sum, dt | time, or empty for None |
| 28 | merge_pair | `mergePair` | mu1, r1, v1, mu2, r2, v2 | mu, position vector, velocity vector |
| 29 | changeover_weight | `changeoverWeight` | r, r_crit | scalar |
| 30 | changeover_weight_derivative | `changeoverWeightDerivative` | r, r_crit | scalar |
| 31 | mutual_hill_radius | `mutualHillRadius` | a1, a2, mu1, mu2, mu_central | scalar |
| 32 | suzuki4 | `suzuki4` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 33 | suzuki6 | `suzuki6` | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 34 | moment_of_inertia | `momentOfInertia` | n, mu, pos | scalar |
| 35 | moment_of_inertia_rate | `momentOfInertiaRate` | n, mu, pos, vel | scalar |
| 36 | inertia_tensor | `inertiaTensor` | n, mu, pos | tensor (9 slots, row order) |
| 37 | kepler_drift | `keplerDrift` | gm, dt, pos, vel | pos, vel |
| 38 | wisdom_holman | `wisdomHolman` | n, dt, steps, mu, pos, vel, acc, jpos, jvel | pos, vel, acc, jpos, jvel |
| 39 | leapfrog_kdk_compensated | `leapfrogKdkCompensated` | n, softening, dt, steps, mu, pos, vel, acc, pos_c, vel_c | pos, vel, acc, pos_c, vel_c |
| 40 | pair_semi_major_axis | `pairSemiMajorAxis` | mu_pair, dr, dv | scalar |
| 41 | pair_eccentricity | `pairEccentricity` | mu_pair, dr, dv | scalar |
| 42 | min_pair_period | `minPairPeriod` | n, mu, pos, vel | scalar |

## JavaScript wrapper

`wasm/js/nbody.js` is an ES module for Node 22 and browsers. Exports are `STATUS`,
`NbodyError`, and `load(source)`. The private package has no dependencies or scripts.
`nbody.d.ts` supplies hand-written declarations and type-only result exports.

`load` accepts an ArrayBuffer, typed array (including Node Buffer), DataView, or
compiled WebAssembly.Module. It performs no network request. Its frozen return
object has exactly `version`, `exports`, `functionNames`, `f64`, and `f32`.
`exports` is the raw module interface; `functionNames` supplies function numbers.
The wrapper has no numeric dispatch table. Both precision objects have identical members.

### Member table

The JavaScript column above lists every named member. Arguments follow that table,
passed separately, including `n`. Vectors and body arrays are flat number arrays,
Float32Arrays, or Float64Arrays, in body order then x, y, z order. Inputs are copied
and never changed. The f32 entry rounds floating inputs inside the module.

`call(name, args)` accepts a module name and one flat argument list, returning a
copied number array. Named members return numbers for scalars, frozen arrays for
vectors and body arrays, nine tensor slots in row order, and `null` for an absent
collision time. Multi-field results are frozen objects with frozen array fields:

| Members | Result fields |
|---|---|
| centerOfMass, toCenterOfMassFrame, keplerDrift | pos, vel |
| toJacobi, fromJacobi | out_pos, out_vel |
| leapfrogKdk, leapfrogDkd, yoshida4, tripleJump6, tripleJump8, suzuki4, suzuki6 | pos, vel, acc |
| wisdomHolman | pos, vel, acc, jpos, jvel |
| leapfrogKdkCompensated | pos, vel, acc, pos_c, vel_c |
| closestPair | i, j, distance |
| linearClosestApproach | time, distance |
| mergePair | mu, pos, vel |

Names describe the corresponding Rust tuples or output arguments; the current
core has no result structs. Results survive subsequent calls and memory growth.
The wrapper refreshes views after export calls that can grow memory.

`NbodyError extends Error` exposes `status` (complete C code), `code` (module status
name), `input` (detail field), and `reason`. Frozen `STATUS` contains the six C kinds
plus `BAD_CALL: 100`. An unknown name throws status 100 before any export call.
The raw ABI exposes the remaining detail fields.

After building, run this example from the repository root using
`node --input-type=module` with the JavaScript on standard input:

```js
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { load, NbodyError } from "./wasm/js/nbody.js";
const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm"));
console.log(m.version, m.f64.norm([3, 4, 0]), m.f32.dot([1, 2, 3], [4, 5, 6]));
// 0.1.0 5 32
assert.throws(() => m.f64.hillRadius(-1, 0, 1, 1), e =>
  e instanceof NbodyError && e.status === 257 && e.code === "invalid_input" && e.input === "a");
assert.throws(() => m.f64.call("missing", []), e => e instanceof NbodyError && e.status === 100);
const declarations = readFileSync("wasm/js/nbody.d.ts", "utf8");
const body = declarations.match(/export interface Functions \{([\s\S]*?)\n\}/)[1];
const names = [...body.matchAll(/^  (\w+)\(/gm)].map(match => match[1]);
assert.deepEqual(names.sort(), Object.keys(m.f64).sort());
console.log("error statuses 257 and 100; declaration parity: 44 members");
```

For error checks, call `m.f64.hillRadius(-1, 0, 1, 1)` and
`m.f64.call("missing", [])` inside try/catch. They throw statuses 257
(`invalid_input`, input `a`) and 100 (`bad_call`), respectively.
Declaration parity compares method names in `interface Functions` with
`Object.keys(m.f64)`: both contain 44 members, including `call`.


## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. Its WebAssembly step builds the release module,
checks JavaScript value exports and TypeScript declarations, and compares native
Rust results with Node results, including f32 rounding, error statuses, detail
fields and NaN bits. The module must have no imports. Missing function coverage
and an incorrect `END` count fail the replay. Three named methods are also
compared with `call`.

The native example includes all 18 fixture tables and the systems table directly.
It currently emits 8,249 fixture calls and 16 stage/vector calls derived from a
generated system, covering all 43 function numbers. It reports 136 omitted rows:
these describe unequal slice lengths that the single-count ABI cannot express,
or inputs constructed only in the Rust tests. Those omissions limit this proof;
it does not claim to replay those rows. The core Rust tests still check them.

The step prints `types check:` and `wasm replay:` on success. Without Node or
`wasm32-unknown-unknown`, it prints `SKIPPED:` and the remaining gate checks run.
No package dependency or fixture regeneration is needed.
