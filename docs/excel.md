# Excel add-in (Office.js custom functions)

The add-in puts the N-body functions into Excel as custom functions in the namespace `NBODY`.
Each function calls the WebAssembly module of [docs/wasm.md](wasm.md) in the browser runtime of Excel.

## Status

Nothing is published: no AppSource listing and no npm package. The add-in is built and sideloaded
locally. An XLL add-in chain follows in a later row.

## Functions

Every function is `=NBODY.<ID>(...)`. Calculation is in double precision only (f64); there is no
f32 variant. Vector arguments are ranges with three components per body, read in row-major order.
Vector results are columns, or one row for records. Units are the units of the caller (L for length,
t for time); the functions are scale free. The Rust function checks every range.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `NBODY.KICK` | vel: Velocities in L/t; finite values, matching acc length, three components per body; acc: Accelerations in L/t^2; finite values, matching vel length; h: Signed finite interval in t | `stages::kick` |
| `NBODY.DRIFT` | pos: Positions in L; finite values, matching vel length, three components per body; vel: Velocities in L/t; finite values, matching pos length; h: Signed finite interval in t | `stages::drift` |
| `NBODY.ADD` | a: Three components in the same units as b; no checked range; b: Three components in the same units as a; no checked range | `vector::add` |
| `NBODY.SUB` | a: Three components in the same units as b; no checked range; b: Three components in the same units as a; no checked range | `vector::sub` |
| `NBODY.SCALE` | s: Scalar; no checked range, in scalar units; a: Three components; no checked range, in input units | `vector::scale` |
| `NBODY.DOT` | a: Three components; no checked range, in input units; b: Three components; no checked range, in input units | `vector::dot` |
| `NBODY.CROSS` | a: Three components; no checked range, in input units; b: Three components; no checked range, in input units | `vector::cross` |
| `NBODY.NORM` | a: Three components; no checked range, in input units | `vector::norm` |
| `NBODY.CLOSEST_PAIR` | pos: Finite positions in L; at least two bodies, three components each | `encounter::closest_pair` |
| `NBODY.LINEAR_CLOSEST_APPROACH` | r1: Finite position in L; three components; v1: Finite velocity in L/t; three components; r2: Finite position in L; three components; v2: Finite velocity in L/t; three components; dt: Finite search duration in t, at least zero | `encounter::linear_closest_approach` |
| `NBODY.LINEAR_COLLISION_TIME` | r1: Finite position in L; three components; v1: Finite velocity in L/t; three components; r2: Finite position in L; three components; v2: Finite velocity in L/t; three components; radius_sum: Finite sum of radii in L, at least zero; dt: Finite search duration in t, at least zero | `encounter::linear_collision_time` |
| `NBODY.MERGE_PAIR` | mu1: Finite nonnegative G times mass in L^3/t^2; total must be positive; r1: Finite position in L; three components; v1: Finite velocity in L/t; three components; mu2: Finite nonnegative G times mass in L^3/t^2; total must be positive; r2: Finite position in L; three components; v2: Finite velocity in L/t; three components | `encounter::merge_pair` |
| `NBODY.CHANGEOVER_WEIGHT` | r: Finite separation in L, at least zero; r_crit: Finite critical radius in L, greater than zero | `encounter::changeover_weight` |
| `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE` | r: Finite separation in L, at least zero; r_crit: Finite critical radius in L, greater than zero | `encounter::changeover_weight_derivative` |
| `NBODY.MUTUAL_HILL_RADIUS` | a1: Finite positive semimajor axis in L; a2: Finite positive semimajor axis in L; mu1: Finite nonnegative G times mass in L^3/t^2; mu2: Finite nonnegative G times mass in L^3/t^2; mu_central: Finite positive G times mass in L^3/t^2 | `encounter::mutual_hill_radius` |
| `NBODY.ACCELERATIONS` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; softening: Finite Plummer length in L, at least zero; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored | `gravity::accelerations` |
| `NBODY.ENERGY` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; softening: Finite Plummer length in L, at least zero | `gravity::energy` |
| `NBODY.YOSHIDA4` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `composition::yoshida4` |
| `NBODY.TRIPLE_JUMP6` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `composition::triple_jump6` |
| `NBODY.TRIPLE_JUMP8` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `composition::triple_jump8` |
| `NBODY.SUZUKI4` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `composition::suzuki4` |
| `NBODY.SUZUKI6` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite Plummer length in L, at least zero; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `composition::suzuki6` |
| `NBODY.MOMENTUM` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; vel: Finite velocities in L/t; three components per body, matching mu | `invariants::momentum` |
| `NBODY.ANGULAR_MOMENTUM` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu | `invariants::angular_momentum` |
| `NBODY.CENTER_OF_MASS` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu | `invariants::center_of_mass` |
| `NBODY.TO_CENTER_OF_MASS_FRAME` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu | `invariants::to_center_of_mass_frame` |
| `NBODY.MOMENT_OF_INERTIA` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu | `invariants::moment_of_inertia` |
| `NBODY.MOMENT_OF_INERTIA_RATE` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu | `invariants::moment_of_inertia_rate` |
| `NBODY.INERTIA_TENSOR` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. Total must be positive; pos: Finite positions in L; three components per body, matching mu | `invariants::inertia_tensor` |
| `NBODY.TO_JACOBI` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; out_pos: Output positions in L; three components per body; contents ignored; out_vel: Output velocities in L/t; three components per body; contents ignored | `jacobi::to_jacobi` |
| `NBODY.FROM_JACOBI` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; out_pos: Output positions in L; three components per body; contents ignored; out_vel: Output velocities in L/t; three components per body; contents ignored | `jacobi::from_jacobi` |
| `NBODY.KEPLER_DRIFT` | gm: Finite positive gravitational parameter in L^3/t^2; pos: Three finite components in L; nonzero position; vel: Three finite components in L/t; dt: Signed finite interval in t; zero allowed | `jacobi::kepler_drift` |
| `NBODY.LEAPFROG_KDK` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite nonnegative Plummer length in L; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `leapfrog::leapfrog_kdk` |
| `NBODY.LEAPFROG_DKD` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; softening: Finite nonnegative Plummer length in L; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `leapfrog::leapfrog_dkd` |
| `NBODY.WISDOM_HOLMAN` | mu: Nonempty finite nonnegative G times masses in L^3/t^2. First mass must be positive; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; jpos: Jacobi workspace in L; three components per body, contents unspecified; jvel: Jacobi workspace in L/t; three components per body, contents unspecified; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `jacobi::wisdom_holman` |
| `NBODY.LEAPFROG_KDK_COMPENSATED` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; acc: Work accelerations in L/t^2; three components per body, matching mu; initial values ignored; corr: Finite corrections: 3n position values (L), then 3n velocity values (L/t); initialize to zero, retain across calls; softening: Finite nonnegative Plummer length in L; dt: Signed finite step size in t; zero allowed; steps: Dimensionless whole count in [0, 4294967295], checked before integration | `leapfrog::leapfrog_kdk_compensated` |
| `NBODY.MIN_FREE_FALL_TIME` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu | `timescales::min_free_fall_time` |
| `NBODY.MIN_CROSSING_TIME` | pos: Nonempty finite positions in L; three components per body; vel: Finite velocities in L/t; three components per body, matching pos | `timescales::min_crossing_time` |
| `NBODY.HILL_RADIUS` | a: Finite positive semimajor axis in L; e: Finite dimensionless eccentricity in [0, 1); mu_body: Finite nonnegative G times mass in L^3/t^2; mu_central: Finite positive G times mass in L^3/t^2 | `timescales::hill_radius` |
| `NBODY.VIRIAL_RATIO` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching mu; softening: Finite nonnegative Plummer length in L | `timescales::virial_ratio` |
| `NBODY.PAIR_SEMI_MAJOR_AXIS` | mu_pair: Finite positive total G times mass in L^3/t^2; dr: Three finite relative position components in L; nonzero; dv: Three finite relative velocity components in L/t | `timescales::pair_semi_major_axis` |
| `NBODY.PAIR_ECCENTRICITY` | mu_pair: Finite positive total G times mass in L^3/t^2; dr: Three finite relative position components in L; nonzero; dv: Three finite relative velocity components in L/t | `timescales::pair_eccentricity` |
| `NBODY.MIN_PAIR_PERIOD` | mu: Nonempty finite nonnegative G times masses in L^3/t^2; pos: Finite positions in L; three components per body, matching mu; vel: Finite velocities in L/t; three components per body, matching pos | `timescales::min_pair_period` |

