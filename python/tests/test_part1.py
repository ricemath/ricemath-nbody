"""Given/When/Then checks against Rust bits, typing and per-call errors."""

import ast
import ctypes as ct
import dataclasses
import inspect
import os
import struct
import subprocess
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest
import ricemath_nbody as nb
from ricemath_nbody._errors import check
from ricemath_nbody._functions import FUNCTIONS
from ricemath_nbody._native import LIB, PROTOTYPES, ErrorDetail

ROOT = Path(__file__).resolve().parents[2]
# Hex bits come from one run of the Rust fixture_results example, not Python arithmetic.
ROWS = [
    line.split("\t")[1:]
    for line in Path(os.environ["RICEMATH_NBODY_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and line.split("\t")[2] in FUNCTIONS
]


def numbers(hexes: str) -> list[float]:
    """Decode f64 transport bits; f32 values are widened exactly by Rust."""
    return (
        [] if hexes == "-" else [struct.unpack(">d", bytes.fromhex(x))[0] for x in hexes.split(",")]
    )


def arguments(name: str, values: list[float]) -> dict:
    """Decode the native layout into Rust-order Python parameters."""
    result = {}
    if name in (
        "kick",
        "drift",
        "closest_pair",
        "accelerations",
        "energy",
        "yoshida4",
        "triple_jump6",
        "triple_jump8",
        "suzuki4",
        "suzuki6",
    ):
        count = int(values.pop(0))
        scalars = (
            ("h",)
            if name in ("kick", "drift")
            else ("softening", "dt", "steps")
            if (name in ("yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6"))
            else ("softening",)
            if name in ("accelerations", "energy")
            else ()
        )
        result.update({p: values.pop(0) for p in scalars})
        if "steps" in result:
            result["steps"] = int(result["steps"])
        for p in FUNCTIONS[name].split():
            if p in scalars:
                continue
            size = count if p == "mu" else 3 * count
            flat, values = values[:size], values[size:]
            result[p] = flat if p == "mu" else [flat[i : i + 3] for i in range(0, size, 3)]
            if name == "accelerations" and p == "pos":
                result["acc"] = [[0.0] * 3 for _ in range(count)]
                break
    else:
        for p in FUNCTIONS[name].split():
            size = 3 if p in ("a", "b", "r1", "v1", "r2", "v2") else 1
            part, values = values[:size], values[size:]
            result[p] = part if size == 3 else part[0]
    return result


def flatten(value: object) -> list[float]:
    """Flatten results and mutable arrays in Rust output order."""
    if value is None:
        return []
    if dataclasses.is_dataclass(value):
        value = dataclasses.astuple(value)
    if isinstance(value, (tuple, list)):
        return [x for item in value for x in flatten(item)]
    return [value]


@pytest.mark.parametrize("row", ROWS, ids=lambda row: "-".join(row[:3]))
def test_given_native_row_when_called_then_same_bits_or_error(row: list[str]) -> None:
    """Each scoped row preserves core bits or C error details."""
    precision, name, _case, inputs, expected, status, field = row
    args = arguments(name, numbers(inputs))
    function = getattr(nb, name + ("_f32" if precision == "f32" else ""))
    if int(status):
        with pytest.raises(nb.NbodyError) as caught:
            function(**args)
        error = caught.value
        assert error.status == int(status)
        assert error.name == ("" if field == "-" else field)
        assert error.position == ((int(status) >> 8) - 1 if int(status) >= 256 else None)
        assert error.reason
    else:
        result = function(**args)
        if name in ("kick", "drift", "accelerations"):
            result = args[{"kick": "vel", "drift": "pos", "accelerations": "acc"}[name]]
        elif name in ("yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6"):
            result = [args[p] for p in ("pos", "vel", "acc")]
        pack = "<f" if precision == "f32" else "<d"
        assert [struct.pack(pack, x) for x in flatten(result)] == [
            struct.pack(pack, x) for x in numbers(expected)
        ]


def test_given_package_when_inspected_then_stubs_and_version_match() -> None:
    """Exposed callables keep parameter names, twins and the Rust version."""
    tree = ast.parse((ROOT / "python/ricemath_nbody/__init__.pyi").read_text())
    declarations = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in nb.__all__:
        assert list(inspect.signature(getattr(nb, name)).parameters) == declarations[name]
    version = next(
        line.split('"')[1]
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version =")
    )
    assert nb.__version__ == version
    assert ct.sizeof(ErrorDetail) == 208
    counts = Counter((r[0], r[1]) for r in ROWS if r[5] == "0")
    assert all(counts[(p, name)] >= 1 for p in ("f32", "f64") for name in FUNCTIONS)


def test_given_missing_library_when_imported_then_names_both_paths(tmp_path: Path) -> None:
    """Missing explicit library fails import without silently using the fallback."""
    missing = tmp_path / "missing.so"
    completed = subprocess.run(
        [sys.executable, "-c", "import ricemath_nbody"],
        env={**os.environ, "RICEMATH_NBODY_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert completed.returncode != 0
    assert "LibraryNotFoundError" in completed.stderr
    assert str(missing) in completed.stderr
    assert "target/release" in completed.stderr


@pytest.mark.parametrize(
    ("kind", "cls"),
    [
        (1, nb.InvalidInputError),
        (2, nb.NoValueError),
        (3, nb.NullPointerError),
        (4, nb.PanicError),
        (5, nb.UnknownError),
    ],
)
def test_given_detail_when_checked_then_preserves_context(kind: int, cls: type) -> None:
    """Numeric detail is exposed only when its validity bit is set."""
    detail = ErrorDetail(
        field=b"mu",
        reason=b"test reason",
        set=31,
        expected=4,
        found=3,
        index=2,
        expected_value=1.5,
        found_value=2.5,
    )
    with pytest.raises(cls) as caught:
        check(kind + 256, detail)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        kind + 256,
        "mu",
        "test reason",
        0,
    )
    assert (error.expected, error.found, error.index) == (4, 3, 2)
    assert (error.expected_value, error.found_value) == (1.5, 2.5)
    assert error.kind_name == LIB.rm_nbody_error_kind_name(kind).decode()


def test_given_concurrent_errors_when_called_then_details_are_separate() -> None:
    """Concurrent calls carry independent field names and reasons."""

    def fail(value: float) -> tuple:
        try:
            nb.changeover_weight(value, -1.0)
        except nb.InvalidInputError as error:
            return error.status, error.name, error.reason
        pytest.fail("expected invalid input")

    with ThreadPoolExecutor(max_workers=2) as executor:
        results = list(executor.map(fail, [-1.0, 1.0] * 8))
    assert all(result[1] == ("r" if i % 2 == 0 else "r_crit") for i, result in enumerate(results))


def test_given_prototypes_when_read_then_match_header_order() -> None:
    """The prototype table covers all C functions in export order."""
    header = (ROOT / "capi/include/ricemath_nbody.h").read_text()
    names = [
        line.split("(")[0].split("rm_nbody_")[1]
        for line in header.splitlines()
        if line.startswith(("int32_t rm_nbody_", "const char *rm_nbody_"))
    ]
    assert [p[0] for p in PROTOTYPES] == names


@pytest.mark.parametrize(
    ("precision", "name", "_case", "inputs", "expected", "_status", "_field"),
    [
        row
        for row in ROWS
        if row[1] in ("kick", "drift", "add", "sub", "scale", "dot", "cross", "norm")
    ],
)
def test_given_second_input_when_called_then_core_bits(
    precision: str,
    name: str,
    _case: str,
    inputs: str,
    expected: str,
    _status: str,
    _field: str,
) -> None:
    """Use exact symmetries of the recorded Rust bits for a second valid input."""
    args = arguments(name, numbers(inputs))
    want = numbers(expected)
    if name in ("kick", "drift"):
        args["h"] = 0.0
        want = flatten(args["vel" if name == "kick" else "pos"])
    elif name in ("sub", "cross"):
        args["a"], args["b"] = args["b"], args["a"]
        want = [-x if x else 0.0 for x in want]
    elif name in ("add", "dot"):
        args["a"], args["b"] = args["b"], args["a"]
    else:
        args["a"] = [-x for x in args["a"]]
        if name == "scale":
            want = [-x for x in want]
    got = getattr(nb, name + ("_f32" if precision == "f32" else ""))(**args)
    if name in ("kick", "drift"):
        got = args["vel" if name == "kick" else "pos"]
    pack = "<f" if precision == "f32" else "<d"
    assert [struct.pack(pack, x) for x in flatten(got)] == [struct.pack(pack, x) for x in want]


@pytest.mark.parametrize("name", ["kick", "add"])
def test_given_null_pointer_when_checked_then_c_detail_is_preserved(name: str) -> None:
    """Unchecked core stages/vectors still report pointer errors at the C boundary."""
    vector = (ct.c_double * 3)()
    detail = ErrorDetail()
    call = (None, 1, vector, 1, 0.0) if name == "kick" else (None, vector, vector)
    code = getattr(LIB, "rm_nbody_" + name)(*call, ct.byref(detail))
    with pytest.raises(nb.NullPointerError) as caught:
        check(code, detail)
    assert (caught.value.status, caught.value.position) == (259, 0)
    assert caught.value.name == ("vel" if name == "kick" else "a")
    assert caught.value.reason == detail.reason.decode()


@pytest.mark.parametrize("bad", [-1, 2**32, 0.5])
def test_given_invalid_step_count_when_called_then_rejected(bad: object) -> None:
    """Ctypes must not silently truncate or wrap a Python step count."""
    with pytest.raises(ValueError, match="uint32"):
        nb.yoshida4([1.0], [[0.0] * 3], [[0.0] * 3], [[0.0] * 3], 0.0, 0.0, bad)


def test_given_bad_vector_when_called_then_rejected_before_c() -> None:
    """A short fixed vector cannot be passed to Rust as three valid components."""
    with pytest.raises(ValueError, match="three components"):
        nb.add([1.0], [1.0, 2.0, 3.0])
