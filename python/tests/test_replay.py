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
from ricemath_nbody._functions import PROTOTYPES, SHAPES
from test_part2 import _flat

ENV = "RICEMATH_NBODY_RESULTS"
SHOW = 10

# Function of the file -> argument names in the order of the argument list of a line (after the
# leading body count `n`, which is present when the entry has body lists). The names are the
# package parameters of `SHAPES`; a work list that is not listed starts as zeros. The
# package parameter order is independent of this wire order.
TABLE: dict[str, str] = {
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
    "accelerations": "n softening mu pos",
    "energy": "n softening mu pos vel",
    "closest_pair": "n pos",
    "linear_closest_approach": "r1 v1 r2 v2 dt",
    "kick": "n h vel acc",
    "drift": "n h pos vel",
    "add": "a b",
    "sub": "a b",
    "scale": "s a",
    "dot": "a b",
    "cross": "a b",
    "norm": "a",
    "linear_collision_time": "r1 v1 r2 v2 radius_sum dt",
    "merge_pair": "mu1 r1 v1 mu2 r2 v2",
    "changeover_weight": "r r_crit",
    "changeover_weight_derivative": "r r_crit",
    "mutual_hill_radius": "a1 a2 mu1 mu2 mu_central",
    "suzuki4": "n softening dt steps mu pos vel acc",
    "suzuki6": "n softening dt steps mu pos vel acc",
    "yoshida4": "n softening dt steps mu pos vel acc",
    "triple_jump6": "n softening dt steps mu pos vel acc",
    "triple_jump8": "n softening dt steps mu pos vel acc",
}
# The names of the package parameters that hold the result of an in-place function, in order.
IN_PLACE = {
    "accelerations": ["acc"],
    "kick": ["vel"],
    "drift": ["pos"],
    **{
        key: ["pos", "vel", "acc"]
        for key in ["suzuki4", "suzuki6", "yoshida4", "triple_jump6", "triple_jump8"]
    },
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
    lines = path.read_text().splitlines()
    for line in lines:
        if line.startswith("R\t"):
            rows.append(line.split("\t"))
        elif line.startswith("END ") and line == lines[-1]:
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


def decode(name: str, raw: list[float]) -> dict:
    """Return the keyword arguments of the package function for an argument list of a line."""
    values = iter(raw)
    kinds = dict(field.split(":") for field in SHAPES[name][0].split())
    wire = TABLE[name].split()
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
        return checked_error(error)
    if name in IN_PLACE:
        keys = ["corr" if k in {"pos_c", "vel_c"} else k for k in IN_PLACE[name]]
        result = [args[k] for k in dict.fromkeys(keys)]
    return 0, "-", bits([] if result is None else _flat(result))


def checked_error(error: nb.NbodyError) -> tuple[int, str, list[str]]:
    """Require agreement between exception attributes and the caller-owned C record."""
    assert error.detail.code == error.status
    assert error.detail.field.decode() == error.name
    return error.status, error.name or "-", []


def compare_line(row: list[str]) -> str | None:
    """`None` when the package equals the line, else a one-line description of the difference."""
    _, precision, name, case, _, results, status, detail = row
    where = f"{precision} {name} {case}"
    if not callable(getattr(nb, name + ("_f32" if precision == "f32" else ""), None)):
        return f"{where}: package binding is missing"
    got_status, got_detail, got_bits = call_line(row)
    status = str(c_status(name, int(status), detail))
    if str(got_status) != status:
        return f"{where}: status {got_status}, native {status}"
    if got_detail != detail:
        return f"{where}: detail {got_detail}, native {detail}"
    want = [] if results == "-" else results.split(",")
    if got_bits != want:
        return f"{where}: bits {got_bits}, native {want}"
    return None


# These native result functions number logical arguments, without the C length parameters.
LOGICAL_ARGUMENTS = {
    "kepler_drift": "gm pos vel dt",
    "wisdom_holman": "mu pos vel acc jpos jvel dt steps",
    "leapfrog_kdk_compensated": "mu pos vel acc pos_c vel_c softening dt steps",
}


def c_status(name: str, status: int, detail: str) -> int:
    """Translate a native logical argument position into the documented C parameter position."""
    if name not in LOGICAL_ARGUMENTS or status >> 8 == 0:
        return status
    logical = LOGICAL_ARGUMENTS[name].split()
    assert logical[(status >> 8) - 1] == detail
    parameters = []
    for field in SHAPES[name][0].split():
        key, kind = field.split(":")
        parameters.append(key)
        if kind in {"m", "v", "w"}:
            parameters.append(key + "_len")
    return (status & 255) + 256 * (parameters.index(detail) + 1)


def test_fixture_rows_replay() -> None:
    """Every `R` line gives the same status, detail field and result bits."""
    rows, _ = read_lines(results_path())
    assert rows, "no R line in the result file"
    problems = [p for p in map(compare_line, rows) if p]
    assert not problems, f"{len(problems)} differences, first {SHOW}:\n" + "\n".join(
        problems[:SHOW]
    )


def test_every_function_covered() -> None:
    """Every function has a table entry and both bindings; the `R` count equals `END`."""
    rows, end = read_lines(results_path())
    assert end is not None, "the last line is not END <count>"
    assert end == len(rows), f"END says {end} rows, the file has {len(rows)}"
    missing = sorted({row[2] for row in rows} - TABLE.keys())
    assert not missing, f"no table entry for {missing}"
    absent = sorted(TABLE.keys() - {row[2] for row in rows})
    assert not absent, f"no native row for {absent}"
    missing = [
        name + suffix
        for name in TABLE
        for suffix in ("", "_f32")
        if not callable(getattr(nb, name + suffix, None))
    ]
    assert not missing, f"package bindings missing: {missing}"


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """An unset fixture path fails explicitly instead of skipping replay."""
    monkeypatch.delenv(ENV, raising=False)
    with pytest.raises(pytest.fail.Exception, match=ENV):
        results_path()


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", TABLE)
def test_binding_stubs_and_prototypes(name: str, suffix: str) -> None:
    """Every replay binding has a typed stub and an explicit C prototype."""
    public = name + suffix
    stub = Path(nb.__file__).with_suffix(".pyi").read_text()
    assert f"def {public}(" in stub
    assert public in nb.__all__
    types, result = PROTOTYPES[public]
    assert types[-1]._type_.__name__ == "ErrorDetail"
    assert result.__name__ == "c_int"


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", [key for key in TABLE if ":x" in SHAPES[key][0]])
def test_fixed_vector_lengths(name: str, suffix: str) -> None:
    """A malformed fixed input is rejected before the C call for either precision."""
    fields = dict(field.split(":") for field in SHAPES[name][0].split())
    args = {key: [1.0, 0.0, 0.0] if kind == "x" else 1.0 for key, kind in fields.items()}
    for vector, kind in fields.items():
        if kind != "x":
            continue
        for size in (2, 4):
            args[vector] = [1.0] * size
            with pytest.raises(ValueError, match="exactly three"):
                getattr(nb, name + suffix)(**args)
        args[vector] = [1.0, 0.0, 0.0]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["kick", "drift"])
def test_stage_body_counts(name: str, suffix: str) -> None:
    """Stages reject unequal body counts rather than silently truncating their update."""
    with pytest.raises(ValueError, match="equal body counts"):
        getattr(nb, name + suffix)([[0.0] * 3], [[0.0] * 3] * 2, 1.0)