## Errors

The Rust status of a failed call maps to an Excel error cell:

| Rust status | Excel error |
|---|---|
| invalid input, no value | `#NUM!` |
| any other status | `#VALUE!` |

The hover message of the cell is the text of the wrapper error: the name of the input, a colon and
the reason, for example `a must be finite and above 0`.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module once and
  associates every function name with its handler.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`
  (`@customfunction`, `@param`, `@returns`). The gate checks that the file is current.
- The handlers flatten the ranges and call the wrapper `wasm/js/nbody.js`. The wasm module wraps the
  Rust functions named in the table above.

## Build and sideload

These are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel: Insert > Add-ins > Upload My Add-in, and select the built manifest.

The online `office-addin-manifest validate` is an owner check; the gate does not run it.

## Lint and tests

The gate runs these steps on the Excel files:

- `node excel/tools/addin.mjs functions-json --check` and `check-manifest`.
- `tsc` with strict options, `eslint --max-warnings 0` and `prettier --check`.
- `node --experimental-strip-types --test excel/tests/*.test.ts`; no Excel is needed.

The host tool prefix is installed with:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception to a lint rule needs a reason on the same line:
`// eslint-disable-next-line <rule> -- <reason>`. Other forms fail the gate.

## Example

Source: [excel/examples/example.ts](../excel/examples/example.ts). It prints the cells that an Excel
user sees. Run from the repository root after building the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_nbody_wasm.wasm
```

`docs.test.ts` runs the example and compares its output with the following block.

<!-- expected output of excel/examples/example.ts -->
```text
=NBODY.NORM(A1:C1) -> 13
=NBODY.ENERGY(D1:D2, A2:F2, A3:F3, 0) -> -0.05
=NBODY.HILL_RADIUS(1, 0.1, 0.001, 1) -> 0.0624025146916
=NBODY.CLOSEST_PAIR(A2:I2) -> 0 1 1
=NBODY.CHANGEOVER_WEIGHT(0.5, 1) -> 0.396687496825
=NBODY.HILL_RADIUS(-1, 0.1, 0.001, 1) -> #NUM! (a: must be finite and above 0)
=NBODY.ADD(A1:B1, A1:C1) -> #VALUE! (too few values)
```

The source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/nbody.js";
import { setEngine } from "../src/engine.ts";
import {
  add,
  changeover_weight,
  closest_pair,
  energy,
  hill_radius,
  norm,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

/** Show a number with 12 significant digits, as a wide Excel cell does. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** Show a result or the error cell with its hover message. */
function cell(formula: string, run: () => number | number[][]): string {
  try {
    const value = run();
    const cells = typeof value === "number" ? [value] : value.flat();
    return `${formula} -> ${cells.map(show).join(" ")}`;
  } catch (error: unknown) {
    const code = (error as { code?: unknown }).code;
    const message = error instanceof Error ? error.message : String(error);
    return `${formula} -> ${String(code)} (${message})`;
  }
}

const mu = [[1], [0.1]];
const pos = [[0, 0, 0, 1, 0, 0]];
const vel = [[0, 0, 0, 0, 1, 0]];

const lines = [
  cell("=NBODY.NORM(A1:C1)", () => norm([[3, 4, 12]])),
  cell("=NBODY.ENERGY(D1:D2, A2:F2, A3:F3, 0)", () => energy(mu, pos, vel, 0)),
  cell("=NBODY.HILL_RADIUS(1, 0.1, 0.001, 1)", () => hill_radius(1, 0.1, 0.001, 1)),
  cell("=NBODY.CLOSEST_PAIR(A2:I2)", () => closest_pair([[0, 0, 0, 1, 0, 0, 0, 3, 0]])),
  cell("=NBODY.CHANGEOVER_WEIGHT(0.5, 1)", () => changeover_weight(0.5, 1)),
  cell("=NBODY.HILL_RADIUS(-1, 0.1, 0.001, 1)", () => hill_radius(-1, 0.1, 0.001, 1)),
  cell("=NBODY.ADD(A1:B1, A1:C1)", () => add([[1, 2]], [[1, 2, 3]])),
];

console.log(lines.join("\n"));
```
