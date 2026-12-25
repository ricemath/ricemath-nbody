"""Replay native `fixture_results` rows with equal bits, status and detail fields.

RICEMATH_NBODY_RESULTS names the TSV: R, type, function, case, argument bits,
result bits, status, detail. Numbers use f64 hex bits; the last line is END <count>.
The decoding and comparison helpers are reusable by the thread test.
"""

import ctypes
import importlib.util
import os
import struct
import sys
from pathlib import Path
from types import ModuleType

import pyrmathnbody as nb
import pytest
from pyrmathnbody._functions import PROTOTYPES, SHAPES
from test_part2 import NAMES, _flat, _inputs
from test_part2 import _numbers as numbers

ENV = "RICEMATH_NBODY_RESULTS"
PYO3_ENV = "RICEMATH_NBODY_PYO3"
PYO3_NAME = "pyrmathnbody._native_pyo3"
SHOW = 10

# Part-two wire layouts use the existing decoder. Other entries give the wire order;
# SHAPES supplies parameter kinds and the positions of integer arguments.
TABLE: dict[str, str | None] = {
    **{
        name: " ".join(field.split(":")[0] for field in shape.split())
        for name, (shape, _) in SHAPES.items()
        if all(field.endswith((":s", ":x")) for field in shape.split())
    },
    **dict.fromkeys(
        [*NAMES, "suzuki4", "suzuki6", "yoshida4", "yoshida6", "triple_jump6", "triple_jump8"],
    ),
    "accelerations": "n softening mu pos",
    "energy": "n softening mu pos vel",
    "closest_pair": "n pos",
    "kick": "n h vel acc",
    "drift": "n h pos vel",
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


def pyo3_module() -> ModuleType:
    """Return the pyo3 module: the one in use, else the cdylib named by RICEMATH_NBODY_PYO3."""
    if nb.BACKEND.__name__ == PYO3_NAME:
        return nb.BACKEND
    if PYO3_NAME not in sys.modules:
        value = os.environ.get(PYO3_ENV)
        if not value:
            pytest.fail(f"pyrmathnbody does not use {PYO3_NAME} and {PYO3_ENV} is not set")
        spec = importlib.util.spec_from_file_location(PYO3_NAME, value)
        assert spec is not None
        assert spec.loader is not None
        sys.modules[PYO3_NAME] = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(sys.modules[PYO3_NAME])
    return sys.modules[PYO3_NAME]


def layer_module(layer: str) -> ModuleType:
    """Return the module that the replay calls: the package as imported, or the pyo3 module."""
    return pyo3_module() if layer == "pyo3" else nb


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


def decode(name: str, raw: list[float]) -> dict:
    """Return the keyword arguments of the package function for an argument list of a line."""
    if TABLE[name] is None:
        return _inputs(name, raw)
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
    return args


def call_line(row: list[str], module: ModuleType = nb) -> tuple[int, str, list[str]]:
    """Call the module for one `R` line: the status, the detail field and the result bits."""
    _, precision, name, _, arguments, _, _, _ = row
    function = getattr(module, name + ("_f32" if precision == "f32" else ""))
    args = decode(name, numbers(arguments))
    failure = None
    try:
        result = function(**args)
    except module.NbodyError as error:
        failure = error
    if failure is not None:
        error = failure
        assert error.detail.code == error.status
        assert error.detail.field.decode() == error.name
        return error.status, error.name or "-", []
    if SHAPES[name][1] == 0:
        keys = [
            "corr" if key in {"pos_c", "vel_c"} else key
            for key, kind in (field.split(":") for field in SHAPES[name][0].split())
            if kind == "w"
        ]
        result = [args[k] for k in dict.fromkeys(keys)]
    return 0, "-", [struct.pack(">d", v).hex() for v in ([] if result is None else _flat(result))]


def compare_line(row: list[str], module: ModuleType = nb) -> str | None:
    """`None` when the module equals the line, else a one-line description of the difference."""
    _, precision, name, case, _, results, status, detail = row
    where = f"{precision} {name} {case}"
    if not callable(getattr(module, name + ("_f32" if precision == "f32" else ""), None)):
        return f"{where}: package binding is missing"
    got_status, got_detail, got_bits = call_line(row, module)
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
    parameters = [
        parameter
        for key, kind in (field.split(":") for field in SHAPES[name][0].split())
        for parameter in ([key, key + "_len"] if kind in {"m", "v", "w"} else [key])
    ]
    return (status & 255) + 256 * (parameters.index(detail) + 1)


@pytest.mark.parametrize("layer", ["package", "pyo3"])
def test_fixture_rows_replay(layer: str) -> None:
    """Every `R` line (f64 and f32) gives the same status, detail field and result bits."""
    module = layer_module(layer)
    rows, _ = read_lines(results_path())
    assert rows, "no R line in the result file"
    assert {row[1] for row in rows} == {"f64", "f32"}
    problems = [p for p in (compare_line(row, module) for row in rows) if p]
    assert not problems, f"{len(problems)} differences, first {SHOW}:\n" + "\n".join(
        problems[:SHOW]
    )


def test_every_function_covered() -> None:
    """Every function has a table entry and both bindings; the `R` count equals `END`."""
    rows, end = read_lines(results_path())
    assert end is not None, "the last line is not END <count>"
    assert end == len(rows), f"END says {end} rows, the file has {len(rows)}"
    assert {row[2] for row in rows} == TABLE.keys(), "native functions differ from table"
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
    assert public in vars(nb)["__all__"]
    types, result = PROTOTYPES[public]
    assert types[-1]._type_.__name__ == "ErrorDetail"
    assert result is ctypes.c_int


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "name", [key for key in TABLE if ":x" in SHAPES[key][0] or key in {"kick", "drift"}]
)
def test_input_shapes(name: str, suffix: str) -> None:
    """Malformed vectors and unequal stage body counts fail before the C call."""
    if name in {"kick", "drift"}:
        with pytest.raises(ValueError, match="equal body counts"):
            getattr(nb, name + suffix)([[0.0] * 3], [[0.0] * 3] * 2, 1.0)
        return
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
