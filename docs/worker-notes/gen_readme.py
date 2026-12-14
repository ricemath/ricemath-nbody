"""Build python/README.md from docs/pages/functions.md, the type stubs and the examples below.

Run: python3 -I docs/worker-notes/gen_readme.py   (needs the C library built in target/release)
Every printed result on the page comes from running the example code.
"""

import ast
import contextlib
import io
import json
import re
import runpy
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "python"))
import check_pages as cp  # noqa: E402

B = "https://github.com/ricemath/ricemath-nbody/blob/main/"
FUNC_MD = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
STUB = (ROOT / "python/pyrmathnbody/__init__.pyi").read_text(encoding="utf-8")

SETUP = """import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
"""
WORK = "acc = [[0.0, 0.0, 0.0] for _ in mu]\n"
RPOS = "print([[round(x, 6) for x in p] for p in pos])\n"
RVEC = "print([round(x, 6) for x in {}])\n"
RMAT = "print([[round(x, 6) for x in p] for p in {}])\n"
A = "r1 = [0.0, 0.0, 0.0]\nv1 = [1.0, 0.0, 0.0]\nr2 = [5.0, 1.0, 0.0]\nv2 = [-1.0, 0.0, 0.0]\n"
STEP = SETUP + WORK + "nb.{f}(mu, pos, vel, acc, 0.01, 0.01, 10)\n" + RPOS
EX = {
    "accelerations": SETUP + WORK + "nb.accelerations(mu, pos, 0.0, acc)\n" + RMAT.format("acc"),
    "energy": SETUP + "print(round(nb.energy(mu, pos, vel, 0.0), 6))\n",
    "momentum": SETUP + RVEC.format("nb.momentum(mu, vel)"),
    "angular_momentum": SETUP + RVEC.format("nb.angular_momentum(mu, pos, vel)"),
    "center_of_mass": SETUP + "centre, speed = nb.center_of_mass(mu, pos, vel)\n"
    + RVEC.format("centre") + RVEC.format("speed"),
    "to_center_of_mass_frame": SETUP + "nb.to_center_of_mass_frame(mu, pos, vel)\n" + RPOS,
    "moment_of_inertia": SETUP + "print(round(nb.moment_of_inertia(mu, pos), 6))\n",
    "moment_of_inertia_rate": SETUP + "print(round(nb.moment_of_inertia_rate(mu, pos, vel), 6))\n",
    "inertia_tensor": SETUP + RMAT.format("nb.inertia_tensor(mu, pos)"),
    "leapfrog_kdk_compensated": SETUP + WORK
    + "corr = ([[0.0] * 3 for _ in mu], [[0.0] * 3 for _ in mu])\n"
    + "nb.leapfrog_kdk_compensated(mu, pos, vel, acc, corr, 0.01, 0.01, 10)\n" + RPOS,
    "to_jacobi": SETUP + "jp = [[0.0] * 3 for _ in mu]\njv = [[0.0] * 3 for _ in mu]\n"
    "nb.to_jacobi(mu, pos, vel, jp, jv)\n" + RMAT.format("jp"),
    "from_jacobi": SETUP + "jp = [[0.0] * 3 for _ in mu]\njv = [[0.0] * 3 for _ in mu]\n"
    "nb.to_jacobi(mu, pos, vel, jp, jv)\nback = [[0.0] * 3 for _ in mu]\n"
    "back_v = [[0.0] * 3 for _ in mu]\nnb.from_jacobi(mu, jp, jv, back, back_v)\n"
    + RMAT.format("back"),
    "kepler_drift": "import pyrmathnbody as nb\n\n"
    "p, v = nb.kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5)\n"
    + RVEC.format("p") + RVEC.format("v"),
    "wisdom_holman": "import pyrmathnbody as nb\n\nmu = [1.0, 0.001]\n"
    "pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]\nvel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]\n"
    "acc = [[0.0] * 3 for _ in mu]\njp = [[0.0] * 3 for _ in mu]\njv = [[0.0] * 3 for _ in mu]\n"
    "nb.wisdom_holman(mu, pos, vel, acc, jp, jv, 0.01, 10)\n" + RPOS,
    "closest_pair": SETUP + "i, j, distance = nb.closest_pair(pos)\nprint(i, j, round(distance, 6))\n",
    "linear_closest_approach": "import pyrmathnbody as nb\n\n" + A
    + "t, d = nb.linear_closest_approach(r1, v1, r2, v2, 10.0)\nprint(round(t, 6), round(d, 6))\n",
    "linear_collision_time": "import pyrmathnbody as nb\n\n" + A
    + "print(nb.linear_collision_time(r1, v1, r2, v2, 2.0, 10.0))\n"
    "print(nb.linear_collision_time(r1, v1, r2, v2, 0.5, 10.0))\n",
    "merge_pair": "import pyrmathnbody as nb\n\n"
    "m, r, v = nb.merge_pair(0.6, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.4, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])\n"
    "print(m)\n" + RVEC.format("r") + RVEC.format("v"),
    "changeover_weight": "import pyrmathnbody as nb\n\nprint([round(nb.changeover_weight(r, 1.0), 6) for r in (0.5, 1.0, 2.0, 5.0)])\n",
    "changeover_weight_derivative": "import pyrmathnbody as nb\n\nprint([round(nb.changeover_weight_derivative(r, 1.0), 6) for r in (0.5, 1.0, 2.0, 5.0)])\n",
    "mutual_hill_radius": "import pyrmathnbody as nb\n\nprint(round(nb.mutual_hill_radius(1.0, 1.5, 3.0e-6, 1.0e-6, 1.0), 6))\n",
    "hill_radius": "import pyrmathnbody as nb\n\nprint(round(nb.hill_radius(1.0, 0.1, 3.0e-6, 1.0), 6))\n",
    "min_free_fall_time": SETUP + "print(round(nb.min_free_fall_time(mu, pos), 6))\n",
    "min_crossing_time": SETUP + "print(round(nb.min_crossing_time(pos, vel), 6))\n",
    "virial_ratio": SETUP + "print(round(nb.virial_ratio(mu, pos, vel, 0.0), 6))\n",
    "pair_semi_major_axis": "import pyrmathnbody as nb\n\nprint(round(nb.pair_semi_major_axis(1.0, [1.0, 0.0, 0.0], [0.0, 0.8, 0.0]), 6))\n",
    "pair_eccentricity": "import pyrmathnbody as nb\n\nprint(round(nb.pair_eccentricity(1.0, [1.0, 0.0, 0.0], [0.0, 0.8, 0.0]), 6))\n",
    "min_pair_period": SETUP + "print(round(nb.min_pair_period(mu, pos, vel), 6))\n",
    "kick": SETUP + WORK + "nb.accelerations(mu, pos, 0.0, acc)\nnb.kick(vel, acc, 0.01)\n" + RMAT.format("vel"),
    "drift": SETUP + "nb.drift(pos, vel, 0.01)\n" + RPOS,
    "add": "import pyrmathnbody as nb\n\nprint(nb.add([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))\n",
    "sub": "import pyrmathnbody as nb\n\nprint(nb.sub([4.0, 5.0, 6.0], [1.0, 2.0, 3.0]))\n",
    "scale": "import pyrmathnbody as nb\n\nprint(nb.scale(2.0, [1.0, 2.0, 3.0]))\n",
    "dot": "import pyrmathnbody as nb\n\nprint(nb.dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]))\n",
    "cross": "import pyrmathnbody as nb\n\nprint(nb.cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]))\n",
    "norm": "import pyrmathnbody as nb\n\nprint(nb.norm([3.0, 4.0, 0.0]))\n",
}
for _f in ("leapfrog_kdk", "leapfrog_dkd", "yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6"):
    EX[_f] = STEP.format(f=_f)

