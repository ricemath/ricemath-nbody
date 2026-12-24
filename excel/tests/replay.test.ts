import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/nbody.js";
import { ExcelErrorCode, engine, setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits, fixtureCases, numbers, results } from "./lib/fixtures.ts";
type R = number[][];
type Output = number | false | R;
const at = (a: number[], index: number): number => a[index] ?? assert.fail("missing argument");
const r = (a: number[], start = 0, end = a.length): R => a.slice(start, end).map((v) => [v]);
const paths = (a: number[]): [R, R, R, R] => [r(a, 0, 3), r(a, 3, 6), r(a, 6, 9), r(a, 9, 12)];
function system(a: number[], k: number): [R, R, R] {
  const n = at(a, 0);
  return [r(a, k, k + n), r(a, k + n, k + 4 * n), r(a, k + 4 * n, k + 7 * n)];
}
const adapters: Record<string, (a: number[]) => Output> = {
  add: (a) => f.add(r(a, 0, 3), r(a, 3)),
  sub: (a) => f.sub(r(a, 0, 3), r(a, 3)),
  scale: (a) => f.scale(at(a, 0), r(a, 1)),
  dot: (a) => f.dot(r(a, 0, 3), r(a, 3)),
  cross: (a) => f.cross(r(a, 0, 3), r(a, 3)),
  norm: (a) => f.norm(r(a)),
  // The new functions have no rows in the results table; excel/tests/missing.test.ts replays their references.
  accelerations_tiled_nhp07: (a) =>
    f.accelerations_tiled_nhp07(r(a, 1, 1 + at(a, 0)), r(a, 1 + at(a, 0)), 0, 1),
  accelerations_tree_bh86: (a) =>
    f.accelerations_tree_bh86(r(a, 1, 1 + at(a, 0)), r(a, 1 + at(a, 0)), 0, 0),
  to_henon_hm86: (a) =>
    f.to_henon_hm86(
      r(a, 1, 1 + at(a, 0)),
      r(a, 1 + at(a, 0), 1 + 4 * at(a, 0)),
      r(a, 1 + 4 * at(a, 0)),
    ),
  to_physical: (a) => f.to_physical(at(a, 0), at(a, 1), at(a, 2), r(a, 3, 6), r(a, 6)),
  from_physical: (a) => f.from_physical(at(a, 0), at(a, 1), at(a, 2), r(a, 3, 6), r(a, 6)),
  hybrid_c99: (a) =>
    f.hybrid_c99(
      r(a, 1, 1 + at(a, 0)),
      r(a, 1 + at(a, 0), 1 + 4 * at(a, 0)),
      r(a, 1 + 4 * at(a, 0), 1 + 7 * at(a, 0)),
      r(a, 1 + 7 * at(a, 0)),
      0.01,
      1,
      1,
    ),
  hybrid_dll98: (a) =>
    f.hybrid_dll98(
      r(a, 1, 1 + at(a, 0)),
      r(a, 1 + at(a, 0), 1 + 4 * at(a, 0)),
      r(a, 1 + 4 * at(a, 0), 1 + 7 * at(a, 0)),
      r(a, 1 + 7 * at(a, 0)),
      0.01,
      1,
      1,
      1,
      0.5,
    ),
  closest_pair: (a) => f.closest_pair(r(a, 1)),
  linear_closest_approach: (a) => f.linear_closest_approach(...paths(a), at(a, 12)),
  linear_collision_time: (a) => f.linear_collision_time(...paths(a), at(a, 12), at(a, 13)),
  merge_pair: (a) =>
    f.merge_pair(at(a, 0), r(a, 1, 4), r(a, 4, 7), at(a, 7), r(a, 8, 11), r(a, 11)),
  changeover_weight: (a) => f.changeover_weight(at(a, 0), at(a, 1)),
  changeover_weight_derivative: (a) => f.changeover_weight_derivative(at(a, 0), at(a, 1)),
  mutual_hill_radius: (a) => f.mutual_hill_radius(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4)),
  kick: (a) => f.kick(r(a, 2, 2 + 3 * at(a, 0)), r(a, 2 + 3 * at(a, 0)), at(a, 1)),
  drift: (a) => f.drift(r(a, 2, 2 + 3 * at(a, 0)), r(a, 2 + 3 * at(a, 0)), at(a, 1)),
  accelerations: (a) => {
    const [mu, pos] = system(a, 2);
    return f.accelerations(mu, pos, at(a, 1), r(Array<number>(3 * at(a, 0)).fill(0)));
  },
  energy: (a) => f.energy(...system(a, 2), at(a, 1)),
  momentum: (a) => f.momentum(r(a, 1, 1 + at(a, 0)), r(a, 1 + at(a, 0))),
  angular_momentum: (a) => f.angular_momentum(...system(a, 1)),
  center_of_mass: (a) => f.center_of_mass(...system(a, 1)),
  to_center_of_mass_frame: (a) => f.to_center_of_mass_frame(...system(a, 1)),
  moment_of_inertia: (a) => f.moment_of_inertia(...(system(a, 1).slice(0, 2) as [R, R])),
  moment_of_inertia_rate: (a) => f.moment_of_inertia_rate(...system(a, 1)),
  inertia_tensor: (a) => f.inertia_tensor(...(system(a, 1).slice(0, 2) as [R, R])),
  to_jacobi: (a) =>
    f.to_jacobi(...system(a, 1), r(a, 1 + at(a, 0), 1 + 4 * at(a, 0)), r(a, 1 + 4 * at(a, 0))),
  from_jacobi: (a) =>
    f.from_jacobi(...system(a, 1), r(a, 1 + at(a, 0), 1 + 4 * at(a, 0)), r(a, 1 + 4 * at(a, 0))),
  kepler_drift: (a) => f.kepler_drift(at(a, 0), r(a, 2, 5), r(a, 5), at(a, 1)),
  wisdom_holman: (a) =>
    f.wisdom_holman(
      ...system(a, 3),
      r(a, 3 + 7 * at(a, 0), 3 + 10 * at(a, 0)),
      r(a, 3 + 10 * at(a, 0), 3 + 13 * at(a, 0)),
      r(a, 3 + 13 * at(a, 0)),
      at(a, 1),
      at(a, 2),
    ),
  leapfrog_kdk_compensated: (a) =>
    f.leapfrog_kdk_compensated(
      ...system(a, 4),
      r(a, 4 + 7 * at(a, 0), 4 + 10 * at(a, 0)),
      r(a, 4 + 10 * at(a, 0)),
      at(a, 1),
      at(a, 2),
      at(a, 3),
    ),
  min_free_fall_time: (a) => f.min_free_fall_time(...(system(a, 1).slice(0, 2) as [R, R])),
  min_crossing_time: (a) => f.min_crossing_time(r(a, 1, 1 + 3 * at(a, 0)), r(a, 1 + 3 * at(a, 0))),
  hill_radius: (a) => f.hill_radius(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  virial_ratio: (a) => f.virial_ratio(...system(a, 2), at(a, 1)),
  pair_semi_major_axis: (a) => f.pair_semi_major_axis(at(a, 0), r(a, 1, 4), r(a, 4)),
  pair_eccentricity: (a) => f.pair_eccentricity(at(a, 0), r(a, 1, 4), r(a, 4)),
  min_pair_period: (a) => f.min_pair_period(...system(a, 1)),
};
for (const name of [
  "yoshida4",
  "triple_jump6",
  "triple_jump8",
  "suzuki4",
  "suzuki6",
  "leapfrog_kdk",
  "leapfrog_dkd",
] as const)
  adapters[name] = (a): Output =>
    f[name](...system(a, 4), r(a, 4 + 7 * at(a, 0)), at(a, 1), at(a, 2), at(a, 3));
