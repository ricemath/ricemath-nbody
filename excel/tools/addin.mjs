import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: /false|string/.test(type) ? "any" : "number",
  dimensionality: /\[\]\[\]|^R$/.test(type.trim()) ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(/\/\*\*([\s\S]*?)\*\/\s*(export[^;{]+)/g)) {
      const doc = match[1]
        .split("\n")
        .map((line) => line.replace(/^\s*\*?\s?/, ""))
        .join("\n")
        .trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${id}: missing description`);
      let declaration = match[2];
      const alias = /export const \w+: (\w+) =/.exec(declaration)?.[1];
      if (alias) declaration = new RegExp(`type ${alias} = ([\\s\\S]*?);`).exec(source)?.[1] ?? "";
      const signature = /\(([\s\S]*?)\)\s*(?::|=>)\s*([\w[\]| ]+)/.exec(declaration);
      if (!signature) fail(`${id}: unsupported signature`);
      const parameters = signature[1]
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [name, type] = p.trim().split(/:\s*/);
          const text = new RegExp(`@param ${name}([^\\n]*)`).exec(doc)?.[1].trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          return { name, description: text, ...shape(type) };
        });
      const named = signature[2].trim();
      const aliased = /^[A-Z]\w*$/.test(named)
        ? new RegExp(`type ${named} = ([^;]+);`).exec(source)?.[1]
        : undefined;
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: shape(aliased && /string/.test(aliased) ? aliased : named),
      });
    }
  }
  if (!functions.length || new Set(functions.map((f) => f.id)).size !== functions.length)
    fail("Missing or duplicate custom functions");
  return { functions };
}
function functionsJson(check) {
  const generated = `${JSON.stringify(metadata(), null, 2)}\n`;
  const path = "generated/functions.json";
  if (check) {
    const actual = read(path).split("\n"),
      expected = generated.split("\n");
    const line = expected.findIndex((value, index) => value !== actual[index]);
    if (line >= 0 || actual.length !== expected.length) {
      const index = line < 0 ? expected.length : line;
      const id = expected
        .slice(0, index + 1)
        .join("\n")
        .match(/"id": "[^"]+"/g)
        ?.at(-1);
      fail(`${path}:${index + 1}: ${id ?? "metadata"} differs`);
    }
  } else {
    mkdirSync(join(root, "generated"), { recursive: true });
    writeFileSync(join(root, path), generated);
  }
}
// Validate the manifest's XML subset without a dependency or an external entity reader.
function xmlTags(xml) {
  const stack = [],
    tags = [];
  let roots = 0;
  for (const token of xml
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/<\?xml[^?]*\?>/, "")
    .match(/<[^>]*>|[^<]+|</g) ?? []) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+="[^"<>]*")*)\s*(\/?)>$/.exec(token);
    if (!tag) fail("Malformed XML tag");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Mismatched XML tag");
    } else {
      if (!stack.length && ++roots > 1) fail("Multiple XML roots");
      const attributes = [...tag[3].matchAll(/([\w:.-]+)="([^"]*)"/g)];
      if (attributes.some((a) => /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(a[2])))
        fail("Malformed XML attribute");
      if (new Set(attributes.map((a) => a[1])).size !== attributes.length)
        fail("Duplicate XML attribute");
      tags.push({ name: tag[2], attrs: Object.fromEntries(attributes.map((a) => [a[1], a[2]])) });
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("Incomplete XML");
  return tags;
}
const resources = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function checkManifest() {
  const xml = read("manifest.xml"),
    tags = xmlTags(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid manifest Id");
  if (!xml.includes(`<Version>${JSON.parse(read("package.json")).version}.0</Version>`))
    fail("Manifest Version mismatch");
  const namespace = tags.find((t) => t.name === "Namespace")?.attrs.resid;
  if (
    !tags.some(
      (t) => t.name === "bt:String" && t.attrs.id === namespace && t.attrs.DefaultValue === "NBODY",
    )
  )
    fail("Namespace must be NBODY");
  const urls = tags.filter(
    (t) => t.name === "bt:Url" || /^https?:/.test(t.attrs.DefaultValue ?? ""),
  );
  const ids = new Set(urls.map((t) => t.attrs.id));
  for (const tag of tags)
    if (tag.attrs.resid && !ids.has(tag.attrs.resid) && tag.name !== "Namespace")
      fail(`Missing resource ${tag.attrs.resid}`);
  for (const { attrs } of urls) {
    const url = new URL(attrs.DefaultValue);
    const source = resources[url.pathname.slice(1)];
    if (
      url.origin !== "https://localhost:3000" ||
      !source ||
      url.search ||
      url.hash ||
      !existsSync(join(root, source))
    )
      fail(`Missing build resource ${url.href}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  out = resolve(out);
  execFileSync(
    "tsc",
    ["-p", join(root, "tsconfig.json"), "--rootDir", resolve(root, ".."), "--outDir", out],
    { stdio: "inherit" },
  );
  for (const [dest, source] of Object.entries({
    ...resources,
    "wasm/js/nbody.js": "../wasm/js/nbody.js",
    "excel/manifest.xml": "manifest.xml",
  })) {
    if (dest.endsWith(".js") && source.endsWith(".ts")) continue;
    mkdirSync(dirname(join(out, dest)), { recursive: true });
    cpSync(join(root, source), join(out, dest));
  }
  const wasm = join(root, "../target/wasm/ricemath_nbody_wasm.wasm");
  if (existsSync(wasm)) cpSync(wasm, join(out, "excel/src/ricemath_nbody_wasm.wasm"));
  else console.log("SKIPPED: WebAssembly module is not built");
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