EXTRA = {  # functions that functions.md does not describe: (plain words, inputs, result, fails, method)
    "kick": ("Changes the velocity of each body for a short time `h`, with the pull on each body that you give. It is the first half of a leapfrog step.",
             [("vel", "the velocity of each body, in length units per time unit. The function updates it."),
              ("acc", "the pull on each body, one `[x, y, z]` triple for each body, in length per time². Use `accelerations` to get it."),
              ("h", "the length of time to kick, in time units. It is finite.")],
             "Nothing is returned. `vel` holds the new velocities.",
             "A list has the wrong length, or a value is not finite.",
             "Adds `acc * h` to each velocity."),
    "drift": ("Moves each body in a straight line for a short time `h`, at its present velocity.",
              [("pos", "the position of each body, in length units. The function updates it."),
               ("vel", "the velocity of each body, in length units per time unit."),
               ("h", "the length of time to drift, in time units. It is finite.")],
              "Nothing is returned. `pos` holds the new positions.",
              "A list has the wrong length, or a value is not finite.",
              "Adds `vel * h` to each position."),
    "add": ("Adds two vectors of three numbers.", [("a", "the first vector."), ("b", "the second vector.")],
            "A list of three numbers: `a + b`.", "", "Adds part by part."),
    "sub": ("Subtracts the second vector from the first.", [("a", "the first vector."), ("b", "the vector to subtract.")],
            "A list of three numbers: `a - b`.", "", "Subtracts part by part."),
    "scale": ("Multiplies a vector by one number.", [("s", "the number to multiply by."), ("a", "the vector.")],
              "A list of three numbers: `s * a`.", "", "Multiplies each part by `s`."),
    "dot": ("Gives the dot product of two vectors. It is 0 when the vectors are at right angles.",
            [("a", "the first vector."), ("b", "the second vector.")], "One number: the dot product.", "",
            "Adds the products of the matching parts."),
    "cross": ("Gives the cross product of two vectors: a vector at right angles to both.",
              [("a", "the first vector."), ("b", "the second vector.")], "A list of three numbers: `a x b`.", "",
              "Uses the standard formula for the cross product of two three-part vectors."),
    "norm": ("Gives the length of a vector.", [("a", "the vector.")], "One number: the length of `a`.", "",
             "Takes the square root of the sum of the squares of the parts."),
}

