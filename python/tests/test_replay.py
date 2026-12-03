"""Given the fixture result lines of the Rust core, the package gives the same bits and errors.

The pytest step writes the lines with the native example `fixture_results` and passes the
file in `RICEMATH_NBODY_RESULTS`. A line is `R`, type, function, case, arguments, results,
status and detail field (tab separated; numbers are 16 hex digits of the f64 bits, `-` for
none); the last line is `END <count>`. The helpers below are used again by the thread test.
"""

import os
import struct
from pathlib import Path

import pytest
import ricemath_nbody as nb
from ricemath_nbody._functions import SHAPES

ENV = "RICEMATH_NBODY_RESULTS"
SHOW = 10

# Function of the file -> argument names in the order of the argument list of a line (after the
# leading body count `n`, which is present when the entry has body lists). The names are the
# package parameters of `SHAPES`; a work list that is not listed starts as zeros. `None`: the
# package has no binding for the function yet, so its lines cannot be replayed.
TABLE: dict[str, str | None] = {
    "momentum": "n mu vel",
    "angular_momentum": "n mu pos vel",
    "center_of_mass": "n mu pos vel",
    "to_center_of_mass_frame": "n mu pos vel",
    "moment_of_inertia": "n mu pos",
    "moment_of_inertia_rate": "n mu pos vel",
    "inertia_tensor": "n mu pos",
    "to_jacobi": "n mu pos vel",
    "from_jacobi": "n mu pos vel",
    "kepler_drift": "gm dt pos vel",
    "wisdom_holman": "n dt steps mu pos vel acc jpos jvel",
    "leapfrog_kdk": "n softening dt steps mu pos vel acc",
    "leapfrog_dkd": "n softening dt steps mu pos vel acc",
    "leapfrog_kdk_compensated": "n softening dt steps mu pos vel acc pos_c vel_c",
    "min_free_fall_time": "n mu pos",
    "min_crossing_time": "n pos vel",
    "hill_radius": "a e mu_body mu_central",
    "virial_ratio": "n softening mu pos vel",
    "pair_semi_major_axis": "mu_pair dr dv",
    "pair_eccentricity": "mu_pair dr dv",
    "min_pair_period": "n mu pos vel",
    "accelerations": None,
    "energy": None,
    "closest_pair": None,
    "linear_closest_approach": None,
    "kick": None,
    "drift": None,
    "add": None,
    "sub": None,
    "scale": None,
    "dot": None,
    "cross": None,
    "norm": None,
    "linear_collision_time": None,
    "merge_pair": None,
    "changeover_weight": None,
    "changeover_weight_derivative": None,
    "mutual_hill_radius": None,
    "suzuki4": None,
    "suzuki6": None,
    "yoshida4": None,
    "triple_jump6": None,
    "triple_jump8": None,
}
# The names of the package parameters that hold the result of an in-place function, in order.
IN_PLACE = {
    "to_center_of_mass_frame": ["pos", "vel"],
    "to_jacobi": ["out_pos", "out_vel"],
    "from_jacobi": ["out_pos", "out_vel"],
    "wisdom_holman": ["pos", "vel", "acc", "jpos", "jvel"],
    "leapfrog_kdk": ["pos", "vel", "acc"],
    "leapfrog_dkd": ["pos", "vel", "acc"],
    "leapfrog_kdk_compensated": ["pos", "vel", "acc", "pos_c", "vel_c"],
}


def results_path() -> Path:
    """Return the result file of the native run; fail, never skip, when the variable is unset."""
    value = os.environ.get(ENV)
    if not value:
        pytest.fail(f"{ENV} is not set: it must name the fixture_results.tsv of the native run")
    path = Path(value)
    if not path.is_file():
        pytest.fail(f"{ENV} names {path}, which is not a file")
    return path


def read_lines(path: Path) -> tuple[list[list[str]], int | None]:
    """Return the `R` lines split into 8 fields, and the count of the `END` line (or `None`)."""
    rows, end = [], None
    for line in path.read_text().splitlines():
        if line.startswith("R\t"):
            rows.append(line.split("\t"))
        elif line.startswith("END "):
            end = int(line.split()[1])
    return rows, end


