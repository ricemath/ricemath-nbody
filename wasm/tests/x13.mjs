// The tree, tiled and unit functions of the module give the bits of the native build.
// Usage: node x13.mjs <module.wasm> <native rows of the x13_results example>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, NbodyError } from "../js/nbody.js";

const [wasmPath, rowsPath] = process.argv.slice(2);
const m = await load(await readFile(wasmPath));
const view = new DataView(new ArrayBuffer(8));
const valueOf = (hex) => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
const rows = (await readFile(rowsPath, "utf8")).trim().split("\n");
assert.equal(rows.length, 12);

for (const row of rows) {
  const [kind, type, a, results] = row.split("\t").map((field, i) => i < 2 ? field : field.split(",").map(valueOf));
  const k = Number(kind);
  let got;
  if (k === 0) got = m.tree[type].accelerationsTiled(a[0], a[1], a[2], a.slice(3, 3 + a[0]), a.slice(3 + a[0]));
  else if (k === 1) got = m.tree[type].accelerationsBarnesHut(a[0], a[1], a[2], a.slice(3, 3 + a[0]), a.slice(3 + a[0]));
  else if (k === 2) { const u = m.units[type].henon(a[0], a[1], a[2]); got = [u.length, u.mass, u.time]; }
  else if (k === 3) {
    const n = a[0], u = m.units[type].toHenon(n, a.slice(1, 1 + n), a.slice(1 + n, 1 + 4 * n), a.slice(1 + 4 * n));
    got = [u.length, u.mass, u.time, ...u.mu, ...u.pos, ...u.vel];
  } else {
    const n = a[0], f = k === 4 ? "toPhysical" : "fromPhysical";
    const u = m.units[type][f](n, a[1], a[2], a[3], a.slice(4, 4 + 3 * n), a.slice(4 + 3 * n));
    got = [...u.pos, ...u.vel];
  }
  assert.equal(got.length, results.length, `kind ${k} ${type}`);
  got.forEach((x, i) => assert.ok(Object.is(x, results[i]), `kind ${k} ${type} value ${i}: ${x} != ${results[i]}`));
}

// A core error names its input.
assert.throws(() => m.tree.f64.accelerationsTiled(1, 0, 0, [1], [0, 0, 0]),
  (e) => e instanceof NbodyError && e.input === "tile");
assert.throws(() => m.units.f64.henon(-1, 1, 1),
  (e) => e instanceof NbodyError && e.input === "total_mass");
console.log(`x13: ${rows.length} native rows with equal bits`);