GROUPS = [
    ("Forces and energy", ["accelerations", "energy"]),
    ("Conserved quantities and the centre-of-mass frame", ["momentum", "angular_momentum", "center_of_mass", "to_center_of_mass_frame", "moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor"]),
    ("Moving bodies forward in time", ["leapfrog_kdk", "leapfrog_dkd", "leapfrog_kdk_compensated", "yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6", "kick", "drift"]),
    ("Jacobi coordinates and orbit steps", ["to_jacobi", "from_jacobi", "kepler_drift", "wisdom_holman"]),
    ("Close encounters", ["closest_pair", "linear_closest_approach", "linear_collision_time", "merge_pair", "changeover_weight", "changeover_weight_derivative", "mutual_hill_radius"]),
    ("Time scales and orbit measures", ["min_free_fall_time", "min_crossing_time", "hill_radius", "virial_ratio", "pair_semi_major_axis", "pair_eccentricity", "min_pair_period"]),
    ("Vector helpers", ["add", "sub", "scale", "dot", "cross", "norm"]),
]


def stubs() -> dict:
    """Map name -> (signature text, [(arg, annotation)], return annotation)."""
    out = {}
    for node in ast.parse(STUB).body:
        if isinstance(node, ast.FunctionDef):
            args = [(a.arg, ast.unparse(a.annotation)) for a in node.args.args]
            sig = ", ".join(f"{n}: {t}" for n, t in args)
            out[node.name] = (sig, args, ast.unparse(node.returns))
    return out


def md_sections() -> dict:
    """Map function name -> dict of the md fields."""
    out = {}
    for part in re.split(r"^### ", FUNC_MD, flags=re.MULTILINE)[1:]:
        name = part.splitlines()[0].strip()
        pw = re.search(r"\*\*In plain words:\*\*.*?(?:\n\s*\n|\Z)", part, re.DOTALL).group(0).strip()
        ins = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n)+)", part)
        bullets = re.findall(r"^- (.*)$", ins.group(1), re.MULTILINE) if ins else []
        res = re.search(r"\*\*Result:\*\* (.*)", part).group(1)
        fail = re.search(r"\*\*It fails when:\*\* (.*)", part).group(1)
        meth = re.search(r"\*\*Method:\*\* (.*)", part).group(1)
        out[name] = {"pw": pw, "bullets": bullets, "result": res, "fails": fail, "method": meth}
    return out


def split_input(bullet: str) -> tuple:
    """Split one input bullet into names, unit, meaning and limits."""
    names, _, rest = bullet.partition(": ")
    names = [n.strip("` ") for n in names.split(",")]
    sentences = [s.strip() for s in re.split(r"(?<=\.) ", rest) if s.strip()]
    unit = "-"
    m = re.search(r"\bin ((?:length|time|mass)[^,.]*?)(?=[,.]|$)", rest)
    if m:
        unit = m.group(1)
    meaning, limits = [], []
    for s in sentences:
        key = re.match(r"(Each|It is|It may|The list|The function|Its |Use |A value)", s)
        (limits if key else meaning).append(s)
    return names, unit, " ".join(meaning) or sentences[0], " ".join(limits) or "-"


def clause_class(c: str) -> str:
    """Return the exception class that fits one cause."""
    if "same place" in c or re.match(r"(?i)(a |the )?(force|result|time|distance)\b.*not finite", c):
        return "NoValueError"
    return "InvalidInputError"


