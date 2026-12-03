import { readFileSync } from "node:fs";
import { load, NbodyError } from "./nbody.js";

const m = await load(readFileSync(process.argv[2]));
const mu = [1, 0.1];
const pos = [0, 0, 0, 1, 0, 0];
const vel = [0, 0, 0, 0, 1, 0];

console.log("energy", m.f64.energy(2, 0, mu, pos, vel));
console.log("angularMomentum", ...m.f64.angularMomentum(2, mu, pos, vel));
console.log("minFreeFallTime", m.f64.minFreeFallTime(2, mu, pos));
const pair = m.f64.closestPair(2, pos);
console.log("closestPair", pair.i, pair.j, pair.distance);
console.log("norm_f32", m.f32.norm([3, 4, 0]));
try {
  m.f64.hillRadius(-1, 0, 1, 1);
  throw new Error("hillRadius accepted an invalid input");
} catch (error) {
  if (!(error instanceof NbodyError)) throw error;
  console.log("hillRadius", error.status, error.code, error.input, error.reason);
}
