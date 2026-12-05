import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
const root = new URL("../", import.meta.url);
function fixture(run: (dir: string) => void): void {
  const dir = mkdtempSync(join(tmpdir(), "nbody-addin-"));
  try {
    cpSync(root, join(dir, "excel"), { recursive: true });
    run(join(dir, "excel"));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
function command(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
await test("Given JSDoc, when metadata is checked, then 43 typed functions match", (): void => {
  fixture((dir) => {
    assert.equal(command(dir, "functions-json", "--check").status, 0);
    const metadata = JSON.parse(readFileSync(join(dir, "generated/functions.json"), "utf8")) as {
      functions: { id: string; parameters: { type: string; dimensionality: string }[] }[];
    };
    assert.equal(metadata.functions.length, 43);
    assert.equal(new Set(metadata.functions.map((f) => f.id)).size, 43);
    assert.deepEqual(
      metadata.functions
        .find((f) => f.id === "KICK")
        ?.parameters.map((p) => [p.type, p.dimensionality]),
      [
        ["number", "matrix"],
        ["number", "matrix"],
        ["number", "scalar"],
      ],
    );
  });
});
await test("Given changed or incomplete JSDoc, when checked, then failure names KICK", (): void => {
  fixture((dir) => {
    const file = join(dir, "src/functions.ts"),
      original = readFileSync(file, "utf8");
    for (const changed of [
      original.replace("@param vel Velocities", "@param vel Changed velocities"),
      original.replace(/@param vel[^\n]+/, "@param vel"),
      original.replace("Advance velocities with fixed accelerations.", ""),
    ]) {
      writeFileSync(file, changed);
      const before = readFileSync(join(dir, "generated/functions.json"), "utf8");
      const result = command(dir, "functions-json", "--check");
      assert.notEqual(result.status, 0);
      assert.match(String(result.stderr), /KICK/);
      assert.equal(readFileSync(join(dir, "generated/functions.json"), "utf8"), before);
    }
  });
});
await test("Given invalid manifests, when checked, then namespace, resources and XML fail", (): void => {
  fixture((dir) => {
    assert.equal(command(dir, "check-manifest").status, 0);
    const file = join(dir, "manifest.xml"),
      xml = readFileSync(file, "utf8");
    for (const invalid of [
      xml.replace('DefaultValue="NBODY"', 'DefaultValue="WRONG"'),
      xml.replace("functions.html", "missing.html"),
      xml.replace("</Hosts>", "</Broken>"),
      xml.replace("0.1.0.0", "0.2.0.0"),
      xml.replace(/<Id>[^<]+/, "<Id>bad"),
    ]) {
      writeFileSync(file, invalid);
      assert.notEqual(command(dir, "check-manifest").status, 0);
      assert.notEqual(command(dir, "build", join(dir, "dist")).status, 0);
    }
  });
});
await test("Given metadata, when registration loads, then its map has exactly every id", async (): Promise<void> => {
  const associations: string[] = [];
  Object.assign(globalThis, {
    Office: {
      onReady: (): void => {
        associations.push("ready");
      },
    },
    CustomFunctions: {
      associate: (id: string): void => {
        associations.push(id);
      },
    },
  });
  const { functions } = JSON.parse(
    readFileSync(new URL("generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const { registrations } = await import("../src/register.ts");
  assert.deepEqual(Object.keys(registrations).sort(), functions.map((f) => f.id).sort());
  assert.ok(Object.values(registrations).every((fn) => typeof fn === "function"));
  assert.deepEqual(associations, ["ready"]);
});
