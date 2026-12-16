"""The hybrid integrators in both Python layers against the results of the Rust core.

The gate writes the Rust results with the `hybrid_results` example of the wasm crate and names
the file in RICEMATH_NBODY_HYBRID.
"""

import os
import struct
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathnbody import _functions, _hybrid, hybrid
from test_pyo3_parity import load_pyo3

FORMS = ["c99", "c99_f32", "dll98", "dll98_f32"]


def layers() -> list[ModuleType]:
    """Return the public module, the ctypes layer and the pyo3 submodule."""
    return [hybrid, _hybrid, load_pyo3().hybrid]


def rust_rows() -> dict[str, tuple[list[float], list[str]]]:
    """Return the argument values and the result bits of Rust for each form."""
    rows = {}
    for line in Path(os.environ["RICEMATH_NBODY_HYBRID"]).read_text().splitlines():
        method, kind, args, out = line.split("\t")
        values = [struct.unpack(">d", bytes.fromhex(x))[0] for x in args.split(",")]
        rows[method + ("" if kind == "f64" else "_f32")] = (values, out.split(","))
    return rows


def arguments(form: str) -> list:
    """Build the Python arguments of the case that Rust integrated."""
    values = rust_rows()[form][0]
    n, dt, steps = int(values[0]), values[1], int(values[2])
    nested = form.startswith("dll98")
    head = 6 if nested else 4
    last = (int(values[3]), int(values[4]), values[5]) if nested else int(values[3])
    mu = values[head : head + n]

    def rows(start: int) -> list[list[float]]:
        return [values[start + 3 * i : start + 3 * i + 3] for i in range(n)]

    pos, vel = rows(head + n), rows(head + 4 * n)
    work = (rows(head + n), rows(head + 4 * n), [True] * n)
    return [mu, pos, vel, values[head + 7 * n :], work, dt, steps, last]


@pytest.mark.parametrize("form", FORMS)
def test_bits_agree_with_rust(form: str) -> None:
    """Given an encounter, when each layer integrates it, then the bits are those of Rust."""
    expected = rust_rows()[form][1]
    for layer in layers():
        args = arguments(form)
        assert getattr(layer, form)(*args) is None
        found = [struct.pack(">d", x).hex() for rows in args[1:3] for row in rows for x in row]
        assert found == expected, layer.__name__
        assert all(isinstance(flag, bool) for flag in args[4][2])


def outcome(func: Callable[..., object], args: list, base: type[Exception]) -> tuple:
    """Return the error class and fields of a failing call."""
    try:
        func(*args)
    except base as exc:
        fields = ("status", "position", "name", "reason")
        return (type(exc).__name__, *(getattr(exc, field) for field in fields))
    except ValueError as exc:
        return (type(exc).__name__, str(exc))
    return ("ok",)


@pytest.mark.parametrize(
    ("form", "index", "value", "name"),
    [
        ("c99", 3, [0.0] * 3, "r_crit"),
        ("c99", 5, float("nan"), "dt"),
        ("c99_f32", 7, 0, "substeps"),
        ("c99", 4, ([], [], []), "q"),
        ("dll98", 7, (9, 3, 0.5), "levels"),
        ("dll98", 7, (2, 0, 0.5), "substeps"),
        ("dll98_f32", 7, (2, 3, 1.0), "ratio"),
    ],
)
def test_errors_agree(form: str, index: int, value: object, name: str) -> None:
    """Given a bad argument, when called, then both layers raise the same error and name it."""
    native = load_pyo3()
    args = arguments(form)
    args[index] = value
    expected = outcome(getattr(_hybrid, form), args, _functions.NbodyError)
    assert expected[0] == "InvalidInputError"
    assert expected[3] == name
    args = arguments(form)
    args[index] = value
    assert outcome(getattr(native.hybrid, form), args, native.NbodyError) == expected


@pytest.mark.parametrize(
    ("form", "index", "value"),
    [("c99", 6, -1), ("c99", 7, 2**32), ("dll98", 7, (256, 3, 0.5)), ("dll98", 7, (2, 3.0, 0.5))],
)
def test_counts_out_of_range(form: str, index: int, value: object) -> None:
    """Given a count outside its integer type, when called, then both raise ValueError."""
    for layer in layers():
        args = arguments(form)
        args[index] = value
        with pytest.raises(ValueError, match="must be"):
            getattr(layer, form)(*args)
