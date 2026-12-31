"""Write the Kotlin wrapper files and the function table of the Kotlin page.

Usage: tools/gen_kotlin.py --write | --check

The wrapper files come from the public methods and records of the Java package. The table comes
from the same methods and from docs/pages/functions.md. Standard library only.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/nbody/NBody.java"
KOTLIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/nbody/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
HEADERS = ROOT / "capi/include"
BEGIN = "<!-- generated:functions begin -->"
END = "<!-- generated:functions end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"

SIMPLE = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "boolean": "Boolean",
    "String": "String",
    "void": "Unit",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>",
}
HENON = {"henonUnitsHm86", "toHenonHm86"}
UNITS = {
    "mu": "L³/t²",
    "pos": "L",
    "vel": "L/t",
    "softening": "L",
    "dt": "t",
    "h": "t",
    "r": "L",
    "rCrit": "L",
    "a": "L",
    "gm": "L³/t²",
    "length": "L",
    "mass": "M",
    "time": "t",
}


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str = ""


@dataclass
class Record:
    """One public record of the Java class."""

    name: str
    fields: list[tuple[str, str]] = field(default_factory=list)
    doc: str = ""


def split_params(text: str) -> list[tuple[str, str]]:
    """Split a Java parameter list into (type, name) pairs."""
    pairs = []
    for part in text.split(","):
        words = part.split()
        if words:
            pairs.append((words[0], words[1]))
    return pairs


def clean_doc(block: str) -> str:
    """Return the summary text of one Javadoc block."""
    lines = [re.sub(r"^\s*(/\*\*|\*/|\*)\s?", "", x) for x in block.splitlines()]
    text = " ".join(x.strip() for x in lines)
    text = re.split(r"\s@\w+", " " + text)[0]
    text = re.sub(r"\{@(?:code|link|linkplain)\s+#?([^}(]*)[^}]*\}", r"\1", text)
    text = re.sub(r"<[^>]+>", "", text)
    return re.sub(r"\s+", " ", text).replace("*/", "").strip()


def read_member(line: str, doc: str) -> Method | Record | None:
    """Read a method or a record from one source line."""
    method = re.match(r"\s*public static (\S+) (\w+)\(([^)]*)\) \{", line)
    if method:
        return Method(method[2], method[1], split_params(method[3]), doc)
    record = re.match(r"\s*public record (\w+)\(([^)]*)\)", line)
    if record:
        return Record(record[1], split_params(record[2]), doc)
    return None


def parse_java(text: str) -> tuple[list[Method], list[Record]]:
    """Read the public static methods and the records of the Java class."""
    methods: list[Method] = []
    records: list[Record] = []
    doc_lines: list[str] = []
    in_doc = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("/**"):
            in_doc, doc_lines = True, []
        if in_doc:
            doc_lines.append(line)
            in_doc = not stripped.endswith("*/")
            continue
        member = read_member(line, clean_doc("\n".join(doc_lines)))
        if isinstance(member, Method):
            methods.append(member)
        elif isinstance(member, Record):
            records.append(member)
        if stripped and not stripped.startswith("@"):
            doc_lines = []
    return methods, records


def snake(name: str) -> str:
    """Return the snake case spelling of a camel case name."""
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name).lower()


def c_name(method: Method) -> str:
    """Return the C name that a Java method calls."""
    name = method.name
    suffix = ""
    if name.endswith("Propagate"):
        name, suffix = name[: -len("Propagate")], "_propagate"
    elif any(t == "Measured" for t, _ in method.params):
        suffix = "_u"
    base = snake(name)
    single = base.endswith("_f32") or any(
        t.startswith("float") for t, _ in method.params
    )
    if single and not base.endswith("_f32") and not suffix:
        base += "_f32"
    return "rm_nbody_" + base + suffix


def header_names() -> list[str]:
    """Read the function names of all C headers."""
    names: list[str] = []
    pattern = re.compile(r"\b(rm_nbody_\w+)\s*\([^;]*\);")
    for path in sorted(HEADERS.glob("*.h")):
        names += pattern.findall(path.read_text())
    return names


def missing_rows(methods: list[Method]) -> list[tuple[str, str]]:
    """Return (C name, reason) for each C function with no Java method."""
    have = {c_name(m) for m in methods}
    rows = []
    for name in header_names():
        if name in have:
            continue
        if any(
            name.endswith(s) and name.removesuffix(s) in header_names()
            for s in ("_ratio", "_i64")
        ):
            reason = "the forms of this language come with its own task"
        elif name.endswith(("_f32_u", "_f32_propagate")):
            reason = "the Java package has only the double form of the uncertain call"
        else:
            reason = "the Java package has no public method for this C function"
        rows.append((name, reason))
    return rows


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java in SIMPLE:
        return SIMPLE[java]
    return {
        "UnitSystemUncertain": "UnitSystemValue",
        "Uncertain": "UncertainValue",
    }.get(java, java)


def kotlin_param(pair: tuple[str, str]) -> str:
    """Return one Kotlin parameter, with its default when it has one."""
    java, name = pair
    text = f"{name}: {kotlin_type(java)}"
    if name == "softening":
        return text + (" = 0.0f" if java == "float" else " = 0.0")
    if name == "corr":
        return f"{name}: Array<DoubleArray>? = null"
    return text


def java_arg(pair: tuple[str, str]) -> str:
    """Return the expression that passes one Kotlin parameter to Java."""
    return pair[1] + (".toJava()" if pair[0] == "Measured" else "")


def return_suffix(method: Method) -> tuple[str, str]:
    """Return the Kotlin result type and the conversion that follows the call."""
    if method.name in HENON and method.ret.endswith("[]"):
        single = method.ret == "float[]"
        return ("HenonUnitsF32" if single else "HenonUnits"), ".toHenonUnits()"
    if method.ret in SIMPLE:
        return SIMPLE[method.ret], ""
    return kotlin_type(method.ret), ".toKotlin()"


def kdoc(text: str, indent: str = "") -> str:
    """Return a KDoc comment."""
    return f"{indent}/** {text or 'Calls the Java method of the same name.'} */\n"


def emit_function(method: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    params = ", ".join(kotlin_param(p) for p in method.params)
    args = ", ".join(java_arg(p) for p in method.params)
    ret, convert = return_suffix(method)
    head = kdoc(method.doc)
    call = f"JavaNBody.{method.name}({args}){convert}"
    return f"{head}fun {method.name}({params}): {ret} =\n    {call}\n"


def emit_record(record: Record) -> str:
    """Return a Kotlin data class and its converter for one Java record."""
    fields = ", ".join(f"val {n}: {kotlin_type(t)}" for t, n in record.fields)
    calls = ", ".join(f"{n}()" for _, n in record.fields)
    text = kdoc(record.doc or f"Result {record.name}.")
    text += f"data class {record.name}({fields})\n\n"
    text += f"internal fun JavaNBody.{record.name}.toKotlin(): {record.name} =\n"
    return text + f"    {record.name}({calls})\n"


STATIC_TYPES = """
/** The error of the library. Read `kind()`, `field()` and `reason()` for the detail. */
typealias NBodyException = com.ricemath.nbody.NBodyException

