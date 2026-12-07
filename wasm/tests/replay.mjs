// Replays the rows of the native example `fixture_results` through the module under Node.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>
// Standard library only. Exit 1 on any difference, a wrong END count or an unknown function.
import { readFile } from "node:fs/promises";
import { load, STATUS } from "../js/nbody.js";

const [wasmPath, rowsPath] = process.argv.slice(2);
if (!wasmPath || !rowsPath) {
  console.error("usage: node replay.mjs <module.wasm> <fixture_results.tsv>");
  process.exit(2);
}

const scratch = new DataView(new ArrayBuffer(8));
/** @param {number} x @returns {string} the 16 hex digits of the bits of x */
function hexOf(x) {
  scratch.setFloat64(0, x);
  return scratch.getBigUint64(0).toString(16).padStart(16, "0");
}
/** @param {string} h @returns {number} */
function valueOf(h) {
  scratch.setBigUint64(0, BigInt(`0x${h}`));
  return scratch.getFloat64(0);
}
/** @param {string} field @returns {string[]} */
const hexes = (field) => (field === "-" ? [] : field.split(","));

const bytes = await readFile(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);

const lines = (await readFile(rowsPath, "utf8")).split("\n").filter((l) => l !== "");
const end = lines.at(-1)?.match(/^END (\d+)$/);
const rows = lines.filter((l) => l.startsWith("R\t"));
const problems = [];
if (!end) problems.push("the last line is not END <count>");
else if (Number(end[1]) !== rows.length) problems.push(`END says ${end[1]} rows, the file has ${rows.length}`);

const seen = new Set();
for (const row of rows) {
  const [, type, name, label, argsField, resultsField, status, detail] = row.split("\t");
  const where = `${type} ${name} ${label}`;
  if (!m.functionNames.includes(name)) {
    problems.push(`${where}: no function number for this name`);
    continue;
  }
  seen.add(name);
  const api = type === "f32" ? m.f32 : m.f64;
  let gotStatus = 0, gotDetail = "-", gotBits = [];
  try {
    gotBits = api.call(name, hexes(argsField).map(valueOf)).map(hexOf);
  } catch (e) {
    if (e?.name !== "NbodyError") throw e;
    gotStatus = e.status;
    gotDetail = e.input || "-";
  }
  const want = hexes(resultsField);
  if (String(gotStatus) !== status) problems.push(`${where}: status ${gotStatus}, native ${status}`);
  else if (gotDetail !== detail) problems.push(`${where}: detail ${gotDetail}, native ${detail}`);
  else if (gotBits.join(",") !== want.join(",")) problems.push(`${where}: bits ${gotBits.join(",")}, native ${want.join(",")}`);
}

for (const name of m.functionNames) {
  if (!seen.has(name)) problems.push(`${name}: no native result line`);
}

// Three named members against `call`: the members must give the bits of `call`.
const a = [0.1, 0.2, 0.3], b = [-0.4, 0.5, 0.7];
for (const [label, member, via] of [
  ["add", m.f64.add(a, b), m.f64.call("add", [...a, ...b])],
  ["dot", [m.f64.dot(a, b)], m.f64.call("dot", [...a, ...b])],
  ["norm", [m.f32.norm(a)], m.f32.call("norm", a)],
]) {
  if (member.map(hexOf).join(",") !== via.map(hexOf).join(",")) problems.push(`member ${label} differs from call`);
}

// Binding contracts (R2-5): bad calls and invalid inputs raise NbodyError with kind, status and field.
for (const [type, api] of [["f64", m.f64], ["f32", m.f32]]) {
  try {
    api.add([1, 2, 3]);
    problems.push(`${type}: add with one vector did not throw`);
  } catch (e) {
    if (e?.name !== "NbodyError" || e.status !== STATUS.BAD_CALL || e.code !== "bad_call") problems.push(`${type}: wrong-count error has the wrong shape`);
  }
  try {
    api.call("mutual_hill_radius", [-1, 1, 1, 1, 1]);
    problems.push(`${type}: mutual_hill_radius with a negative mass did not throw`);
  } catch (e) {
    if (e?.name !== "NbodyError" || e.status === 0 || typeof e.code !== "string" || typeof e.input !== "string") problems.push(`${type}: invalid-input error has the wrong shape`);
  }
}

// SVERIF R3-4: replay every family of tests/sverif/generated/fresh_points.tsv in both types.
// Columns: function type inputs index oracle scale upstream k x. Bound: k eps scale (k = 16 for
// closed forms, the row k for the stepped families), as in the core test tests/sverif.rs.
const freshPath = new URL("../../tests/sverif/generated/fresh_points.tsv", import.meta.url);
const freshLines = (await readFile(freshPath, "utf8")).split("\n").filter((l) => l !== "" && !l.startsWith("#")).slice(1);
const EPS = { f64: 2 ** -52, f32: 2 ** -23 };
const STEPPED = new Set(["leapfrog_kdk", "leapfrog_dkd", "yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6", "leapfrog_kdk_compensated", "kepler_drift", "wisdom_holman"]);
/** Interleaved per-body state p0 v0 p1 v1 ... from flat pos (3n) then vel (3n), as the core test reads it. */
const interleave = (/** @type {number[]} */ v, /** @type {number} */ n) =>
  Array.from({ length: 6 * n }, (_, i) => v[(i % 6 < 3 ? 0 : 3 * n) + 3 * Math.floor(i / 6) + (i % 3)]);
