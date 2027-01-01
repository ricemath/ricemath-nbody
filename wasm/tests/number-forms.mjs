// Number-form coverage and conversion boundaries; no oracle fixture values are copied.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, NbodyError } from "../js/nbody.js";

const module = await load(await readFile(process.env.NBODY_WASM ?? process.argv[2] ?? "target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm"));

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

// Parse only the small Rust expression subset used by the reviewed examples.
function split(text, separator = ",") {
  const parts = [""];
  let depth = 0;
  for (const c of text) {
    if ("[({<".includes(c)) depth++;
    if ("])> }".replaceAll(" ", "").includes(c)) depth--;
    if (c === separator && depth === 0) parts.push("");
    else parts[parts.length - 1] += c;
  }
  return parts.map(x => x.trim()).filter(Boolean);
}
function expression(text) {
  text = text.trim().replace(/^&(?:mut\s+)?/, "").replace(/_(?:f64|f32)\b/g, "").trim();
  if (text.startsWith("[")) {
    const inside = text.slice(1, -1), repeat = split(inside, ";");
    return repeat.length === 2 ? Array.from({length: Number(repeat[1])}, () => expression(repeat[0])) : split(inside).map(expression);
  }
  if (text.startsWith("(")) return split(text.slice(1, -1)).map(expression);
  if (text.includes("{")) return Object.fromEntries(split(text.slice(text.indexOf("{") + 1, -1)).map(p => {
    const colon = p.indexOf(":");
    return [p.slice(0, colon), expression(p.slice(colon + 1))];
  }));
  if (text === "false") return false;
  if (text.includes("::")) return null; // Only unused native work buffers use named constants.
  const n = Number(text);
  assert.ok(Number.isFinite(n), `unsupported example expression: ${text}`);
  return n;
}
const catalogText = await readFile(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8");
const [header, ...lines] = catalogText.trimEnd().split("\n");
const catalog = lines.map(line => Object.fromEntries(line.split("\t").map((v, i) => [header.split("\t")[i], v])));
const js = await readFile(new URL("../js/nbody.js", import.meta.url), "utf8");
const types = await readFile(new URL("../js/nbody.d.ts", import.meta.url), "utf8");
const aliases = Object.fromEntries([...js.matchAll(/\["(\w+)", "(\w+)", "[^"]+", "[^"]+"\]/g)].map(m => [m[2], ["", m[1]]]));
Object.assign(aliases, {
  hybrid_c99: ["hybrid", "c99"], hybrid_dll98: ["hybrid", "dll98"],
  accelerations_tree_bh86: ["tree", "accelerationsBarnesHut"], accelerations_tiled_nhp07: ["tree", "accelerationsTiled"],
  henon_units_hm86: ["units", "henon"], to_henon_hm86: ["units", "toHenon"],
});
const page = await readFile(new URL("../js/README.md", import.meta.url), "utf8");
const counts = new Set(["n", "steps", "substeps", "levels", "tile"]);
const namespace = (group, precision) => group ? module[group][precision] : module[precision];
const map = (v, fn) => Array.isArray(v) ? v.map(x => map(x, fn)) : fn(v);
const roundResult = v => v === null ? null : typeof v === "number" ? Math.fround(v) : Array.isArray(v) ? v.map(roundResult) : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, roundResult(x)]));
function exact(x) {
  let den = 1;
  while (!Number.isInteger(x * den)) den *= 2;
  return den === 1 ? BigInt(x) : {num: BigInt(x * den), den: BigInt(den)};
}
for (const row of catalog) {
  if (row.f64 === "-") continue;
  const binding = aliases[row.function];
  if (!binding) {
    test(`unbound ${row.function} has a page reason`, () => assert.ok(page.includes(`\`${row.function}\``)));
    continue;
  }
  const [group, member] = binding;
  const params = types.match(new RegExp(`^  ${member}\\(([^\\n]+)\\):`, "m"))[1].split(", ").map(p => p.split(":")[0]);
  const native = await readFile(new URL(`../../src/${row.module}.rs`, import.meta.url), "utf8");
  const signature = native.slice(native.indexOf(`pub fn ${row.function}`));
  const open = signature.indexOf("(");
  let depth = 1, close = open + 1;
  while (depth) {
    if (signature[close] === "(") depth++;
    if (signature[close] === ")") depth--;
    close++;
  }
  close--;
  const names = split(signature.slice(open + 1, close)).map(p => p.split(":")[0]);
  // Vector-only functions have no catalog example; use their page's simple vector shape.
  const inputs = row.example ? Object.fromEntries(names.map((name, i) => [name, expression(split(row.example)[i])])) : {a: [1, 2, 3], b: [3, 2, 1]};
  if (inputs.shells) Object.assign(inputs, inputs.shells);
  if (inputs.corr) [inputs.pos_c, inputs.vel_c] = inputs.corr;
  if (inputs.mu) inputs.n = inputs.mu.length;
  else if (inputs.pos) inputs.n = inputs.pos.length;
  else if (inputs.vel) inputs.n = inputs.vel.length;
  const rename = {totalMass: "total_mass", virialRadius: "virial_radius", rCrit: "r_crit"};
  const args = params.map(p => {
    const value = inputs[rename[p] ?? p];
    assert.notEqual(value, undefined, `${row.function}: ${p}`);
    return Array.isArray(value) ? value.flat(Infinity) : value;
  });
  for (const precision of ["f64", "f32"]) {
    const api = namespace(group, precision);
    for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"]]) {
      test(`${group || "plain"}.${precision}.${member}${suffix} matches the register example or is absent`, () => {
        if (row[column] === "-") {
          assert.equal(api[member + suffix], undefined);
          return;
        }
        assert.equal(typeof api[member + suffix], "function", `${row.function}: missing ${suffix}`);
        const real = params.findIndex(p => !counts.has(p));
        const badArgs = [...args];
        badArgs[real] = Array.isArray(args[real]) ? [column === "f32" ? 2 ** 128 : 2n ** 53n + 1n] : column === "f32" ? 2 ** 128 : 2n ** 53n + 1n;
        assert.throws(() => api[member + suffix](...badArgs), NbodyError);
        const converted = args.map((v, i) => counts.has(params[i]) ? v : map(v, column === "f32" ? Math.fround : exact));
        const expected = (column === "f32" ? namespace(group, "f32") : api)[member](...args.map((v, i) => column === "f32" && !counts.has(params[i]) ? map(v, Math.fround) : v));
        assert.deepEqual(api[member + suffix](...converted), column === "f32" ? roundResult(expected) : expected);
      });
    }
  }
}

