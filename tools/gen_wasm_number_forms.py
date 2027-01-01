"""Generate JavaScript number forms and declarations from the central register."""

import argparse
import csv
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BANNER = "// @generated number forms by tools/gen_wasm_number_forms.py; edit plain members only.\n"
START, END = "// BEGIN NUMBER FORMS\n", "// END NUMBER FORMS\n"
GROUPS = {
    "Functions": ("members", {}),
    "HybridFunctions": ("hybrid", {"c99": "hybrid_c99", "dll98": "hybrid_dll98"}),
    "TreeFunctions": (
        "tree",
        {
            "accelerationsBarnesHut": "accelerations_tree_bh86",
            "accelerationsTiled": "accelerations_tiled_nhp07",
        },
    ),
    "UnitFunctions": (
        "units",
        {"henon": "henon_units_hm86", "toHenon": "to_henon_hm86"},
    ),
}
SUPPORT = """/** Convert a signed 64-bit integer or ratio, rejecting rounded integral values.
 * @param {unknown} value @returns {number} */
function ratioNumber(value) {
  const check = (/** @type {unknown} */ part) => {
    if (typeof part !== "bigint" || part < -(2n ** 63n) || part >= 2n ** 63n) bad("ratio parts must be signed 64-bit bigints");
    return /** @type {bigint} */ (part);
  };
  const pair = typeof value === "bigint" ? {num: value, den: 1n} : value;
  if (typeof pair !== "object" || pair === null || !("num" in pair) || !("den" in pair)) bad("expected a bigint or { num, den }");
  const num = check(pair.num), den = check(pair.den);
  if (den === 0n) bad("ratio denominator must not be zero");
  if (num % den === 0n && BigInt(Number(num / den)) !== num / den) bad("integer cannot be represented exactly as a number");
  return Number(num) / Number(den);
}

/** @param {unknown} value @param {(value: unknown) => number} convert @returns {unknown} */
function mapNumbers(value, convert) {
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {ArrayLike<unknown>} */ (value), x => mapNumbers(x, convert));
  return convert(value);
}

/** @param {unknown} value @returns {number} */
function singleNumber(value) {
  if (typeof value !== "number" || !Number.isFinite(value) || !Number.isFinite(Math.fround(value))) bad("number is outside the finite f32 range");
  return Math.fround(value);
}

/** Round every real result, retaining null and record layouts.
 * @param {unknown} value @returns {unknown} */
function singleResult(value) {
  if (value === null) return null;
  if (typeof value === "number") return singleNumber(value);
  if (Array.isArray(value)) return Object.freeze(value.map(singleResult));
  return Object.freeze(Object.fromEntries(Object.entries(/** @type {object} */ (value)).map(([k, v]) => [k, singleResult(v)])));
}

/** @param {object} target @param {object} single @param {string} name @param {number[]} counts @param {boolean} f32 @param {boolean} ratio */
function numberForms(target, single, name, counts, f32, ratio) {
  const t = /** @type {Record<string, (...args: never[]) => unknown>} */ (target);
  const s = /** @type {Record<string, (...args: never[]) => unknown>} */ (single);
  const plain = t[name], narrow = s[name];
  if (f32) t[name + "F32"] = (...args) => singleResult(narrow(.../** @type {never[]} */ (args.map((v, i) => counts.includes(i) ? v : mapNumbers(v, singleNumber)))));
  if (ratio) t[name + "Ratio"] = (...args) => plain(.../** @type {never[]} */ (args.map((v, i) => counts.includes(i) ? v : mapNumbers(v, ratioNumber))));
}
"""


def replace_block(text: str, body: str) -> str:
    """Replace one generated region, preserving the hand-written binding."""
    block = START + body + END
    if START in text:
        return re.sub(
            re.escape(START) + r"[\s\S]*?" + re.escape(END), lambda _: block, text
        )
    return text + "\n" + block


def outputs() -> dict[Path, str]:
    """Render wrappers and exact type signatures for each existing namespace."""
    js_path, ts_path = (ROOT / "wasm/js" / n for n in ("nbody.js", "nbody.d.ts"))
    js, types = js_path.read_text(), ts_path.read_text()
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        rows = {r["function"]: r for r in csv.DictReader(stream, delimiter="\t")}
    table = dict(re.findall(r'\["(\w+)", "(\w+)", "[^"]+", "[^"]+"\]', js))
    declarations = [
        "export type Ratio = Readonly<{ num: bigint; den: bigint }>;",
        "export type ExactInput = bigint | Ratio;",
        "export type RatioValues = readonly ExactInput[];",
    ]
    calls = []
    for interface, (group, aliases) in GROUPS.items():
        body = re.search(
            rf"export interface {interface}(?: extends \w+)? \{{\n([\s\S]*?)\n\}}",
            types,
        )
        if body is None:
            raise ValueError(interface)
        methods = []
        for name, params, result in re.findall(
            r"^  (\w+)\(([^\n]*)\): ([^\n]+);$", body[1], re.MULTILINE
        ):
            c_name = aliases.get(name, table.get(name, ""))
            if c_name not in rows or "MaybeMeasured" in params:
                continue
            row = rows[c_name]
            if row["ratio"] not in ("rounded", "-"):
                raise ValueError(f"{c_name}: exact ratios need an exact implementation")
            counts = [
                i
                for i, p in enumerate(params.split(", "))
                if p.split(":")[0] in {"n", "steps", "substeps", "levels", "tile"}
            ]
            f32, ratio = row["f32"] != "-", row["ratio"] != "-"
            calls.append(
                f'  for (const t of [f64, f32]) numberForms(t.{group}, f32.{group}, "{name}", {counts}, {str(f32).lower()}, {str(ratio).lower()});'
            )
            if f32:
                methods.append(f"  {name}F32({params}): {result};")
            if ratio:
                converted = []
                for i, p in enumerate(params.split(", ")):
                    key, typ = p.split(": ")
                    converted.append(
                        f"{key}: "
                        + (
                            typ
                            if i in counts
                            else "RatioValues"
                            if typ == "Values"
                            else "ExactInput"
                        )
                    )
                methods.append(f"  {name}Ratio({', '.join(converted)}): {result};")
        declarations += [f"export interface {interface}NumberForms {{", *methods, "}"]
        types = types.replace(
            f"export interface {interface} {{",
            f"export interface {interface} extends {interface}NumberForms {{",
        )
    types = replace_block(types, "\n".join(declarations) + "\n")
    js = replace_block(js, SUPPORT)
    install_start, install_end = "  // BEGIN FORM INSTALL\n", "  // END FORM INSTALL\n"
    install = install_start + "\n".join(calls) + "\n" + install_end
    if install_start in js:
        js = re.sub(
            re.escape(install_start) + r"[\s\S]*?" + re.escape(install_end),
            lambda _: install,
            js,
        )
    else:
        js = js.replace(
            "  return Object.freeze({version, exports, functionNames",
            install + "  return Object.freeze({version, exports, functionNames",
        )
    return {
        p: BANNER + t.removeprefix(BANNER) for p, t in ((js_path, js), (ts_path, types))
    }


def main() -> None:
    """Write generated regions, or report stale outputs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    stale = []
    for path, text in outputs().items():
        if args.check:
            if path.read_text() != text:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.write_text(text)
    if stale:
        raise SystemExit("stale wasm number forms: " + ", ".join(stale))


if __name__ == "__main__":
    main()
