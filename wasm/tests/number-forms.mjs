// Number-form coverage and conversion boundaries; no oracle fixture values are copied.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, NbodyError } from "../js/nbody.js";

const module = await load(await readFile(process.argv[2] ?? "target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm"));

test("rounded ratios reject 2^53 + 1, zero denominators and integers outside i64", () => {
  for (const value of [2n ** 53n + 1n, {num: 1n, den: 0n}, 2n ** 63n, -(2n ** 63n) - 1n]) {
    assert.throws(() => module.f64.hillRadiusRatio(value, 0n, 3n, 1n), NbodyError);
  }
  assert.equal(module.f64.changeoverWeightRatio(1n, {num: 1n, den: 1n}), 1);
});

test("F32 rejects overflow and rounds inputs and results", () => {
  assert.throws(() => module.f64.hillRadiusF32(2 ** 128, 0, 3, 1), NbodyError);
  assert.equal(module.f64.changeoverWeightF32(1, 1), 1);
});