def numbers(field: str) -> list[float]:
    """Return the values of a hex field."""
    if field == "-":
        return []
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in field.split(",")]


def bits(values: list[float]) -> list[str]:
    """Return the 16-digit hex bit patterns of values."""
    return [struct.pack(">d", v).hex() for v in values]


def _flat(value: object) -> list[float]:
    if isinstance(value, (list, tuple)):
        return [x for part in value for x in _flat(part)]
    return [float(str(value))]


def decode(name: str, raw: list[float]) -> dict:
    """Return the keyword arguments of the package function for an argument list of a line."""
    values = iter(raw)
    kinds = dict(field.split(":") for field in SHAPES[name][0].split())
    wire = (TABLE[name] or "").split()
    n = int(next(values)) if "n" in wire else 0
    args: dict = {}
    for key in wire[1 if "n" in wire else 0 :]:
        kind = kinds[key]
        if kind == "s":
            args[key] = next(values)
        elif kind == "i":
            args[key] = int(next(values))
        elif kind == "x":
            args[key] = [next(values) for _ in range(3)]
        elif kind == "m":
            args[key] = [next(values) for _ in range(n)]
        else:
            args[key] = [[next(values) for _ in range(3)] for _ in range(n)]
    for key, kind in kinds.items():
        if key not in args and kind == "w":
            args[key] = [[0.0] * 3 for _ in range(n)]
    if next(values, None) is not None:
        msg = f"{name}: the argument list is longer than its table entry"
        raise ValueError(msg)
    if "pos_c" in args:
        args["corr"] = (args.pop("pos_c"), args.pop("vel_c"))
    return args


def call_line(row: list[str]) -> tuple[int, str, list[str]]:
    """Call the package for one `R` line: the status, the detail field and the result bits."""
    _, precision, name, _, arguments, _, _, _ = row
    function = getattr(nb, name + ("_f32" if precision == "f32" else ""))
    args = decode(name, numbers(arguments))
    try:
        result = function(**args)
    except nb.NbodyError as error:
        return error.status, error.name or "-", []
    if name in IN_PLACE:
        keys = ["corr" if k in {"pos_c", "vel_c"} else k for k in IN_PLACE[name]]
        result = [args[k] for k in dict.fromkeys(keys)]
    return 0, "-", bits(_flat(result))


def compare_line(row: list[str]) -> str | None:
    """`None` when the package equals the line, else a one-line description of the difference."""
    _, precision, name, case, _, results, status, detail = row
    where = f"{precision} {name} {case}"
    got_status, got_detail, got_bits = call_line(row)
    if str(got_status) != status:
        return f"{where}: status {got_status}, native {status}"
    if got_detail != detail:
        return f"{where}: detail {got_detail}, native {detail}"
    want = [] if results == "-" else results.split(",")
    if got_bits != want:
        return f"{where}: bits {got_bits}, native {want}"
    return None


def replayable(rows: list[list[str]]) -> list[list[str]]:
    """Return the lines of the functions that have a package binding."""
    return [row for row in rows if TABLE.get(row[2]) is not None]


def test_fixture_rows_replay() -> None:
    """Every bound `R` line gives the same status, detail field and result bits."""
    rows, _ = read_lines(results_path())
    todo = replayable(rows)
    assert todo, "no replayable line in the result file"
    problems = [p for p in map(compare_line, todo) if p]
    assert not problems, f"{len(problems)} differences, first {SHOW}:\n" + "\n".join(
        problems[:SHOW]
    )


def test_every_function_covered() -> None:
    """Every function of the file has a table entry; the `R` count equals `END`."""
    rows, end = read_lines(results_path())
    assert end is not None, "the last line is not END <count>"
    assert end == len(rows), f"END says {end} rows, the file has {len(rows)}"
    missing = sorted({row[2] for row in rows} - TABLE.keys())
    assert not missing, f"no table entry for {missing}"


def test_table_matches_package() -> None:
    """A function marked unbound has no package function, and a bound one has both forms."""
    for name, wire in TABLE.items():
        for suffix in ("", "_f32"):
            assert hasattr(nb, name + suffix) == (wire is not None), name + suffix
