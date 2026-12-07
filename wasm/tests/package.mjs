// The npm package @ricemath/nbody from an `npm pack` tarball: file list, install, load().
// Usage: bash wasm/build-npm.sh && node --test wasm/tests/package.mjs
// Recorded results: $NBODY_FIXTURE_RESULTS, else target/wasm/fixture_results.tsv, else the
// native example `fixture_results` is run once (cargo). Standard library and npm only.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm/js");
const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
const staged = ["nbody.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

/** @returns {string} the recorded native results (TSV rows "R type name label args results status detail") */
function fixtureRows() {
  const given = process.env.NBODY_FIXTURE_RESULTS || join(root, "target/wasm/fixture_results.tsv");
  if (existsSync(given)) return readFileSync(given, "utf8");
  return execFileSync("cargo", ["run", "--locked", "--quiet", "-p", "ricemath-nbody-wasm", "--example", "fixture_results"],
    { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
}

const scratch = new DataView(new ArrayBuffer(8));
/** @param {number} x */
const hexOf = (x) => { scratch.setFloat64(0, x); return scratch.getBigUint64(0).toString(16).padStart(16, "0"); };
/** @param {string} h */
const valueOf = (h) => { scratch.setBigUint64(0, BigInt(`0x${h}`)); return scratch.getFloat64(0); };
/** @param {string} field */
const hexes = (field) => (field === "-" ? [] : field.split(","));

// One recorded f64 energy row with status 0: the value both load forms must give.
const row = fixtureRows().split("\n").map((l) => l.split("\t"))
  .find((f) => f[0] === "R" && f[1] === "f64" && f[2] === "energy" && f[6] === "0");
assert.ok(row, "no recorded f64 energy row with status 0");
const args = hexes(row[4]).map(valueOf);
const want = hexes(row[5]);

const work = mkdtempSync(join(tmpdir(), "nbody-npm-"));
process.on("exit", () => rmSync(work, { recursive: true, force: true }));

test("build-npm.sh output is staged in wasm/js", () => {
  for (const f of staged) assert.ok(existsSync(join(pkgDir, f)), `wasm/js/${f} missing: run wasm/build-npm.sh`);
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m);
  assert.equal(pkg.version, cargo?.[1], "package.json version differs from the root Cargo.toml");
  assert.equal(pkg.private, undefined, "package.json still has a private key");
});

/** @type {string} */
let tarball = "";
test("npm pack lists the .wasm file and only files of the files list", () => {
  const out = execFileSync("npm", ["pack", "--json", "--pack-destination", work], { cwd: pkgDir, encoding: "utf8" });
  const [info] = JSON.parse(out);
  tarball = join(work, info.filename);
  const paths = info.files.map((/** @type {{path: string}} */ f) => f.path).sort();
  const allowed = new Set([...pkg.files, "package.json"]);
  for (const p of paths) assert.ok(allowed.has(p), `tarball holds ${p}, not in "files"`);
  for (const f of pkg.files) assert.ok(paths.includes(f), `tarball lacks ${f}`);
  assert.ok(paths.includes("nbody.wasm"));
  console.log(`npm pack files: ${paths.join(" ")}`);
});

test("installed package: load() with no argument and load(bytes) give the recorded value", async () => {
  const app = join(work, "app");
  execFileSync("mkdir", ["-p", app]);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "probe", private: true, type: "module" }));
  execFileSync("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", tarball], { cwd: app, stdio: "ignore" });
  // A module inside the app folder resolves the bare name as a user's code does.
  writeFileSync(join(app, "probe.mjs"), 'export * from "@ricemath/nbody";\n');
  const nbody = await import(pathToFileURL(join(app, "probe.mjs")).href);

  const bare = await nbody.load();
  assert.deepEqual(bare.f64.call("energy", args).map(hexOf), want);

  const bytes = await readFile(join(app, "node_modules/@ricemath/nbody/nbody.wasm"));
  const given = await nbody.load(bytes);
  assert.deepEqual(given.f64.call("energy", args).map(hexOf), want);
  assert.equal(given.version, bare.version);
});