await test("Given native results, when bound Excel functions run, then bits and mapped errors match", async (t): Promise<void> => {
  const [rows, cases] = await Promise.all([results(), fixtureCases()]);
  const path = process.env.RICEMATH_NBODY_WASM;
  assert.ok(path, "RICEMATH_NBODY_WASM must name the built module");
  setEngine(await load(await readFile(path)));
  const seen = new Set<string>();
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map((match) => match[1]);
  const members = Object.keys(engine().f64).filter((name) => name !== "call");
  function binding(member: string): void {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.ok(
      adapters[name] && Object.hasOwn(f, name),
      `missing custom function for wrapper member ${member}`,
    );
    assert.equal(ids.filter((id) => id === name.toUpperCase()).length, 1, member);
  }
  assert.throws((): void => {
    binding("missingMember");
  }, /missingMember/);
  for (const member of members) binding(member);
  // The _u forms have no fixture rows; excel/tests/uncertain.test.ts replays the reference table.
  const plain = Object.keys(f).filter((name) => !name.endsWith("_u"));
  assert.deepEqual(Object.keys(adapters).sort(), plain.sort());
  for (const row of rows) {
    const [, , name, label, args, expected, status, detail] = row;
    assert.ok(name && label && args && expected && status && detail);
    assert.ok(label === "generated_system" || cases.has(`${name} ${label}`));
    const adapter = adapters[name];
    assert.ok(adapter, `missing custom function for wrapper member ${name}`);
    const invoke = (): Output => adapter(numbers(args));
    if (Number(status) !== 0) {
      const kind = Number(status) % 256;
      assert.throws(
        invoke,
        {
          code: kind === 1 || kind === 2 ? ExcelErrorCode.num : ExcelErrorCode.value,
          ...(detail === "-" ? {} : { message: new RegExp(`^${detail}:`) }),
        },
        label,
      );
    } else {
      const actual = invoke();
      const values = actual === false ? [] : [actual].flat(2);
      assert.deepEqual(values.map(bits), expected === "-" ? [] : expected.split(","), label);
    }
    seen.add(name);
  }
  assert.deepEqual([...seen].sort(), Object.keys(adapters).sort());
  t.diagnostic(
    `Excel replay: ${String(rows.length)} f64 lines with equal bits or mapped errors; all wrapper members bound`,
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
    const actual = fn(mu, pos, vel, acc, 0, -0.25, 0).map((row) => row.map(bits));
    const expected = [pos, vel, acc].flat(2).map(bits);
    assert.deepEqual(actual, [expected]);
  }
  assert.throws(() => f.accelerations(mu, pos, 0, []), {
    code: ExcelErrorCode.num,
    message: /^acc:/,
  });
  assert.deepEqual(f.accelerations(mu, pos, 0, [[NaN, Infinity, 0]]), [[0], [0], [0]]);
  assert.deepEqual({ mu, pos, vel, acc }, before);
});
