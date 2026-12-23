// Uncertain calls of the module: bits of the plain value, the reference rows, warnings and errors.
// Usage: node uncertain.mjs <module.wasm> <tests/data/uncertain_reference.tsv>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, NbodyError } from "../js/nbody.js";

const [wasmPath, tsvPath] = process.argv.slice(2);
const m = await load(await readFile(wasmPath));
const names = { changeover_weight: "changeoverWeight", changeover_weight_derivative: "changeoverWeightDerivative",
  mutual_hill_radius: "mutualHillRadius", hill_radius: "hillRadius" };
const close = (a, b, what) => assert.ok(Math.abs(a - b) <= 1e-12 * Math.max(1, Math.abs(b)), `${what}: ${a} != ${b}`);
const warned = [];
const realWarn = console.warn;
console.warn = (text) => warned.push(text);

const rows = (await readFile(tsvPath, "utf8")).trim().split("\n").filter((l) => !l.startsWith("#")).slice(1);
let count = 0;
for (const row of rows) {
  const [fn, , values, sds, value, gradient, sd] = row.split("\t");
  const v = values.split(",").map(Number), s = sds.split(",").map(Number);
  const args = v.map((x, i) => ({ value: x, stdDev: s[i] }));
  let got;
  if (fn.startsWith("henon_units_hm86_")) {
    const field = fn.slice("henon_units_hm86_".length);
    got = m.units.f64.henon(...args)[field];
    assert.ok(Object.is(got.value, m.units.f64.henon(...v)[field]), `${fn} value bits`);
  } else {
    got = m.f64[names[fn]](...args);
    assert.ok(Object.is(got.value, m.f64[names[fn]](...v)), `${fn} value bits`);
  }
  close(got.value, Number(value), `${fn} value`);
  close(got.stdDev, Number(sd), `${fn} std_dev`);
  gradient.split(",").forEach((g, i) => close(got.gradient[i], Number(g), `${fn} gradient ${i}`));
  count++;
}
assert.equal(count, 14);

// A plain number mixed with a record is an exact input.
const mixed = m.f64.changeoverWeight({ value: 0.5, stdDev: 0.01 }, 1.0);
close(mixed.stdDev, 0.01 * 2.032210537011634405324392, "mixed std_dev");
// All inputs exact: std_dev 0.
assert.equal(m.f64.hillRadius({ value: 1, stdDev: 0 }, 0.2, 0.0003, 1.3).stdDev, 0);

// near_limit: e within 2 standard deviations of 0 gives the result and a warning that names the input.
warned.length = 0;
const near = m.f64.hillRadius(1.0, { value: 0.01, stdDev: 0.01 }, 0.0003, 1.3);
assert.ok(near.warnings.includes("near_limit: e"));
assert.deepEqual(warned, ["near_limit: e"]);
assert.ok(Object.is(near.value, m.f64.hillRadius(1.0, 0.01, 0.0003, 1.3)));
console.warn = realWarn;

// Errors: a bad std_dev names std_dev; a nominal value outside the range is an error as in the plain call.
for (const bad of [-1, Infinity, NaN]) {
  assert.throws(() => m.f64.hillRadius(1, { value: 0.2, stdDev: bad }, 0.0003, 1.3),
    (e) => e instanceof NbodyError && e.input === "std_dev");
}
assert.throws(() => m.f64.hillRadius({ value: -1, stdDev: 0.1 }, 0.2, 0.0003, 1.3),
  (e) => e instanceof NbodyError && e.input === "a");
// An Uncertain object of the RiceMath uncertain library gives a clear error.
class Uncertain { constructor() { this.value = 1; this.stdDev = 0.1; } }
assert.throws(() => m.f64.changeoverWeight(new Uncertain(), 1), (e) => e instanceof NbodyError && /Uncertain/.test(e.reason));
// A record without a std_dev is not a number.
assert.throws(() => m.f64.changeoverWeight({ value: 0.5 }, 1), NbodyError);
// The plain call is unchanged: an array argument is still an error of the plain path.
assert.throws(() => m.f64.changeoverWeight([0.5, 1], 1), NbodyError);
console.log(`uncertain: ${count} reference rows, bits of the plain value`);
