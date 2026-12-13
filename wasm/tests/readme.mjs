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
  "# @ricemath/nbody, for JavaScript and TypeScript", "## Install", "## Quick start", "## Functions",
  "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
];

test("sections are in the order of the row", () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test("every link starts with https://", () => {
  const bad = [];
  lines.forEach((l, i) => {
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) if (!m[1].startsWith("https://") && !m[1].startsWith("#")) bad.push(`line ${i + 1}: ${m[1]}`);
    for (const m of l.matchAll(/\b(?:https?|ftp):\/\/[^\s)`]*/g)) if (!m[0].startsWith("https://")) bad.push(`line ${i + 1}: ${m[0]}`);
  });
  assert.deepEqual(bad, [], "links that do not start with https://");
});

test("no line names ricemath-nbody-rust", () => {
  const bad = [];
  lines.forEach((l, i) => { if (l.includes("ricemath-nbody-rust")) bad.push(`line ${i + 1}: ${l}`); });
  assert.deepEqual(bad, [], "lines that name ricemath-nbody-rust");
});

// Each js block that a text block follows runs, and its output must equal the text block.
// Blocks under "## Functions" run after the shared values block (the first js block of that section).
test("every example block prints the text block after it", () => {
  const blocks = [...readme.matchAll(/```(js|text)\n([\s\S]*?)```/g)].map((m) => ({ kind: m[1], body: m[2], at: m.index }));
  const functionsAt = readme.indexOf("\n## Functions");
  const errorsAt = readme.indexOf("\n## Errors");
  const shared = blocks.find((b) => b.kind === "js" && b.at > functionsAt);
  assert.ok(shared, "no shared values block under Functions");
  const candidates = [process.env.NBODY_WASM, join(root, "target/wasm/ricemath_nbody_wasm.wasm"), join(root, "wasm/js/nbody.wasm")];
  const wasm = candidates.find((p) => p && existsSync(p));
  assert.ok(wasm, "no built .wasm file: build the module first");
  const work = mkdtempSync(join(tmpdir(), "nbody-readme-"));
  let ran = 0;
  try {
    copyFileSync(join(root, "wasm/js/nbody.js"), join(work, "nbody.js"));
    copyFileSync(wasm, join(work, "nbody.wasm"));
    writeFileSync(join(work, "package.json"), JSON.stringify({ type: "module" }));
    blocks.forEach((b, i) => {
      const next = blocks[i + 1];
      if (b.kind !== "js" || !next || next.kind !== "text" || b === shared) return;
      const inFunctions = b.at > functionsAt && b.at < errorsAt;
      const code = (inFunctions ? shared.body + "\n" : "") + b.body;
      writeFileSync(join(work, "example.mjs"), code.replaceAll('"@ricemath/nbody"', '"./nbody.js"'));
      const out = execFileSync("node", ["example.mjs"], { cwd: work, encoding: "utf8" });
      assert.equal(out.trimEnd(), next.body.trimEnd(), `example at offset ${b.at}`);
      ran += 1;
    });
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
  assert.ok(ran >= 2 + 43, `only ${ran} examples ran`);
});

test("each function of the type file has its own section", () => {
  const dts = readFileSync(join(root, "wasm/js/nbody.d.ts"), "utf8");
  const fns = dts.split("export interface Functions")[1].split("export interface ModuleExports")[0];
  const names = [...fns.matchAll(/^  (\w+)\(/gm)].map((m) => m[1]).filter((n) => n !== "call");
  const missing = names.filter((n) => !readme.includes(`\n### \`${n}\`\n`));
  assert.deepEqual(missing, []);
  assert.equal(names.length, 43);
});
