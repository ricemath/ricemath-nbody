"""Make the PHP declarations, the PHP wrapper class and the function table of the page.

Usage: tools/gen_php.py [--check]

The input is the C headers in capi/include/. The outputs are php/src/declarations.h,
php/src/NBody.php and the table between two marker comments in php/README.md.
With --check the tool writes nothing and fails when a file differs.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    "ricemath_nbody.h",
    "ricemath_nbody_hybrid.h",
    "ricemath_nbody_uncertain.h",
    "ricemath_nbody_x13.h",
)
BEGIN = "<!-- functions-table:begin -->"
END = "<!-- functions-table:end -->"
STATE = ("pos", "vel", "mu", "pos_c", "vel_c")
PER_ONE = ("mu", "r_crit")
SIZES = {
    "momentum": 3,
    "angular_momentum": 3,
    "add": 3,
    "sub": 3,
    "scale": 3,
    "cross": 3,
    "linear_closest_approach": 2,
    "merge_pair": 7,
    "inertia_tensor": 9,
    "kepler_drift": 6,
    "henon_units_hm86": 3,
    "to_henon_hm86": 3,
    "center_of_mass": 3,
}
UNITS = {
    "mu": "mu (L^3/t^2)",
    "mu1": "mu1 (L^3/t^2)",
    "mu2": "mu2 (L^3/t^2)",
    "mu_body": "mu_body (L^3/t^2)",
    "mu_central": "mu_central (L^3/t^2)",
    "mu_pair": "mu_pair (L^3/t^2)",
    "gm": "gm (L^3/t^2)",
    "pos": "pos (L)",
    "vel": "vel (L/t)",
    "acc": "acc (L/t^2)",
    "softening": "softening (L)",
    "dt": "dt (t)",
    "h": "h (t)",
    "steps": "steps (count)",
    "a": "a (L or vector)",
    "e": "e (no unit)",
    "a1": "a1 (L)",
    "a2": "a2 (L)",
    "r": "r (L)",
    "r_crit": "r_crit (L)",
    "r1": "r1 (L)",
    "r2": "r2 (L)",
    "v1": "v1 (L/t)",
    "v2": "v2 (L/t)",
    "dr": "dr (L)",
    "dv": "dv (L/t)",
    "radius_sum": "radius_sum (L)",
    "theta": "theta (no unit)",
    "tile": "tile (count)",
    "total_mass": "total_mass (M)",
    "virial_radius": "virial_radius (L)",
    "g": "g (L^3/(M t^2))",
    "length": "length (L per unit)",
    "mass": "mass (M per unit)",
    "time": "time (t per unit)",
    "pos_c": "pos_c (L)",
    "vel_c": "vel_c (L/t)",
    "s": "s (no unit)",
    "b": "b (same as a)",
}
RESULTS = {
    "accelerations": "acc (L/t^2), 3 per body",
    "energy": "energy (M L^2/t^2 with mu = G m: L^2/t^2)",
    "momentum": "momentum (L/t), 3 values",
    "angular_momentum": "angular momentum (L^2/t), 3 values",
    "center_of_mass": "Result: pos (L), vel (L/t)",
    "to_center_of_mass_frame": "Result: pos (L), vel (L/t)",
    "min_free_fall_time": "time (t)",
    "min_crossing_time": "time (t)",
    "hill_radius": "radius (L)",
    "virial_ratio": "ratio (no unit)",
    "closest_pair": "Result: i, j (index), distance (L)",
    "linear_closest_approach": "time (t) and distance (L)",
    "linear_collision_time": "Result: present (0 or 1), value (t)",
    "merge_pair": "mu (L^3/t^2), pos (L), vel (L/t): 7 values",
    "changeover_weight": "weight (no unit)",
    "changeover_weight_derivative": "derivative (1/L)",
    "mutual_hill_radius": "radius (L)",
    "moment_of_inertia": "moment (M L^2; with mu: L^5/t^2)",
    "moment_of_inertia_rate": "rate (L^5/t^3 with mu)",
    "inertia_tensor": "9 values (row-major)",
    "pair_semi_major_axis": "axis (L)",
    "pair_eccentricity": "eccentricity (no unit)",
    "min_pair_period": "period (t)",
    "kepler_drift": "pos (L), vel (L/t): 6 values",
    "add": "vector (same unit as input)",
    "sub": "vector (same unit as input)",
    "scale": "vector (same unit as input)",
    "dot": "number (product of units)",
    "cross": "vector (product of units)",
    "norm": "length (same unit as input)",
    "kick": "vel (L/t)",
    "drift": "pos (L)",
    "accelerations_tiled_nhp07": "acc (L/t^2), 3 per body",
    "accelerations_tree_bh86": "acc (L/t^2), 3 per body",
    "henon_units_hm86": "length (L), mass (M), time (t)",
    "to_henon_hm86": "Result: mu, pos, vel in Henon units, unit sizes",
    "to_physical": "Result: pos (L), vel (L/t)",
    "from_physical": "Result: pos (system L), vel (system L/t)",
    "to_jacobi": "Result: pos (L), vel (L/t)",
    "from_jacobi": "Result: pos (L), vel (L/t)",
}
DIRECT = {
    "error_kind": "kind number",
    "error_kind_name": "text",
    "version": "text",
    "note_text": "text",
    "tree_node_size": "bytes",
}


class Param(NamedTuple):
    """One C parameter."""

    name: str
    ctype: str
    const: bool
    ptr: bool


class Func(NamedTuple):
    """One C function."""

    name: str
    ret: str
    params: list


def strip_text(text: str) -> str:
    """Remove comments, preprocessor lines and the extern block."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"^\s*#.*$", "", text, flags=re.MULTILINE)
    text = re.sub(r'extern "C" \{', "", text)
    return re.sub(r"^\s*\}\s*$", "", text, flags=re.MULTILINE)