def errors_text(fails: str, has_fixed: bool) -> list:
    """Bullets for the Errors line of a function."""
    note = ""
    sentences = [s.strip().rstrip(".") for s in re.split(r"(?<=\.) ", fails) if s.strip()]
    clauses = []
    for s in sentences:
        if s.startswith("After an error"):
            note = s + "."
            continue
        clauses += [c.strip() for c in re.split(r", or |, ", s) if c.strip()]
    inv = [c for c in clauses if clause_class(c) == "InvalidInputError"]
    nov = [c for c in clauses if clause_class(c) == "NoValueError"]
    out = []
    if inv:
        out.append("  - `InvalidInputError` (a `NbodyError`, also a `ValueError`). Cause: "
                   + "; ".join(inv) + ". Correct the argument that the `name` attribute of the error gives, then call again.")
    if nov:
        out.append("  - `NoValueError` (a `NbodyError`). Cause: " + "; ".join(nov)
                   + ". Correct it with different positions, a `softening` above 0, a smaller `dt` or smaller values.")
    if has_fixed:
        out.append("  - `ValueError`. Cause: a vector that must hold three values has a different number of values. Pass exactly three values.")
    if note:
        out.append("  - " + note)
    return out


def run_example(code: str) -> str:
    """Run the code in a fresh interpreter state and return what it prints."""
    with tempfile.TemporaryDirectory() as d:
        script = Path(d) / "example.py"
        script.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
    return out.getvalue()


def accuracy() -> str:
    """The largest error of the validation report, in plain words."""
    rows = json.loads((ROOT / "docs/validation-report.json").read_text(encoding="utf-8"))
    top = max(rows, key=lambda r: float(r["worst"]))
    total = sum(r["rows"] for r in rows)
    return (
        f"- The report has {total} comparison rows for {len({r['function'] for r in rows})} functions, "
        "each at f64 and at f32.\n"
        f"- The largest error in the report is `{top['worst']}`, for `{top['function']}` at {top['type']}.\n"
    )


def function_section(name: str, st: dict, md: dict) -> str:
    """One function section."""
    sig, args, ret = st[name]
    amap = dict(args)
    if name in md:
        d = md[name]
        pw, bullets, result, fails, method = d["pw"], d["bullets"], d["result"], d["fails"], d["method"]
    else:
        e = EXTRA[name]
        pw = "**In plain words:** " + e[0]
        bullets = [f"`{n}`: {t}" for n, t in e[1]]
        result, fails, method = e[2], e[3] or "A vector does not hold three values.", e[4]
    rows = []
    for b in bullets:
        names, unit, meaning, limits = split_input(b)
        for n in names:
            rows.append(f"| `{n}` | `{amap.get(n, '?')}` | {unit} | {meaning} | {limits} |")
    code = EX[name]
    printed = run_example(code)
    fixed = any(t == "Sequence[float]" for _, t in args)
    errs = errors_text(fails, fixed)
    lines = [
        f"### `{name}`",
        "",
        "- " + pw.replace("\n", " "),
        f"- **Call:** `{name}({sig}) -> {ret}`",
        "- **Inputs:**",
        "",
        "| Name | Type | Unit | Meaning | Limits |",
        "| --- | --- | --- | --- | --- |",
        *rows,
        "",
        f"- **Result:** `{ret}`. {result}",
        "- **Errors:**",
        *errs,
        f"- **Float32 form:** `{name}_f32` takes the same arguments and works at f32.",
        "- **Example:**",
        "",
        "```python",
        code.rstrip("\n"),
        "```",
        "",
        "The program prints this:",
        "",
        "```text",
        printed.rstrip("\n"),
        "```",
        "",
        f"- **Method:** {method}",
        "",
    ]
    return "\n".join(lines)


ERR_EXAMPLE = """import pyrmathnbody as nb

try:
    nb.closest_pair([[0.0, 0.0, 0.0]])
except nb.InvalidInputError as error:
    print("name:", error.name)
    print("position:", error.position)
    print("reason:", error.reason)
    print("status:", error.status)
    print("is a ValueError:", isinstance(error, ValueError))
"""

QUICK = """import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(f"energy {nb.energy(mu, pos, vel, 0.0):.15g}")
i, j, distance = nb.closest_pair(pos)
print(f"closest_pair {i} {j} {distance:.15g}")
"""


def block(code: str) -> str:
    """A python block and a text block with its real output."""
    return f"```python\n{code.rstrip()}\n```\n\nThe program prints this:\n\n```text\n{run_example(code).rstrip()}\n```\n"


