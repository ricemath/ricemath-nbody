import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/nbody.js";
import { ExcelErrorCode, setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { table } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_NBODY_WASM;
assert.ok(path);
setEngine(await load(await readFile(path)));
const data = async (name: string): Promise<number[][]> =>
  (await table(new URL(`../../tests/data/${name}`, import.meta.url))).map((r) => r.map(Number));
const col = (rows: number[][], from: number, to = from + 1): number[][] =>
  rows.map((r) => r.slice(from, to));
const rel = (a: number[], b: number[]): number =>
  Math.hypot(...a.map((x, i) => x - (b[i] ?? 0))) / Math.hypot(...b);
const worst = (got: number[][], ref: number[][]): number => {
  const flat = got.flat();
  return Math.max(...ref.map((r, i) => rel(flat.slice(3 * i, 3 * i + 3), r)));
};
const code = (call: () => unknown): unknown => {
  try {
    call();
  } catch (error: unknown) {
    return (error as { code?: unknown }).code;
  }
  return undefined;
};

await test("Given the tree reference, when ACCELERATIONS_TILED_NHP07 runs for each tile, then it matches", async (): Promise<void> => {
  const t = await data("tree.tsv");
  for (const tile of [1, 5, 16, 48, 1000])
    assert.ok(
      worst(
        f.accelerations_tiled_nhp07(
          col(t, 0),
          t.map((r) => r.slice(1, 4)),
          0.05,
          tile,
        ),
        col(t, 4, 7),
      ) < 1e-12,
    );
});
await test("Given the tree reference, when ACCELERATIONS_TREE_BH86 runs, then theta 0 is exact and 0.3 is close", async (): Promise<void> => {
  const t = await data("tree.tsv");
  const pos = t.map((r) => r.slice(1, 4));
  assert.ok(worst(f.accelerations_tree_bh86(col(t, 0), pos, 0.05, 0), col(t, 4, 7)) < 1e-12);
  assert.ok(worst(f.accelerations_tree_bh86(col(t, 0), pos, 0.05, 0.3), col(t, 4, 7)) < 1e-2);
});
await test("Given invalid input, when the force functions run, then #NUM! is raised", (): void => {
  assert.equal(
    code(() => f.accelerations_tiled_nhp07([[1, 1]], [[0, 0, 0, 1, 0, 0]], 0, 0)),
    ExcelErrorCode.num,
  );
  assert.equal(
    code(() => f.accelerations_tree_bh86([[1]], [[0, 0, 0]], -1, 0.5)),
    ExcelErrorCode.num,
  );
});
const closeAll = (got: readonly number[], want: readonly number[], tol: number): void => {
  assert.equal(got.length, want.length);
  want.forEach((w, i) => {
    assert.ok(
      Math.abs((got[i] ?? Number.NaN) - w) <= tol * Math.abs(w),
      `${String(i)}: ${String(got[i])} vs ${String(w)}`,
    );
  });
};
await test("Given the units reference, when TO_HENON_HM86, TO_PHYSICAL and FROM_PHYSICAL run, then they match", async (): Promise<void> => {
  const t = await data("units.tsv");
  const body = t.slice(0, -1);
  const unit = t.at(-1) ?? [];
  const [out = []] = f.to_henon_hm86(col(body, 0), col(body, 1, 4), col(body, 4, 7));
  const n = body.length;
  // Reference row order: mass, length, time; the function gives length, mass, time.
  closeAll(out.slice(0, 3), [unit[1], unit[0], unit[2]].map(Number), 1e-12);
  closeAll(
    out.slice(3, 3 + n),
    body.map((r) => r[7] ?? 0),
    1e-12,
  );
  closeAll(
    out.slice(3 + n),
    [body.flatMap((r) => r.slice(8, 11)), body.flatMap((r) => r.slice(11, 14))].flat(),
    1e-12,
  );
  const [length = 1, mass = 1, time = 1] = out;
  const pos = [out.slice(3 + n, 3 + 4 * n)];
  const vel = [out.slice(3 + 4 * n)];
  const [phys = []] = f.to_physical(length, mass, time, pos, vel);
  closeAll(
    phys.slice(0, 3),
    (pos[0] ?? []).slice(0, 3).map((x) => x * length),
    1e-14,
  );
  const [back = []] = f.from_physical(
    length,
    mass,
    time,
    [phys.slice(0, 3 * n)],
    [phys.slice(3 * n)],
  );
  closeAll(back, [...(pos[0] ?? []), ...(vel[0] ?? [])], 1e-13);
});
await test("Given invalid units, when the unit functions run, then #NUM! is raised", (): void => {
  assert.equal(
    code(() => f.to_physical(0, 1, 1, [[0, 0, 0]], [[0, 0, 0]])),
    ExcelErrorCode.num,
  );
  assert.equal(
    code(() => f.from_physical(1, -1, 1, [[0, 0, 0]], [[0, 0, 0]])),
    ExcelErrorCode.num,
  );
  assert.equal(
    code(() => f.to_henon_hm86([[0, 0]], [[-1, 0, 0, 1, 0, 0]], [[0, 0, 0, 0, 0, 0]])),
    ExcelErrorCode.num,
  );
});
await test("Given the encounter reference, when the hybrid functions run, then they match", async (): Promise<void> => {
  const t = await data("hybrid.tsv");
  const mu = col(t, 1);
  const pos = [t.flatMap((r) => [r[2] ?? 0, r[3] ?? 0, 0])];
  const vel = [t.flatMap((r) => [r[4] ?? 0, r[5] ?? 0, 0])];
  const rc = [t.map(() => 0.08)];
  const err = (out: number[][]): number => {
    const row = out[0] ?? [];
    const k = 3 * t.length;
    return Math.max(
      ...t.flatMap((r, i) => [
        Math.abs((row[3 * i] ?? 0) - (r[6] ?? 0)),
        Math.abs((row[3 * i + 1] ?? 0) - (r[7] ?? 0)),
        Math.abs((row[k + 3 * i] ?? 0) - (r[8] ?? 0)),
        Math.abs((row[k + 3 * i + 1] ?? 0) - (r[9] ?? 0)),
      ]),
    );
  };
  assert.ok(err(f.hybrid_c99(mu, pos, vel, rc, 6 / 60, 60, 8)) < 5e-5);
  assert.ok(err(f.hybrid_dll98(mu, pos, vel, rc, 6 / 60, 60, 4, 3, 0.5)) < 5e-5);
  assert.ok(err(f.hybrid_c99(mu, pos, vel, rc, 6 / 240, 240, 8)) < 3e-6);
  assert.ok(err(f.hybrid_dll98(mu, pos, vel, rc, 6 / 240, 240, 4, 3, 0.5)) < 3e-6);
});
await test("Given invalid input, when the hybrid functions run, then #NUM! is raised", (): void => {
  const a = [[1, 1e-5]],
    p = [[0, 0, 0, 1, 0, 0]],
    v = [[0, 0, 0, 0, 1, 0]];
  assert.equal(
    code(() => f.hybrid_c99(a, p, v, [[0, 0]], 0.1, 1, 8)),
    ExcelErrorCode.num,
  );
  assert.equal(
    code(() => f.hybrid_dll98(a, p, v, [[0.1, 0.1]], Number.NaN, 1, 4, 3, 0.5)),
    ExcelErrorCode.num,
  );
});

await test("Given unit reference data, when HENON_UNITS_HM86 runs, then the time unit matches", async (): Promise<void> => {
  const rows = await table(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url));
  let count = 0;
  for (const row of rows) {
    if (row[0] !== "henon_units_hm86_time") continue;
    const [mass = 0, radius = 0, g = 0] = (row[2] ?? "").split(",").map(Number);
    const [out = []] = f.henon_units_hm86(mass, radius, g);
    closeAll(out, [radius, mass, Number(row[4])], 1e-12);
    count++;
  }
  assert.equal(count, 2);
  assert.equal(
    code(() => f.henon_units_hm86(0, 1, 1)),
    ExcelErrorCode.num,
  );
});