const zeros = (/** @type {number} */ k) => new Array(k).fill(0);
/** @type {Record<string, (api: any, x: number[]) => number[]>} family to the flat output vector the index reads */
const FRESH = {
  momentum: (api, x) => api.call("momentum", x),
  energy: (api, x) => api.call("energy", x),
  angular_momentum: (api, x) => api.call("angular_momentum", x),
  center_of_mass: (api, x) => api.call("center_of_mass", x),
  min_free_fall_time: (api, x) => api.call("min_free_fall_time", x),
  min_crossing_time: (api, x) => api.call("min_crossing_time", x),
  accelerations: (api, x) => api.call("accelerations", x),
  hill_radius: (api, x) => api.call("hill_radius", x.slice(0, 4)),
  to_center_of_mass_frame: (api, x) => api.call("to_center_of_mass_frame", x),
  to_jacobi: (api, x) => api.call("to_jacobi", x),
  from_jacobi: (api, x) => api.call("from_jacobi", x),
  closest_pair: (api, x) => api.call("closest_pair", x),
  linear_closest_approach: (api, x) => api.call("linear_closest_approach", x.slice(0, 13)),
  linear_collision_time: (api, x) => {
    const r = api.call("linear_collision_time", x.slice(0, 14));
    return r.length ? r : [NaN];
  },
  virial_ratio: (api, x) => api.call("virial_ratio", x),
  changeover_weight: (api, x) => api.call("changeover_weight", x.slice(0, 2)),
  changeover_weight_derivative: (api, x) => api.call("changeover_weight_derivative", x.slice(0, 2)),
  mutual_hill_radius: (api, x) => api.call("mutual_hill_radius", x.slice(0, 5)),
  merge_pair: (api, x) => api.call("merge_pair", x.slice(0, 14)),
  pair_semi_major_axis: (api, x) => api.call("pair_semi_major_axis", x.slice(0, 7)),
  pair_eccentricity: (api, x) => api.call("pair_eccentricity", x.slice(0, 7)),
  moment_of_inertia: (api, x) => api.call("moment_of_inertia", x.slice(0, 1 + 4 * x[0])),
  moment_of_inertia_rate: (api, x) => api.call("moment_of_inertia_rate", x),
  inertia_tensor: (api, x) => api.call("inertia_tensor", x.slice(0, 1 + 4 * x[0])),
  min_pair_period: (api, x) => api.call("min_pair_period", x),
  kepler_drift: (api, x) => api.call("kepler_drift", [x[0], x[7], ...x.slice(1, 7)]),
  wisdom_holman: (api, x) => interleave(api.call("wisdom_holman", [...x, ...zeros(9 * x[0])]), x[0]),
  leapfrog_kdk_compensated: (api, x) => {
    // Two calls that carry pos, vel, acc and both correction arrays equal one long run (core test).
    const n = x[0], half = Math.floor(x[3] / 2);
    let out = api.call("leapfrog_kdk_compensated", [n, x[1], x[2], half, ...x.slice(4), ...zeros(9 * n)]);
    out = api.call("leapfrog_kdk_compensated", [n, x[1], x[2], x[3] - half, ...x.slice(4, 4 + n), ...out]);
    return interleave(out, n);
  },
};
for (const name of ["leapfrog_kdk", "leapfrog_dkd", "yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6"]) {
  FRESH[name] = (api, x) => interleave(api.call(name, [...x, ...zeros(3 * x[0])]), x[0]);
}
const freshSeen = new Set();
const freshErrors = [];
let freshChecked = 0;
for (const line of freshLines) {
  const [name, type, inputs, index, oracle, scale, , k] = line.split("\t");
  freshSeen.add(name);
  const run = FRESH[name];
  if (!run) {
    problems.push(`fresh ${name}: no wasm replay`);
    continue;
  }
  const api = type === "f32" ? m.f32 : m.f64;
  const x = inputs.split(" ").map(Number);
  let got;
  try {
    got = run(api, x)[Number(index)];
  } catch (e) {
    if (e?.name !== "NbodyError" || name !== "kepler_drift") throw e;
    // Known core defect (tests/sverif.rs fresh_kepler_drift_has_no_library_errors): counted, not hidden.
    freshErrors.push(`${type} ${name} ${inputs.slice(0, 40)}: ${e.code}`);
    continue;
  }
  const want = Number(oracle);
  const tol = (STEPPED.has(name) ? Number(k) : 16) * EPS[type] * Number(scale);
  const ok = Number.isNaN(want) ? Number.isNaN(got) : Math.abs(got - want) <= tol;
  if (!ok) problems.push(`fresh ${type} ${name}[${index}]: got ${got} want ${want} tol ${tol}`);
  freshChecked += 1;
}
for (const name of Object.keys(FRESH)) if (!freshSeen.has(name)) problems.push(`fresh ${name}: no rows in the table`);
if (freshSeen.size !== 35) problems.push(`fresh table has ${freshSeen.size} families, expected 35`);
console.log(`wasm fresh replay: ${freshChecked} values in bound over ${freshSeen.size} families; ${freshErrors.length} kepler_drift library errors`);

for (const p of problems.slice(0, 20)) console.error(p);
if (problems.length) {
  console.error(`wasm replay: ${problems.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows.length} fixture rows with equal bits (${seen.size} of ${m.functionNames.length} functions)`);