/** The kind of an error of the library. */
typealias ErrorKind = com.ricemath.nbody.ErrorKind

/** A number with a standard deviation, in the unit of the number. 0 means an exact input. */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    internal fun toJava(): com.ricemath.nbody.Measured =
        com.ricemath.nbody.Measured(value, stdDev)

    companion object {
        /** Makes an exact input (standard deviation 0). */
        fun exact(value: Double): Measured = Measured(value, 0.0)
    }
}

/** One output of an uncertain call: value, standard deviation, gradient and notes. */
data class UncertainValue(
    val available: Boolean,
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray,
    val warnings: List<String>,
    val reason: String?,
)

/** The three outputs of the uncertain Henon units call. */
data class UnitSystemValue(
    val length: UncertainValue,
    val mass: UncertainValue,
    val time: UncertainValue,
)

/** The unit sizes of a Henon system, in double precision. */
data class HenonUnits(val length: Double, val mass: Double, val time: Double)

/** The unit sizes of a Henon system, in single precision. */
data class HenonUnitsF32(val length: Float, val mass: Float, val time: Float)

internal fun DoubleArray.toHenonUnits(): HenonUnits = HenonUnits(this[0], this[1], this[2])

internal fun FloatArray.toHenonUnits(): HenonUnitsF32 = HenonUnitsF32(this[0], this[1], this[2])

internal fun com.ricemath.nbody.Uncertain.toKotlin(): UncertainValue {
    val note = warnings().toList()
    if (isAvailable()) {
        return UncertainValue(true, value(), stdDev(), gradient(), note, null)
    }
    val why = try {
        value()
        null
    } catch (e: com.ricemath.nbody.NBodyException) {
        e.reason()
    }
    return UncertainValue(false, Double.NaN, Double.NaN, DoubleArray(0), note, why)
}

internal fun com.ricemath.nbody.UnitSystemUncertain.toKotlin(): UnitSystemValue =
    UnitSystemValue(length().toKotlin(), mass().toKotlin(), time().toKotlin())
