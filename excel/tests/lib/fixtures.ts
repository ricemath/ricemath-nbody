import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export async function table(url: URL): Promise<string[][]> {
  return (await readFile(url, "utf8"))
    .split(/\r?\n/)
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split("\t"));
}

export async function fixtureCases(): Promise<Set<string>> {
  const cases = new Set<string>();
  for (const dir of ["fixtures", "data"]) {
    const root = new URL(`../../../tests/${dir}/`, import.meta.url);
    for (const name of await readdir(root)) {
      if (!name.endsWith(".tsv")) continue;
      const [header, ...rows] = await table(new URL(name, root));
      assert.ok(header);
      if (!header.includes("function")) continue;
      for (const row of rows)
        cases.add([row[header.indexOf("function")], row[header.indexOf("case")]].join(" "));
    }
  }
  return cases;
}

export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_NBODY_RESULTS;
  assert.ok(path, "RICEMATH_NBODY_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8")).trimEnd().split(/\r?\n/);
  const rows = lines.filter((line) => line.startsWith("R\t")).map((line) => line.split("\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`);
  assert.ok(rows.length > 0);
  return rows.filter((row) => row[1] === "f64");
}