def parse_param(text: str) -> Param:
    """Parse one parameter text."""
    m = re.match(r"^(const\s+)?([\w ]+?)\s*(\*?)\s*(\w+)$", text.strip())
    if not m:
        message = f"cannot parse parameter: {text}"
        raise ValueError(message)
    return Param(m.group(4), m.group(2).strip(), bool(m.group(1)), bool(m.group(3)))


def parse_headers() -> tuple[dict, list]:
    """Return the struct types (name -> body) and the functions, in order."""
    types: dict = {}
    funcs: list = []
    seen = set()
    for header in HEADERS:
        text = strip_text((ROOT / "capi/include" / header).read_text())
        for m in re.finditer(
            r"typedef struct \{(.*?)\}\s*(\w+);", text, flags=re.DOTALL
        ):
            types.setdefault(m.group(2), " ".join(m.group(1).split()))
        text = re.sub(r"typedef struct \{.*?\}\s*\w+;", "", text, flags=re.DOTALL)
        for stmt in text.split(";"):
            line = " ".join(stmt.split())
            m = re.search(r"([\w ]+?\s*\**)\s*(rm_nbody_\w+)\s*\((.*)\)\s*$", line)
            if not m or m.group(2) in seen:
                continue
            seen.add(m.group(2))
            args = [] if m.group(3).strip() == "void" else m.group(3).split(",")
            funcs.append(
                Func(m.group(2), m.group(1).strip(), [parse_param(a) for a in args])
            )
    return types, funcs


def make_declarations(types: dict, funcs: list) -> str:
    """Write the text of declarations.h."""
    lines = ["/* DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h. */"]
    for name, body in types.items():
        fields = [f"    {f.strip()};" for f in body.split(";") if f.strip()]
        lines.append("typedef struct {\n" + "\n".join(fields) + f"\n}} {name};")
    for f in funcs:
        args = ", ".join(
            f"{'const ' if p.const else ''}{p.ctype}{' *' if p.ptr else ' '}{p.name}"
            for p in f.params
        )
        lines.append(f"{f.ret} {f.name}({args or 'void'});")
    return "\n".join(lines) + "\n"


def camel(text: str) -> str:
    """Turn snake_case into lowerCamelCase."""
    first, *rest = text.split("_")
    return first + "".join(w[:1].upper() + w[1:] for w in rest)


