import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/nbody.js";
import { ExcelErrorCode, engine, setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits, fixtureCases, numbers, results } from "./lib/fixtures.ts";

type Output = number | false | number[][];
function at(a: number[], index: number): number {
  const value = a[index];
  assert.notEqual(value, undefined);
  return value ?? NaN;
}
const range = (a: number[], start = 0, end = a.length): number[][] =>
  a.slice(start, end).map((v) => [v]);
const paths = (a: number[]): [number[][], number[][], number[][], number[][]] => [
  range(a, 0, 3),
  range(a, 3, 6),
  range(a, 6, 9),
  range(a, 9, 12),
];
function system(a: number[], offset: number): [number[][], number[][], number[][]] {
  const n = at(a, 0);
  return [
    range(a, offset, offset + n),
    range(a, offset + n, offset + 4 * n),
    range(a, offset + 4 * n, offset + 7 * n),
  ];
}
const adapters: Record<string, (a: number[]) => Output> = {
  add: (a) => f.add(range(a, 0, 3), range(a, 3)),
  sub: (a) => f.sub(range(a, 0, 3), range(a, 3)),
  scale: (a) => f.scale(at(a, 0), range(a, 1)),
  dot: (a) => f.dot(range(a, 0, 3), range(a, 3)),
  cross: (a) => f.cross(range(a, 0, 3), range(a, 3)),
  norm: (a) => f.norm(range(a)),
  closest_pair: (a) => f.closest_pair(range(a, 1)),
  linear_closest_approach: (a) => f.linear_closest_approach(...paths(a), at(a, 12)),
  linear_collision_time: (a) => f.linear_collision_time(...paths(a), at(a, 12), at(a, 13)),
  merge_pair: (a) =>
    f.merge_pair(at(a, 0), range(a, 1, 4), range(a, 4, 7), at(a, 7), range(a, 8, 11), range(a, 11)),
  changeover_weight: (a) => f.changeover_weight(at(a, 0), at(a, 1)),
  changeover_weight_derivative: (a) => f.changeover_weight_derivative(at(a, 0), at(a, 1)),
  mutual_hill_radius: (a) => f.mutual_hill_radius(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4)),
  kick: (a) => f.kick(range(a, 2, 2 + 3 * at(a, 0)), range(a, 2 + 3 * at(a, 0)), at(a, 1)),
  drift: (a) => f.drift(range(a, 2, 2 + 3 * at(a, 0)), range(a, 2 + 3 * at(a, 0)), at(a, 1)),
  accelerations: (a) =>
    f.accelerations(
      range(a, 2, 2 + at(a, 0)),
      range(a, 2 + at(a, 0)),
      at(a, 1),
      range(Array<number>(3 * at(a, 0)).fill(0)),
    ),
  energy: (a) => f.energy(...system(a, 2), at(a, 1)),
  momentum: (a) => f.momentum(range(a, 1, 1 + at(a, 0)), range(a, 1 + at(a, 0))),
  angular_momentum: (a) => f.angular_momentum(...system(a, 1)),
};
for (const name of ["yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6"] as const)
  adapters[name] = (a): Output =>
    f[name](...system(a, 4), range(a, 4 + 7 * at(a, 0)), at(a, 1), at(a, 2), at(a, 3));

await test("Given native results, when bound Excel functions run, then bits and mapped errors match", async (t): Promise<void> => {
  assert.deepEqual(Object.keys(adapters).sort(), Object.keys(f).sort());
  const rows = await results();
  const path = process.env.RICEMATH_NBODY_WASM;
  assert.ok(path, "RICEMATH_NBODY_WASM must name the built module");
  setEngine(await load(await readFile(path)));
  const cases = await fixtureCases();
  const seen = new Set<string>();
  let replayed = 0,
    unbound = 0;
  for (const row of rows) {
    const [, , name, label, args, expected, status, detail] = row;
    assert.ok(name && label && args && expected && status && detail);
    assert.ok(label === "generated_system" || cases.has(`${name} ${label}`));
    const adapter = adapters[name];
    if (!adapter) {
      unbound++;
      continue;
    }
    const invoke = (): Output => adapter(numbers(args));
    if (Number(status) !== 0) {
      const kind = Number(status) % 256;
      assert.throws(
        invoke,
        {
          code: kind === 1 || kind === 2 ? ExcelErrorCode.num : ExcelErrorCode.value,
          ...(detail === "-" ? {} : { message: new RegExp(`^${detail}:`) }),
        },
        `${name} ${label}`,
      );
    } else {
      const actual = invoke();
      assert.deepEqual(
        actual === false
          ? []
          : typeof actual === "number"
            ? [bits(actual)]
            : actual.flat().map(bits),
        expected === "-" ? [] : expected.split(","),
        `${name} ${label}`,
      );
    }
    seen.add(name);
    replayed++;
  }
  assert.deepEqual([...seen].sort(), Object.keys(adapters).sort());
  t.diagnostic(
    `Excel replay: ${String(replayed)} f64 lines with equal bits or mapped errors; ${String(unbound)} unbound f64 lines`,
  );
});

await test("Given boundary inputs, when dispatched, then shapes, integer checks and copies hold", (): void => {
  const mu = [[1]],
    pos = [[-0, 0.25, -2]],
    vel = [[0, -0, 0.125]],
    acc = [[0, 0, 0]];
  assert.deepEqual(numbers("-"), []);
  assert.deepEqual(numbers(bits(-0)).map(bits), [bits(-0)]);
  const before = structuredClone({ mu, pos, vel, acc });
  assert.deepEqual(f.scale(-0, pos).flat().map(bits), engine().f64.scale(-0, pos.flat()).map(bits));
  for (const fn of [f.yoshida4, f.triple_jump6, f.triple_jump8, f.suzuki4, f.suzuki6]) {
    for (const steps of [-1, 0.5, NaN, Infinity, 4294967296])
      assert.throws(() => fn(mu, pos, vel, acc, 0, 0, steps), { code: ExcelErrorCode.value });
    const result = fn(mu, pos, vel, acc, 0, -0.25, 0);
    assert.equal(result.length, 1);
    assert.deepEqual(
      result.flat().map(bits),
      [...pos.flat(), ...vel.flat(), ...acc.flat()].map(bits),
    );
  }
  assert.throws(() => f.accelerations(mu, pos, 0, []), {
    code: ExcelErrorCode.num,
    message: /^acc:/,
  });
  assert.deepEqual(f.accelerations(mu, pos, 0, [[NaN, Infinity, 0]]), [[0], [0], [0]]);
  assert.deepEqual({ mu, pos, vel, acc }, before);
});
