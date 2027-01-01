// Checks the names of wasm/js/nbody.d.ts against wasm/js/nbody.js and the module.
// Usage: node check-types.mjs <module.wasm>
// Standard library only. Exit 1 on any difference.
import { readFile } from "node:fs/promises";

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error("usage: node check-types.mjs <module.wasm>");
  process.exit(2);
}
const js = new URL("../js/nbody.js", import.meta.url);
const dir = new URL("../js/", import.meta.url);
const source = await readFile(js, "utf8");
const types = await readFile(new URL("nbody.d.ts", dir), "utf8");
const pkg = JSON.parse(await readFile(new URL("package.json", dir), "utf8"));
const problems = [];

/** @param {Set<string>} a @param {Set<string>} b @param {string} what */
function same(a, b, what) {
  for (const x of a) if (!b.has(x)) problems.push(`${what}: ${x} only on the left`);
  for (const x of b) if (!a.has(x)) problems.push(`${what}: ${x} only on the right`);
}

if (/^export\s*\{/m.test(source) || /^export\s+default/m.test(source)) {
  problems.push("nbody.js uses `export {` or `export default`");
}
const declared = (text, pattern) => new Set([...text.matchAll(pattern)].map((x) => x[1]));
const jsValues = declared(source, /^export\s+(?:async\s+)?(?:const|let|var|function\*?|class)\s+(\w+)/gm);
const imported = await import(js.href);
same(jsValues, new Set(Object.keys(imported)), "value exports of nbody.js against its module object");
const dtsValues = declared(types, /^export\s+declare\s+(?:const|let|var|function|class)\s+(\w+)/gm);
same(jsValues, dtsValues, "value exports of nbody.js (left) against nbody.d.ts (right)");

const body = types.match(/^export interface Functions extends FunctionsNumberForms \{\n([\s\S]*?)\n\}/m);
if (!body) problems.push("nbody.d.ts has no interface Functions");
const forms = types.match(/^export interface FunctionsNumberForms \{\n([\s\S]*?)\n\}/m);
const members = declared((body?.[1] ?? "") + "\n" + (forms?.[1] ?? ""), /^\s+(\w+)\(/gm);
const m = await imported.load(await readFile(wasmPath));
same(members, new Set(Object.keys(m.f64)), "Functions (left) against Object.keys(f64) (right)");
same(members, new Set(Object.keys(m.f32)), "Functions (left) against Object.keys(f32) (right)");

// Nested namespaces have the same declaration/runtime contract as the plain functions.
for (const [type, group] of [["HybridFunctions", "hybrid"], ["TreeFunctions", "tree"], ["UnitFunctions", "units"]]) {
  const declaration = types.match(new RegExp(`^export interface ${type} extends ${type}NumberForms \\{\\n([\\s\\S]*?)\\n\\}`, "m"));
  const generated = types.match(new RegExp(`^export interface ${type}NumberForms \\{\\n([\\s\\S]*?)\\n\\}`, "m"));
  if (!declaration || !generated) problems.push(`missing interface ${type}`);
  const expected = declared((declaration?.[1] ?? "") + "\n" + (generated?.[1] ?? ""), /^\s+(\w+)\(/gm);
  for (const precision of ["f64", "f32"]) {
    same(expected, new Set(Object.keys(m[group][precision])), `${type} against ${group}.${precision}`);
  }
}

// The package is published as @ricemath/nbody (wasm/tests/package.mjs checks the tarball).
if ("private" in pkg) problems.push("package.json has a private key");
if (!pkg.files?.includes("nbody.wasm")) problems.push("package.json files does not list nbody.wasm");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  if (pkg[key] && Object.keys(pkg[key]).length) problems.push(`package.json has ${key}`);
}

for (const p of problems.slice(0, 20)) console.error(p);
if (problems.length) {
  console.error(`types check: ${problems.length} differences`);
  process.exit(1);
}
console.log(`types check: ${jsValues.size} value exports and ${members.size} members agree`);