def base_name(name: str) -> str:
    """Return the plain function name without the prefix and the precision or form ending."""
    short = name.removeprefix("rm_nbody_")
    short = re.sub(r"_(propagate|u)$", "", short)
    return re.sub(r"_f32$", "", short)


def out_spec(fname: str, p: Param, count: int, *, has_len: bool) -> list:
    """Return the spec of an output pointer."""
    if p.ctype.startswith("rm_nbody_unit_system_out"):
        return ["U", p.name, p.ctype, 0, False]
    if p.ctype.startswith("rm_measured_out"):
        return ["M", p.name, p.ctype, 0, False]
    if has_len:
        return ["out", p.name, p.ctype, 3, True]
    if p.name == "out_grad":
        return ["og", p.name, p.ctype, count, False]
    if fname.endswith("propagate") and p.name in (
        "out_value",
        "out_std_dev",
        "out_note",
    ):
        return ["out", p.name, p.ctype, count, False]
    size = SIZES.get(base_name(fname), 1) if p.ctype not in ("size_t", "int32_t") else 1
    return ["out", p.name, p.ctype, size, False]


def ptr_spec(f: Func, p: Param, *, has_len: bool) -> list:
    """Return the spec of a pointer parameter."""
    count = 3 if "henon_units" in f.name else 1
    is_acc = base_name(f.name).startswith("accelerations")
    if p.ctype == "void":
        ctype = "float" if f.name.endswith("_f32") else "double"
        return ["nodes", p.name, ctype, 0, False]
    if p.name == "order":
        return ["order", p.name, p.ctype, 0, False]
    if p.name.startswith("out") or (p.name == "acc" and is_acc):
        return out_spec(f.name, p, count, has_len=has_len)
    if f.name.endswith("propagate"):
        return ["corr" if p.name == "corr" else "arr", p.name, p.ctype, 0, False]
    if has_len:
        per = 1 if p.name in PER_ONE or p.name == "close" else 3
        kind = "in" if p.const else ("io" if p.name in STATE else "work")
        return [kind, p.name, p.ctype, per, True]
    return ["vec", p.name, p.ctype, 0, False]


def param_spec(f: Func, i: int) -> list | None:
    """Return the spec of parameter i, or None when it has no own entry."""
    p = f.params[i]
    nxt = f.params[i + 1].name if i + 1 < len(f.params) else ""
    if p.name.endswith("_len") and f.params[i - 1].name + "_len" == p.name:
        return None
    if p.name == "detail":
        return ["d", p.name, p.ctype, 0, False]
    if p.ptr:
        return ptr_spec(f, p, has_len=nxt == p.name + "_len")
    kind = "m" if p.ctype.startswith("rm_measured") else "s"
    return [kind, p.name, p.ctype, 0, False]


def make_spec(f: Func) -> list:
    """Return the list of specs of a function."""
    specs = [param_spec(f, i) for i in range(len(f.params))]
    return [s for s in specs if s]


def php_type(spec: list) -> str:
    """Return the PHP parameter type."""
    kind = spec[0]
    if kind in ("in", "io", "vec", "arr"):
        return "array"
    if kind == "corr":
        return "?array"
    if kind == "m":
        return "Measured"
    return "float" if spec[2] in ("double", "float") else "int"


def user_args(specs: list) -> list:
    """Return the specs that become PHP arguments."""
    return [s for s in specs if s[0] in ("in", "io", "vec", "arr", "corr", "m", "s")]


def result_type(f: Func, specs: list) -> str:
    """Return the PHP return type of a function."""
    if f.ret.startswith("const char"):
        return "string"
    if "detail" not in [p.name for p in f.params]:
        return "int"
    outs = [s for s in specs if s[0] in ("io", "out", "M", "U", "og")]
    if len(outs) != 1:
        return "Result"
    kind, _, ctype, size, _ = outs[0]
    scalar = kind == "out" and size == 1 and not f.name.endswith("propagate")
    if scalar:
        return "int" if ctype in ("size_t", "int32_t") else "float"
    return {"U": "Result", "M": "Measured"}.get(kind, "array")


