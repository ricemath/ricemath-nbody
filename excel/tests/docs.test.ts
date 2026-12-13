import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { promisify } from "node:util";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { load } from "../../wasm/js/nbody.js";

const run = promisify(execFile);
const doc = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->\n```text\n";

function block(start: number, fence: string): string {
  const end = doc.indexOf(fence, start);
  assert.ok(end >= 0, "unterminated code block");
  return doc.slice(start, end);
}

await test("Given the example, when run, then its output equals the block of the document", async (): Promise<void> => {
  const path = process.env.RICEMATH_NBODY_WASM;
  assert.ok(path, "RICEMATH_NBODY_WASM must name the built wasm module");
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "marker line not found in docs/excel.md");
  const expected = block(at + marker.length, "```")
    .trimEnd()
    .split("\n");
  const { stdout } = await run(
    process.execPath,
    ["--experimental-strip-types", exampleUrl.pathname, path],
    { encoding: "utf8" },
  );
  const actual = stdout.trimEnd().split("\n");
  for (const [index, line] of actual.entries()) {
    assert.equal(expected[index], line, `docs/excel.md output line ${String(index + 1)} differs`);
  }
  assert.equal(expected.length, actual.length, "output line count differs");
});

await test("Given the document, when read, then its ts block equals the example source", async (): Promise<void> => {
  const source = await readFile(exampleUrl, "utf8");
  const start = "```ts\n";
  const at = doc.indexOf(start);
  assert.ok(at >= 0, "ts block not found in docs/excel.md");
  assert.equal(block(at + start.length, "\n```"), source.trimEnd());
});

await test("Given functions.json, when compared, then the document names every id", async (): Promise<void> => {
  const json = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(json.functions.length > 0);
  for (const { id } of json.functions) {
    assert.ok(doc.includes(`\`NBODY.${id}\``), `docs/excel.md does not name NBODY.${id}`);
  }
});

await test("Given the document, when read, then it has the sections and no TODO", (): void => {
  for (const title of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `missing section ${title}`);
  }
  assert.ok(!doc.includes("TODO"));
  assert.match(doc, /owner steps/i);
});

function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function operand(text: string): number | number[][] {
  const t = text.trim();
  return t.startsWith("{") ? [t.slice(1, -1).split(",").map(Number)] : Number(t);
}

await test("Given each formula example, when replayed through the binding code, then it prints the value of the page", async (): Promise<void> => {
  const path = process.env.RICEMATH_NBODY_WASM;
  assert.ok(path, "RICEMATH_NBODY_WASM must name the built wasm module");
  setEngine(await load(await readFile(path)));
  const found = [...doc.matchAll(/<!-- excel-example: (\w+) -->\n```text\n(.*?)\n```/g)];
  assert.ok(found.length >= 39, "an example for each function and the quick start");
  const table = functions as unknown as Record<string, (...a: unknown[]) => unknown>;
  for (const match of found) {
    const line = match[2] ?? "";
    const [formula = "", shown = ""] = line.split(" -> ");
    const call = /^=NBODY\.(\w+)\((.*)\)$/.exec(formula);
    assert.ok(call, `formula of ${match[1] ?? ""}`);
    const args = (call[2] ?? "").split(/,(?![^{]*\})/).map(operand);
    let text: string;
    try {
      const value = table[(call[1] ?? "").toLowerCase()]?.(...args);
      const cells = typeof value === "number" ? [value] : (value as number[][]).flat();
      text = cells.map(show).join(" ");
    } catch (error: unknown) {
      const code = (error as { code?: unknown }).code;
      text = `${String(code)} (${error instanceof Error ? error.message : String(error)})`;
    }
    assert.equal(text, shown, `example ${match[1] ?? ""} differs`);
  }
});
