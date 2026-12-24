import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/nbody.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
const path = process.env.RICEMATH_NBODY_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));
type Handler = (...args: number[]) => (number | string)[][] | number;
const handlers = f as unknown as Record<string, Handler | undefined>;
const close = (got: number, want: number, what: string): void => {
  const gap = Math.abs(got - want);
  assert.ok(
    gap <= 1e-12 * Math.max(1, Math.abs(want)),
    `${what}: ${String(got)} != ${String(want)}`,
  );
};
const table = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
const rows = (await readFile(table, "utf8"))
  .trim()
  .split("\n")
  .filter((line) => !line.startsWith("#"))
  .slice(1)
  .map((line) => line.split("\t"));
await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", (): void => {
  let count = 0;
  for (const [name = "", , values = "", devs = "", value = "", , sd = ""] of rows) {
    const handler = handlers[`${name}_u`];
    const base = handlers[name];
    if (!handler || !base) continue; // henon_units_hm86 has no Excel function
    const v = values.split(",").map(Number);
    const result = handler(...v, ...devs.split(",").map(Number));
    assert.ok(Array.isArray(result));
    assert.equal(result.length, 1);
    const [val, dev, note] = result[0] ?? [];
    assert.equal(note, "");
    assert.ok(Object.is(val, base(...v)), `${name} value bits`);
    close(Number(val), Number(value), `${name} value`);
    close(Number(dev), Number(sd), `${name} std_dev`);
    count++;
  }
  assert.equal(count, 10);
});
await test("Given an input near its limit, when the _U function runs, then the note names it", (): void => {
  const result = f.hill_radius_u(1, 0.01, 0.0003, 1.3, 0, 0.01, 0, 0);
  const [val, , note] = result[0] ?? [];
  assert.equal(note, "near_limit: e");
  assert.ok(Object.is(val, f.hill_radius(1, 0.01, 0.0003, 1.3)));
});
await test("Given zero standard deviations, when the _U function runs, then std_dev is 0", (): void => {
  assert.equal(f.hill_radius_u(1, 0.2, 0.0003, 1.3, 0, 0, 0, 0)[0]?.[1], 0);
});
await test("Given a bad std_dev or value, when the _U function runs, then #NUM! with the input named", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(
      () => f.hill_radius_u(1, 0.2, 0.0003, 1.3, 0, bad, 0, 0),
      (e: Error & { code?: string }) => e.code === "#NUM!" && e.message.includes("std_dev"),
    );
  }
  assert.throws(
    () => f.hill_radius_u(-1, 0.2, 0.0003, 1.3, 0.1, 0, 0, 0),
    (e: Error & { code?: string }) => e.code === "#NUM!" && e.message.includes("a"),
  );
});