def php_literal(value: object) -> str:
    """Write a PHP literal for a spec value."""
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int):
        return str(value)
    if isinstance(value, list):
        return "[" + ", ".join(php_literal(v) for v in value) + "]"
    return "'" + str(value) + "'"


def make_method(f: Func) -> str:
    """Write the PHP method of one C function."""
    specs = make_spec(f)
    method = camel(f.name.removeprefix("rm_nbody_"))
    args = []
    for s in user_args(specs):
        decl = f"{php_type(s)} ${camel(s[1])}"
        args.append(decl + (" = null" if s[0] == "corr" else ""))
    ret = result_type(f, specs)
    names = ", ".join(f"${camel(s[1])}" for s in user_args(specs))
    kind = "status" if "detail" in [p.name for p in f.params] else "direct"
    if f.ret.startswith("const char"):
        kind = "string"
    body = f"return Call::run('{f.name}', '{kind}', {php_literal(specs)}, [{names}]);"
    return (
        f"    /** Call {f.name}. */\n"
        f"    public static function {method}({', '.join(args)}): {ret}\n"
        f"    {{\n        {body}\n    }}\n"
    )


def make_class(funcs: list) -> str:
    """Write NBody.php."""
    head = (
        "<?php\n// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h.\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\Nbody;\n\n"
        "/** Static methods, one for each function of the C library. */\n"
        "final class NBody\n{\n"
    )
    return head + "\n".join(make_method(f) for f in funcs) + "}\n"


def groups(funcs: list) -> dict:
    """Group the functions by plain name; keep the order of first sight."""
    out: dict = {}
    for f in funcs:
        out.setdefault(base_name(f.name), []).append(f)
    return out


def plain_words() -> dict:
    """Read the plain words paragraph of each function of docs/pages/functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    out = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title = part.splitlines()[0].strip().strip("`")
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", part, re.DOTALL)
        if m:
            out[title] = m.group(0).strip().replace("\n", " ")
    return out


def table_row(name: str, members: list, words: dict) -> str:
    """Write the page row of one plain function name."""
    first = members[0]
    specs = make_spec(first)
    inputs = (
        ", ".join(UNITS.get(str(s[1]), str(s[1])) for s in user_args(specs)) or "none"
    )
    forms = [camel(m.name.removeprefix("rm_nbody_")) for m in members]
    calls = ", ".join(f"`NBody::{c}`" for c in forms)
    result = RESULTS.get(name) or DIRECT.get(name, "number")
    return f"| {calls} | {inputs} | {result} | {words.get(name, '')} |"


def make_table(funcs: list) -> str:
    """Write the function table of the page."""
    words = plain_words()
    rows = [
        "| PHP calls (precisions and forms) | Inputs (units) | Result (unit) | In plain words |",
        "|---|---|---|---|",
    ]
    rows += [table_row(n, m, words) for n, m in groups(funcs).items()]
    return "\n".join(rows)


def replace_table(page: str, table: str) -> str:
    """Put the table between the two markers of the page."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n{table}\n{END}{tail}"


def outputs() -> dict:
    """Return each output path and its new text."""
    types, funcs = parse_headers()
    names = {f.name for f in funcs}
    omitted = [
        f
        for f in funcs
        if any(
            f.name.endswith(s) and f.name.removesuffix(s) in names
            for s in ("_ratio", "_i64")
        )
    ]
    declarations = make_declarations(types, funcs)
    funcs = [f for f in funcs if f not in omitted]
    page_path = ROOT / "php/README.md"
    page = page_path.read_text()
    new_page = replace_table(page, make_table(funcs)) if BEGIN in page else page
    return {
        ROOT / "php/not-in-this-package.tsv": "# function\treason\n"
        + "".join(
            f"{f.name}\tthe forms of this language come with its own task\n"
            for f in omitted
        ),
        ROOT / "php/src/declarations.h": declarations,
        ROOT / "php/src/NBody.php": make_class(funcs),
        page_path: new_page,
    }


def main() -> int:
    """Write the files, or check them with --check."""
    result = 0
    for path, text in outputs().items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != text:
                sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not current\n")
                result = 1
        else:
            path.write_text(text)
    return result


if __name__ == "__main__":
    sys.exit(main())