"""


def kotlin_sources(methods: list[Method], records: list[Record]) -> dict[str, str]:
    """Return the text of each generated Kotlin file."""
    head = BANNER + "package com.ricemath.nbody.kotlin\n\n"
    alias = "import com.ricemath.nbody.NBody as JavaNBody\n"
    types = head + alias + STATIC_TYPES + "\n"
    types += "\n".join(emit_record(r) for r in records)
    funcs = (
        BANNER + '@file:JvmName("Functions")\n\npackage com.ricemath.nbody.kotlin\n\n'
    )
    funcs += alias + "\n" + "\n".join(emit_function(m) for m in methods)
    return {"Types.kt": types, "Functions.kt": funcs}


def parse_functions_page(text: str) -> dict[str, dict[str, str]]:
    """Read plain words, inputs and result of each function of functions.md."""
    out: dict[str, dict[str, str]] = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title = part.splitlines()[0].strip().strip("`")
        words = re.search(r"\*\*In plain words:\*\*[^\n]*", part)
        result = re.search(r"\*\*Result:\*\*([^\n]*)", part)
        inputs = re.search(r"\*\*Inputs:\*\*\n((?:- [^\n]*\n)+)", part)
        out[title.replace("_", "").lower()] = {
            "title": title,
            "words": words[0] if words else "",
            "result": result[1].strip() if result else "",
            "inputs": inputs[1] if inputs else "",
        }
    return out


def first_sentence(text: str) -> str:
    """Return the first sentence of a text, without a closing dot."""
    return re.split(r"(?<=[.!?])\s", text.strip())[0].rstrip(".")


def table_row(name: str, group: list[Method], info: dict[str, str]) -> str:
    """Return one table line for one function name."""
    first = group[0]
    forms = []
    if any(m.params and m.params[0][0] != "Measured" for m in group):
        has_f32 = any(any(t.startswith("float") for t, _ in m.params) for m in group)
        forms.append("Double, Float" if has_f32 else "Double")
    if any(any(t == "Measured" for t, _ in m.params) for m in group):
        forms.append("Measured")
    ins = ", ".join(
        f"`{n}`" + (f" ({UNITS[n]})" if n in UNITS else "") for _, n in first.params
    )
    result = (
        first_sentence(info.get("result", ""))
        or f"A value of type {return_suffix(first)[0]}"
    )
    return f"| `{name}` | {ins or 'none'} | {result} | {', '.join(forms) or 'Double'} |"


def group_methods(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by name, in source order."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(method.name, []).append(method)
    return groups


def kotlin_signature(method: Method) -> str:
    """Return the Kotlin call line of a method."""
    params = ", ".join(kotlin_param(p) for p in method.params)
    return f"fun {method.name}({params}): {return_suffix(method)[0]}"


def page_region(methods: list[Method], pages: dict[str, dict[str, str]]) -> str:
    """Return the generated text between the page markers."""
    groups = group_methods(methods)
    lines = [
        "| Function | Inputs, with units | Result | Forms |",
        "| --- | --- | --- | --- |",
    ]
    sections = []
    for name, group in groups.items():
        info = pages.get(name.lower(), {})
        lines.append(table_row(name, group, info))
        if info.get("words"):
            sections += [f"### {info['title']}", "", info["words"], ""]
            sections += ["**Call:** `" + kotlin_signature(group[0]) + "`", ""]
    return "\n".join(lines) + "\n\n" + "\n".join(sections).rstrip() + "\n"


def not_here_line(methods: list[Method], pages: dict[str, dict[str, str]]) -> str:
    """Return the Not in this language line for functions of the guide with no Kotlin call."""
    have = {m.name.lower() for m in methods}
    names = [p["title"] for key, p in pages.items() if key not in have]
    return (
        "Not in this language: " + ", ".join(f"`{n}`" for n in names) + "."
        if names
        else ""
    )


def render_page(page: str, region: str) -> str:
    """Return the page with the generated region replaced."""
    start, stop = page.index(BEGIN) + len(BEGIN), page.index(END)
    return page[:start] + "\n" + region + page[stop:]


def tsv_text(methods: list[Method]) -> str:
    """Return the text of the not-in-this-package file."""
    rows = missing_rows(methods)
    return "".join(f"{name}\t{reason}\n" for name, reason in rows)


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    methods, records = parse_java(JAVA.read_text())
    files = {KOTLIN_DIR / k: v for k, v in kotlin_sources(methods, records).items()}
    files[TSV] = tsv_text(methods)
    pages = parse_functions_page(FUNCTIONS.read_text())
    region = page_region(methods, pages)
    note = not_here_line(methods, pages)
    files[PAGE] = render_page(
        PAGE.read_text(), region + ("\n" + note + "\n" if note else "")
    )
    return files


def main(argv: list[str]) -> int:
    """Write the files, or check that they are current."""
    mode = argv[1] if len(argv) > 1 else ""
    if mode not in ("--write", "--check"):
        print(__doc__)
        return 2
    status = 0
    for path, text in outputs().items():
        if mode == "--write":
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        elif not path.exists() or path.read_text() != text:
            print(
                f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py --write"
            )
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv))
