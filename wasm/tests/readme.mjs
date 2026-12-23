// wasm/js/README.md: section order; every link starts with https:// or #; every function of nbody.d.ts has a section
// with the parts of the row; every js example block runs on the built package and prints the text block after it.
// Usage: node --test wasm/tests/readme.mjs  (needs target/wasm/ricemath_nbody_wasm.wasm or wasm/js/nbody.wasm,
// or the path in $NBODY_WASM). Standard library only.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const readme = readFileSync(join(root, "wasm/js/README.md"), "utf8");
const lines = readme.split("\n");
const types = readFileSync(join(root, "wasm/js/nbody.d.ts"), "utf8");

const sections = [
  "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Uncertainty", "## Accuracy",
  "## Release notes", "## Help", "## Technical notes",
];

test("sections are in the order of the row", () => {
  assert.equal(lines[0], "# @ricemath/nbody, for JavaScript and TypeScript");
  const found = lines.filter((l) => /^## /.test(l));
  assert.deepEqual(found, sections);
  assert.ok(readme.includes("<!-- user-page -->"));
});

test("every link starts with https:// or #", () => {
  const bad = [];
  lines.forEach((l, i) => {
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) if (!/^(https:\/\/|#)/.test(m[1])) bad.push(`line ${i + 1}: ${m[1]}`);
    for (const m of l.matchAll(/\b(?:https?|ftp):\/\/[^\s)`]*/g)) if (!m[0].startsWith("https://")) bad.push(`line ${i + 1}: ${m[0]}`);
  });
  assert.deepEqual(bad, [], "links that do not start with https:// or #");
});

test("no line names ricemath-nbody-rust", () => {
  const bad = [];
  lines.forEach((l, i) => { if (l.includes("ricemath-nbody-rust")) bad.push(`line ${i + 1}: ${l}`); });
  assert.deepEqual(bad, [], "lines that name ricemath-nbody-rust");
});

test("every function of nbody.d.ts has its own section with all parts", () => {
  const fnTypes = types.slice(types.indexOf("export interface Functions"), types.indexOf("export interface ModuleExports"));
  const names = [...fnTypes.matchAll(/^ {2}(\w+)\(.*\): .*;$/gm)].map((m) => m[1]).filter((n) => n !== "call");
  assert.ok(names.length >= 40);
  const body = readme.split("\n## Technical notes")[0];
  for (const n of names) {
    const start = body.indexOf(`\n### \`${n}\`\n`);
    assert.ok(start >= 0, `no section for ${n}`);
    const next = body.indexOf("\n### ", start + 5);
    const sec = body.slice(start, next < 0 ? undefined : next);
    for (const part of ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]) {
      assert.ok(sec.includes(`- **${part}:**`), `${n}: missing ${part}`);
    }
    assert.ok(sec.includes("| Name | Type | Unit | Meaning | Limits |"), `${n}: no inputs table`);
  }
});

function pairs() {
  const out = [];
  const re = /```js\n((?:(?!```)[\s\S])*)```\n\n```text\n([\s\S]*?)```/g;
  for (const m of readme.matchAll(re)) out.push([m[1], m[2]]);
  return out;
}

test("every js example prints the text block after it", () => {
  const all = pairs();
  assert.ok(all.length >= 40, "the page needs the example of each function");
  const candidates = [process.env.NBODY_WASM, join(root, "target/wasm/ricemath_nbody_wasm.wasm"), join(root, "wasm/js/nbody.wasm")];
  const wasm = candidates.find((p) => p && existsSync(p));
  assert.ok(wasm, "no built .wasm file: build the module first");
  // Same layout as the package: nbody.js and nbody.wasm side by side, bare name resolved to ./nbody.js.
  const work = mkdtempSync(join(tmpdir(), "nbody-readme-"));
  try {
    copyFileSync(join(root, "wasm/js/nbody.js"), join(work, "nbody.js"));
    copyFileSync(wasm, join(work, "nbody.wasm"));
    writeFileSync(join(work, "package.json"), JSON.stringify({ type: "module" }));
    all.forEach(([code, expected], i) => {
      writeFileSync(join(work, `example${i}.mjs`), code.replace('"@ricemath/nbody"', '"./nbody.js"'));
      const out = execFileSync("node", [`example${i}.mjs`], { cwd: work, encoding: "utf8" });
      assert.equal(out.trimEnd(), expected.trimEnd(), `example ${i}:\n${code}`);
    });
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
