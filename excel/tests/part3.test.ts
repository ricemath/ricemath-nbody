import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/nbody.js";
import { ExcelErrorCode, setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
const path = process.env.RICEMATH_NBODY_WASM;
assert.ok(path);
const wrapper = await load(await readFile(path));
setEngine(wrapper);
const row = (value: Record<string, readonly number[]>): number[][] => [Object.values(value).flat()];
for (const dt of [0.01, -0.02]) {
  await test(`Given valid ranges, when part 3 runs at dt=${String(dt)}, then all 19 match wrapper bits`, (): void => {
    const mu = [[1, 0.001 + dt / 10]],
      pos = [
        [0, -0, 0],
        [1, 0.1, 0],
      ],
      vel = [
        [0, 0, 0],
        [0, 0.8, 0.1],
      ];
    const acc = [
        [0, 0, 0],
        [0, 0, 0],
      ],
      corr = [...acc, ...acc];
    const [m, p, v, a] = [mu.flat(), pos.flat(), vel.flat(), acc.flat()];
    assert.ok(a);
    const w = wrapper.f64;
    const pairs = [
      [f.center_of_mass(mu, pos, vel), row(w.centerOfMass(2, m, p, v))],
      [f.to_center_of_mass_frame(mu, pos, vel), row(w.toCenterOfMassFrame(2, m, p, v))],
      [f.moment_of_inertia(mu, pos), w.momentOfInertia(2, m, p)],
      [f.moment_of_inertia_rate(mu, pos, vel), w.momentOfInertiaRate(2, m, p, v)],
      [f.inertia_tensor(mu, pos), w.inertiaTensor(2, m, p).map((x) => [x])],
      [f.to_jacobi(mu, pos, vel, acc, acc), row(w.toJacobi(2, m, p, v))],
      [f.from_jacobi(mu, pos, vel, acc, acc), row(w.fromJacobi(2, m, p, v))],
      [
        f.kepler_drift(1, [pos[1] ?? []], [vel[1] ?? []], dt),
        row(w.keplerDrift(1, dt, p.slice(3), v.slice(3))),
      ],
      [
        f.wisdom_holman(mu, pos, vel, acc, acc, acc, dt, 2),
        row(w.wisdomHolman(2, dt, 2, m, p, v, a, a, a)),
      ],
      [
        f.leapfrog_kdk(mu, pos, vel, acc, 0.01, dt, 2),
        row(w.leapfrogKdk(2, 0.01, dt, 2, m, p, v, a)),
      ],
      [
        f.leapfrog_dkd(mu, pos, vel, acc, 0.01, dt, 2),
        row(w.leapfrogDkd(2, 0.01, dt, 2, m, p, v, a)),
      ],
      [
        f.leapfrog_kdk_compensated(mu, pos, vel, acc, corr, 0.01, dt, 2),
        row(w.leapfrogKdkCompensated(2, 0.01, dt, 2, m, p, v, a, a, a)),
      ],
      [f.min_free_fall_time(mu, pos), w.minFreeFallTime(2, m, p)],
      [f.min_crossing_time(pos, vel), w.minCrossingTime(2, p, v)],
      [f.hill_radius(2, 0.1 + dt, 0.001, 1), w.hillRadius(2, 0.1 + dt, 0.001, 1)],
      [f.virial_ratio(mu, pos, vel, 0.01), w.virialRatio(2, 0.01, m, p, v)],
      [
        f.pair_semi_major_axis(1 + dt, [pos[1] ?? []], [vel[1] ?? []]),
        w.pairSemiMajorAxis(1 + dt, p.slice(3), v.slice(3)),
      ],
      [
        f.pair_eccentricity(1 + dt, [pos[1] ?? []], [vel[1] ?? []]),
        w.pairEccentricity(1 + dt, p.slice(3), v.slice(3)),
      ],
      [f.min_pair_period(mu, pos, vel), w.minPairPeriod(2, m, p, v)],
    ];
    for (const [actual, expected] of pairs)
      assert.deepEqual(
        [actual].flat(2).map((x) => bits(Number(x))),
        [expected].flat(2).map((x) => bits(Number(x))),
      );
    assert.deepEqual([mu.flat(), pos.flat(), vel.flat(), acc.flat()], [m, p, v, a]);
  });
}
await test("Given invalid module inputs, when part 3 runs, then Excel errors name the input", (): void => {
  for (const invoke of [
    (): number | number[][] => f.center_of_mass([[-1]], [[0, 0, 0]], [[0, 0, 0]]),
    (): number | number[][] =>
      f.to_jacobi([[0]], [[0, 0, 0]], [[0, 0, 0]], [[0, 0, 0]], [[0, 0, 0]]),
    (): number | number[][] =>
      f.leapfrog_kdk([[-1]], [[0, 0, 0]], [[0, 0, 0]], [[0, 0, 0]], 0, 0, 0),
    (): number | number[][] => f.hill_radius(-1, 0, 1, 1),
  ])
    assert.throws(invoke, { code: ExcelErrorCode.num, message: /^(mu|a):/ });
});
