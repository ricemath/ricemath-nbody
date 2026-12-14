import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { promisify } from "node:util";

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
    "Functions",
    "Errors",
    "Install",
    "Quick start",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `missing section ${title}`);
  }
  assert.ok(!doc.includes("TODO"));
  assert.match(doc, /owner steps/i);
});

await test("Given every function guide, when replayed, then each formula has the shown result", async (): Promise<void> => {
  const { load } = await import("../../wasm/js/nbody.js");
  const { setEngine } = await import("../src/engine.ts");
  const { replayFormula } = await import("./page-examples.ts");
  const path = process.env.RICEMATH_NBODY_WASM;
  assert.ok(path);
  setEngine(await load(await readFile(path)));
  const examples = [...doc.matchAll(/```excel\n([^`]+)\n```\n\n```text\n([^`]+)\n```/g)];
  assert.ok(examples.length >= 45, "quick starts and every function need examples");
  for (const example of examples) {
    assert.equal(replayFormula(example[1] ?? ""), example[2], example[1]);
  }
  const sections = doc.split(/^### /m).slice(1);
  assert.equal(sections.length, 43);
  for (const section of sections) {
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Install",
      "Quick start",
      "Number types",
      "Accuracy",
      "Release notes",
      "Help",
      "Technical notes",
      "Method",
    ]) {
      assert.ok(
        section.includes(`**${label}:**`),
        `${section.split("\n")[0] ?? "section"} lacks ${label}`,
      );
    }
    assert.ok(section.includes("```excel\n"));
    assert.ok(section.includes("| Name | Type and size | Unit | Meaning | Limits |"));
  }
});
