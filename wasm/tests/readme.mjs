// wasm/js/README.md: the Node example runs on the built package and prints what its comments say;
// section order; every link starts with https://; no line names the old repository.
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

const sections = [
  "# @ricemath/nbody", "## Install", "## Example (Node)", "## Example (browser)", "## Functions",
  "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence",
];

test("sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test("every link starts with https://", () => {
  const bad = [];
  lines.forEach((l, i) => {
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) if (!m[1].startsWith("https://")) bad.push(`line ${i + 1}: ${m[1]}`);
    for (const m of l.matchAll(/\b(?:https?|ftp):\/\/[^\s)`]*/g)) if (!m[0].startsWith("https://")) bad.push(`line ${i + 1}: ${m[0]}`);
  });
  assert.deepEqual(bad, [], "links that do not start with https://");
});

test("no line names ricemath-nbody-rust", () => {
  const bad = [];
  lines.forEach((l, i) => { if (l.includes("ricemath-nbody-rust")) bad.push(`line ${i + 1}: ${l}`); });
  assert.deepEqual(bad, [], "lines that name ricemath-nbody-rust");
});

test("the first Node example prints the output of its comments", () => {
  const start = readme.indexOf("## Example (Node)");
  const block = readme.slice(start).match(/```js\n([\s\S]*?)```/);
  assert.ok(block, "no js block in the Node example section");
  const code = block[1];
  const expected = code.split("\n")
    .filter((l) => l.includes("console.log") && l.includes("// "))
    .map((l) => l.slice(l.lastIndexOf("// ") + 3));
  assert.ok(expected.length >= 2, "the example needs expected output in comments");

  const candidates = [process.env.NBODY_WASM, join(root, "target/wasm/ricemath_nbody_wasm.wasm"), join(root, "wasm/js/nbody.wasm")];
  const wasm = candidates.find((p) => p && existsSync(p));
  assert.ok(wasm, "no built .wasm file: build the module first");

  // Same layout as the package: nbody.js and nbody.wasm side by side, bare name resolved to ./nbody.js.
  const work = mkdtempSync(join(tmpdir(), "nbody-readme-"));
  try {
    copyFileSync(join(root, "wasm/js/nbody.js"), join(work, "nbody.js"));
    copyFileSync(wasm, join(work, "nbody.wasm"));
    writeFileSync(join(work, "package.json"), JSON.stringify({ type: "module" }));
    writeFileSync(join(work, "example.mjs"), code.replace('"@ricemath/nbody"', '"./nbody.js"'));
    const out = execFileSync("node", ["example.mjs"], { cwd: work, encoding: "utf8" });
    assert.deepEqual(out.trimEnd().split("\n"), expected);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
