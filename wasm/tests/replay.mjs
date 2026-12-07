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
    api.call("add", [1, 2]);
    problems.push(`${type}: add with two numbers did not throw`);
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

for (const p of problems.slice(0, 20)) console.error(p);
if (problems.length) {
  console.error(`wasm replay: ${problems.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows.length} fixture rows with equal bits (${seen.size} of ${m.functionNames.length} functions)`);
