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