test("coverage detects a missing form", () => {
  const probe = {...module.f64};
  delete probe.hillRadiusRatio;
  assert.throws(() => assert.equal(typeof probe.hillRadiusRatio, "function"));
});

test("ratio conversion reduces before rounding and rounds nonintegral values once", () => {
  const numerator = 2n ** 53n + 1n;
  assert.deepEqual(module.f64.scaleRatio({num: numerator, den: 3n}, [1n, 0n, 0n]),
    module.f64.scale(Number(numerator / 3n), [1, 0, 0]));
  // Separately rounding these large parts would lose an ulp below 1.
  const den = 2n ** 63n - 1n;
  assert.deepEqual(module.f64.scaleRatio({num: den - 1024n, den}, [1n, 0n, 0n]),
    module.f64.scale(1 - Number.EPSILON / 2, [1, 0, 0]));
  assert.deepEqual(module.f64.scaleRatio({num: 1n, den: 3n}, [1n, 0n, 0n]),
    module.f64.scale(1 / 3, [1, 0, 0]));
});

test("F32 rejects overflowing results and keeps a subnormal result", () => {
  assert.throws(() => module.f64.scaleF32(2 ** 127, [2, 0, 0]), NbodyError);
  assert.deepEqual(module.f64.scaleF32(2 ** -149, [1, 0, 0]), [2 ** -149, 0, 0]);
});