def main() -> None:
    """Write python/README.md."""
    st, md = stubs(), md_sections()
    intro = re.search(r"## In plain words\n\n(.*?)\n\n", FUNC_MD, re.DOTALL).group(1)
    names = [n for _, g in GROUPS for n in g]
    stub_names = {n for n in st if not n.endswith("_f32")}
    assert set(names) == stub_names, (set(names) ^ stub_names)
    index = []
    for title, grp in GROUPS:
        links = ", ".join(f"[`{n}`](#{n.replace('_', '_')})" for n in grp)
        index.append(f"- {title}: {links}.")
    parts = [
        "# pyrmathnbody",
        "",
        cp.LANGUAGES_LINE,
        "",
        intro,
        "",
        "`pyrmathnbody` is the Python package of this library. It needs no knowledge of Rust. "
        "All calculations run in compiled code that the package brings with it.",
        "",
        "## Install",
        "",
        "```sh",
        "pip install pyrmathnbody",
        "```",
        "",
        "- Python 3.11 or later is required.",
        "- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).",
        "- The package needs no other package.",
        "- Import it with this line:",
        "",
        "```python",
        "import pyrmathnbody as nb",
        "```",
        "",
        f"Read the [install guide]({B}docs/python-install.md), the [wheel notes]({B}docs/python-wheels.md) and the [Python notes]({B}docs/python-notes.md).",
        f"The [Python guide]({B}docs/python.md) describes the package in full, for example how it finds its library.",
        "",
        "## Quick start",
        "",
        "Each body has a `mu` value (the mass times the gravity constant `G`), a position and a velocity. "
        "This program finds the total energy and the closest pair of two bodies.",
        "",
        block(QUICK),
        "A bad call raises an error. This program asks for the closest pair of one body:",
        "",
        block(ERR_EXAMPLE),
        "## Functions",
        "",
        "Each function also has an `_f32` form that works at f32. A function that updates a list writes into it and returns `None`.",
        "",
        *index,
        "",
    ]
    for title, grp in GROUPS:
        parts += [f"### {title}", ""] if False else []
        for n in grp:
            parts.append(function_section(n, st, md))
    parts += [
        "## Errors",
        "",
        "A failed call raises a subclass of `NbodyError`. Read these attributes in an `except` block:",
        "",
        "- `status`: the status number of the library.",
        "- `position`: the place of the bad argument in the call (counted from 0), or `None`.",
        "- `name`: the name of the bad argument, or an empty text.",
        "- `reason`: a short text that says what is wrong.",
        "- `detail`: the full record of the library.",
        "",
        block(ERR_EXAMPLE),
        "These classes exist:",
        "",
        "- `InvalidInputError` (also a `ValueError`): an argument is not valid.",
        "- `NoValueError`: the inputs are valid but the result has no value, for example two bodies at one place with `softening` 0.",
        "- `NullPointerError`, `PanicError` and `UnknownError`: faults inside the library. You should not see them.",
        "- `LibraryNotFoundError` (also an `OSError`): the import cannot load the compiled library.",
        "- `ValueError`: a vector that must hold three values has a different number. The package checks this before the call.",
        "",
        "## Number types",
        "",
        "- Arguments are Python floats and integers. Results are Python floats, lists and tuples.",
        "- `Masses` is a sequence of floats: `Sequence[float]`.",
        "- `Vectors` is a sequence of three-value sequences: `Sequence[Sequence[float]]`.",
        "- `Work` is a list of three-value lists that a function can write into: `MutableSequence[list[float]]`.",
        "- A name with `_f32` does its sums in 32-bit floats (about 7 digits). A name without it uses 64-bit floats (about 15 digits).",
        "",
        "## Accuracy",
        "",
        "- The team compared each function with reference values that come from sums at 60 digits, and with a coarse check of whole orbits.",
        accuracy().rstrip(),
        "- The numbers of the report are in units of `eps * scale`: the smallest relative step of the number type times the size of the values.",
        "- The checks measure agreement with the specified operations. They do not measure long-run energy conservation or speed.",
        f"- Read the [validation report]({B}docs/validation-report.json) for every number.",
        "",
        "## Release notes",
        "",
        "Newest first.",
        "",
        "- **Unreleased:** plain-language pages that explain every function, and the improved PyPI page.",
        "- **0.1.1 (2026-12-11):** the first release of `pyrmathnbody` on PyPI. It uses version 0.1.1 of the library. Every function in this page is in it, at f64 and at f32.",
        "",
        f"Read the full [CHANGELOG.md]({B}CHANGELOG.md).",
        "",
        "## Help",
        "",
        "Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-nbody/issues).",
        "",
        cp.FOOTER,
        "",
        cp.MARKER,
        "",
    ]
    (ROOT / "python/README.md").write_text("\n".join(parts), encoding="utf-8")


main()
