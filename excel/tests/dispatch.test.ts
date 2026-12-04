import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, NbodyError, STATUS } from "../../wasm/js/nbody.js";
import { call, engine, ExcelErrorCode, setEngine, setErrorFactory } from "../src/engine.ts";
import { add, drift, kick, sub } from "../src/functions.ts";

await test("Given no engine, when requested, then initialization fails", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine.*initialized/i);
});

const path = process.env.RICEMATH_NBODY_WASM;
assert.ok(path, "RICEMATH_NBODY_WASM must name the built wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("Given Excel ranges, when dispatched, then all four results match wrapper bits", (): void => {
  const a = [
    [-0, 1 / 3, -1e100],
    [Number.MIN_VALUE, 1e-100, 7],
  ];
  const b = [
    [-0, -2 / 7, 1e100],
    [Number.MIN_VALUE, -1e-100, -9],
  ];
  for (const h of [0, -0.125, 0.3]) {
    assert.deepEqual(kick(a, b, h).flat(), wrapper.f64.kick(2, h, a.flat(), b.flat()));
    assert.deepEqual(drift(a, b, h).flat(), wrapper.f64.drift(2, h, a.flat(), b.flat()));
  }
  const x = [[-0], [1 / 3], [-1e100]];
  const y = [[-0, -2 / 7, 1e100]];
  assert.deepEqual(
    add(x, y),
    wrapper.f64.add(x.flat(), y.flat()).map((v: number): number[] => [v]),
  );
  assert.deepEqual(
    sub(x, y),
    wrapper.f64.sub(x.flat(), y.flat()).map((v: number): number[] => [v]),
  );
  assert.deepEqual(a, [
    [-0, 1 / 3, -1e100],
    [Number.MIN_VALUE, 1e-100, 7],
  ]);
});

await test("Given invalid input, when called, then NUM names the input", (): void => {
  assert.throws((): number => call((): number => engine().f64.hillRadius(-1, 0, 1, 1)), {
    code: ExcelErrorCode.num,
    message: /a/,
  });
});

await test("Given wrapper errors, when mapped, then kinds and custom factories are preserved", (): void => {
  for (const [status, expected] of [
    [STATUS.INVALID_INPUT + 256, ExcelErrorCode.num],
    [STATUS.NO_VALUE, ExcelErrorCode.num],
    [STATUS.NULL_POINTER, ExcelErrorCode.value],
    [STATUS.PANIC, ExcelErrorCode.value],
    [STATUS.UNKNOWN_ERROR, ExcelErrorCode.value],
    [STATUS.BAD_CALL, ExcelErrorCode.value],
  ] as const) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new NbodyError(status, "failure", "pos", "test reason");
        }),
      { code: expected, message: /pos.*test reason/ },
    );
  }
  const original = new TypeError("host failure");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  setErrorFactory(
    (code: ExcelErrorCode, message: string): Error => new Error(`${code}: ${message}`),
  );
  assert.throws(
    (): never =>
      call((): never => {
        throw new NbodyError(STATUS.NO_VALUE, "no_value", "pos", "missing");
      }),
    /#NUM!.*pos.*missing/,
  );
});
