// The hybrid integrators of the module give the bits of the native build.
// Usage: node hybrid.mjs <module.wasm> <native rows of the hybrid_results example>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, NbodyError } from "../js/nbody.js";

const [wasmPath, rowsPath] = process.argv.slice(2);
const m = await load(await readFile(wasmPath));
const view = new DataView(new ArrayBuffer(8));
const valueOf = (hex) => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
const rows = (await readFile(rowsPath, "utf8")).trim().split("\n");
assert.equal(rows.length, 4);

for (const row of rows) {
  const [method, type, args, results] = row.split("\t").map((field, i) => i < 2 ? field : field.split(",").map(valueOf));
  const [n, dt, steps] = args;
  const settings = method === "c99" ? 1 : 3;
  let at = 3 + settings;
  const take = (k) => args.slice(at, at += k);
  const mu = take(n), pos = take(3 * n), vel = take(3 * n), rCrit = take(n);
  const api = m.hybrid[type];
  const got = method === "c99"
    ? api.c99(n, dt, steps, args[3], mu, pos, vel, rCrit)
    : api.dll98(n, dt, steps, args[3], args[4], args[5], mu, pos, vel, rCrit);
  const flat = [...got.pos, ...got.vel];
  assert.equal(flat.length, results.length, `${method} ${type}`);
  flat.forEach((x, i) => assert.ok(Object.is(x, results[i]), `${method} ${type} value ${i}: ${x} != ${results[i]}`));
}

// A core error names its input.
assert.throws(() => m.hybrid.f64.c99(1, 0.1, 1, 0, [1], [0, 0, 0], [0, 0, 0], [1]),
  (e) => e instanceof NbodyError && e.input === "substeps");
assert.throws(() => m.hybrid.f64.dll98(1, 0.1, 1, 256, 3, 0.5, [1], [0, 0, 0], [0, 0, 0], [1]),
  (e) => e instanceof NbodyError && e.code === "bad_call");
console.log(`hybrid: ${rows.length} native rows with equal bits`);
