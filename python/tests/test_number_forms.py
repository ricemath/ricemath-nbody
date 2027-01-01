"""Type dispatch preserves plain calls and checks exact inputs before rounding."""

import copy
import csv
import operator
import subprocess
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING, cast

import numpy as np
import pyrmathnbody as nb
import pytest
from pyrmathnbody import _functions, _hybrid, hybrid, x13
from pyrmathnbody._functions import SHAPES
from pyrmathnbody._number_forms import FORMS, HYBRID_FORMS, X13_FORMS
from pyrmathnbody._x13 import _F32, _F64

if TYPE_CHECKING:
    from pyrmathnbody import _Real


def test_given_large_integer_when_rounded_then_error() -> None:
    """An integer lost by double precision must never reach the native call."""
    with pytest.raises(ValueError, match="exactly"):
        nb.changeover_weight(2**53 + 1, 1)


def test_given_boolean_when_real_then_refused() -> None:
    """Python bool is not an accepted real input, including inside vectors."""
    with pytest.raises(TypeError, match="bool"):
        nb.changeover_weight(r=True, r_crit=1.0)
    with pytest.raises(TypeError, match="bool"):
        nb.scale(1.0, [True, 0.0, 0.0])


def test_given_fractions_when_rounded_then_plain_result() -> None:
    """Ratios are rounded only at the boundary, consistently with plain doubles."""
    assert nb.changeover_weight(Fraction(1, 2), Fraction(1)) == nb.changeover_weight(0.5, 1.0)
    with pytest.raises(ZeroDivisionError):
        nb.changeover_weight(Fraction(1, 0), 1)


def test_given_plain_import_when_loaded_then_no_numpy_import() -> None:
    """The package must not load the optional numpy dependency."""
    run = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathnbody; assert 'numpy' not in sys.modules",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode == 0, run.stderr


def _split(text: str, separator: str = ",") -> list[str]:
    """Split the small Rust example syntax outside nested containers."""
    result, depth = [""], 0
    for ch in text:
        depth += (ch in "[({") - (ch in "])}")
        if ch == separator and depth == 0:
            result.append("")
        else:
            result[-1] += ch
    return [s.strip() for s in result if s.strip()]


def _example(text: str) -> object:
    """Decode catalogue literals, including repeated arrays, without evaluating code."""
    text = text.replace("&mut ", "").replace("&", "").replace("_f64", "").strip()
    if text.startswith("["):
        inner = text[1:-1]
        repeat = _split(inner, ";")
        if len(repeat) == 2:
            return [_example(repeat[0]) for _ in range(int(repeat[1]))]
        return [_example(part) for part in _split(inner)]
    if text.startswith("("):
        return tuple(_example(part) for part in _split(text[1:-1]))
    return float(text) if any(ch in text for ch in ".eE") else int(text)


def _catalogue() -> list[dict[str, str]]:
    """Load the authoritative list independently from the generated registrations."""
    with (Path(__file__).resolve().parents[2] / "docs/number-forms.tsv").open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def _map(value: object, convert: Callable) -> object:
    """Change every real leaf, leaving the integer step control to the caller."""
    if isinstance(value, list | tuple):
        return [_map(item, convert) for item in value]
    return convert(value)


def test_given_catalogue_when_coverage_checked_then_form_or_reason() -> None:
    """Every listed form has a registration or a specific page explanation."""
    page = (Path(__file__).resolve().parents[1] / "README.md").read_text()
    for row in _catalogue():
        name = row["function"]
        if row["f64"] == "-":
            continue
        if name.startswith("hybrid_"):
            short = name.removeprefix("hybrid_")
            _, f32, ratio = HYBRID_FORMS[short]
            assert f32 == (row["f32"] != "-")
            assert ratio == (row["ratio"] != "-")
            assert callable(getattr(hybrid, short))
            continue
        extension = {
            "accelerations_tiled_nhp07": "tiled_nhp07",
            "accelerations_tree_bh86": "tree_bh86",
            "henon_units_hm86": "henon_units_hm86",
            "to_henon_hm86": "to_henon_hm86",
        }
        if name in extension:
            short = extension[name]
            _, f32, ratio = X13_FORMS[short]
            assert f32 == (row["f32"] != "-")
            assert ratio == (row["ratio"] != "-")
            assert callable(getattr(x13, short))
            if not ratio:
                assert f"`{name}`" in page.split("No ratio or integer form:")[1]
            continue
        if name not in FORMS:
            assert f"| `{name}` |" in page, name
            continue
        _, f32, ratio = FORMS[name]
        assert f32 == (row["f32"] != "-"), name
        assert ratio == (row["ratio"] != "-"), name
        assert callable(getattr(nb, name)), name
        if f32:
            assert callable(getattr(nb, name + "_f32")), name
        if not ratio:
            assert f"`{name}`" in page.split("No ratio or integer form:")[1], name


@pytest.mark.parametrize("form", ["plain", "integer", "ratio", "f32"])
@pytest.mark.parametrize(
    "row", [r for r in _catalogue() if r["function"] in SHAPES], ids=operator.itemgetter("function")
)
def test_given_catalogue_example_when_called_then_matches_plain(row: dict, form: str) -> None:
    """All available forms execute the listed example, including in-place outputs."""
    name = row["function"]
    column = {"plain": "f64", "integer": "integer", "ratio": "ratio", "f32": "f32"}[form]
    if row[column] == "-":
        return
    text = row["example"]
    raw = [_example(part) for part in _split(text)] if text else [[1.0, 2.0, 3.0]]
    if not text and name in {"add", "sub", "dot", "cross"}:
        raw *= 2
    fields = [part.split(":") for part in SHAPES[name][0].split()]
    if name == "leapfrog_kdk_compensated":
        fields[4:6] = [["corr", "w"]]
    convert = {
        "plain": float,
        "integer": lambda x: int(x) if float(x).is_integer() else float(x),
        "ratio": lambda x: Fraction(str(x)),
        "f32": np.float32,
    }[form]
    supplied = [
        _map(value, convert) if kind != "i" else value
        for value, (_, kind) in zip(raw, fields, strict=True)
    ]
    expected_args = copy.deepcopy(supplied)
    for i, (_, kind) in enumerate(fields):
        if kind != "i":
            expected_args[i] = _map(expected_args[i], float)
    native = _functions.FUNCTIONS[name + ("_f32" if form == "f32" else "")]
    expected = native(*expected_args)
    actual = getattr(nb, name)(*supplied)
    assert actual == expected, (name, form)
    for i, (_, kind) in enumerate(fields):
        if kind == "w":
            assert supplied[i] == expected_args[i], (name, form)


def test_given_numpy_scalars_when_called_then_single_precision() -> None:
    """Numpy float32 dispatch matches the explicit native f32 path, also with keywords."""
    r, limit = np.float32(0.2), np.float32(1)
    assert nb.changeover_weight(r=r, r_crit=limit) == nb.changeover_weight_f32(
        float(r), float(limit)
    )
    vectors = np.array([[1.0, 2.0, 3.0]], dtype=np.float32)
    assert nb.momentum(np.array([2.0], dtype=np.float32), vectors) == [2.0, 4.0, 6.0]
    with pytest.raises(ValueError, match="range of f32"):
        nb.changeover_weight_f32(1e40, 1.0)


def test_given_mixed_numbers_when_called_then_checked_double() -> None:
    """A float beside an integer uses f64, after lossless integer validation."""
    with pytest.raises(ValueError, match="exactly"):
        nb.changeover_weight(2**53 + 1, 1.0)
    assert nb.scale(2, [Fraction(1, 2), 1.0, 2]) == [1.0, 2.0, 4.0]
    assert nb.changeover_weight(Fraction(2**54, 2), 1.0) == 1.0


@pytest.mark.parametrize("method", ["c99", "dll98"])
@pytest.mark.parametrize("form", ["plain", "integer", "ratio", "f32"])
def test_given_hybrid_example_when_called_then_controls_and_outputs_preserved(
    method: str, form: str
) -> None:
    """The catalogue's one-body example keeps integer controls and Boolean work flags."""
    convert = {"plain": float, "integer": int, "ratio": Fraction, "f32": np.float32}[form]
    # Real inputs are the one-body example of docs/number-forms.tsv; these are not fixtures.
    supplied = [
        _map(value, convert)
        for value in (
            [1.0],
            [[0.0] * 3],
            [[0.0] * 3],
            [1.0],
        )
    ]
    work = (_map([[0.0] * 3], convert), _map([[0.0] * 3], convert), [False])
    dt = np.float32(0.125) if form == "f32" else Fraction(1, 8) if form == "ratio" else 0.125
    last = 2 if method == "c99" else (1, 2, convert(0.5) if form != "integer" else 0.5)
    args = [*supplied, work, dt, 2, last]
    expected = [_map(value, float) for value in supplied]
    expected_work = ([[0.0] * 3], [[0.0] * 3], [False])
    expected_last = 2 if method == "c99" else (1, 2, 0.5)
    native = getattr(_hybrid, method + ("_f32" if form == "f32" else ""))
    native(*expected, expected_work, 0.125, 2, expected_last)
    assert getattr(hybrid, method)(*args) is None
    assert args[1:3] == expected[1:3]
    assert work == expected_work


def test_given_integer_work_tuple_when_integrated_then_copyback() -> None:
    """A compensated integrator writes through the tuple into both correction arrays."""
    corr: tuple[list[list[_Real]], list[list[_Real]]] = (
        [[0, 0, 0]],
        [[0, 0, 0]],
    )
    pos: list[list[_Real]] = [[0, 0, 0]]
    vel: list[list[_Real]] = [[1, 0, 0]]
    acc: list[list[_Real]] = [[0, 0, 0]]
    nb.leapfrog_kdk_compensated([1], pos, vel, acc, corr, 0, Fraction(1, 8), 2)
    assert pos == [[0.25, 0.0, 0.0]]
    assert corr == ([[0.0] * 3], [[0.0] * 3])
    with pytest.raises(ValueError, match="exactly"):
        nb.scale(1.0, [2**53 + 1, 0, 0])
    assert nb.scale(Fraction(1, -2), [2, 0, 0]) == [-1.0, 0.0, 0.0]


def test_given_generator_when_checked_then_no_drift() -> None:
    """The gate checks the generated wrappers and explanations with the standard library."""
    root = Path(__file__).resolve().parents[2]
    run = subprocess.run(
        [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode == 0, run.stderr


@pytest.mark.parametrize("form", ["plain", "integer", "ratio", "f32"])
@pytest.mark.parametrize("name", list(X13_FORMS))
def test_given_extension_example_when_called_then_matches_plain(name: str, form: str) -> None:
    """The present x13 binding carries forms while integer tree controls remain integers."""
    shape, _, ratio = X13_FORMS[name]
    if form in {"integer", "ratio"} and not ratio:
        return
    convert = {"plain": float, "integer": int, "ratio": Fraction, "f32": np.float32}[form]
    rows = {r["function"]: r for r in _catalogue()}
    base = {"tiled_nhp07": "accelerations_tiled_nhp07", "tree_bh86": "accelerations_tree_bh86"}.get(
        name, name
    )
    if name == "tree_bh86":
        # The catalogue supplies 16 empty tree nodes and an order buffer for two bodies.
        raw = [[1.0, 1.0], [[0.0] * 3, [2.0, 0.0, 0.0]], (0.0, 0.0, 16), [0, 0], [[0.0] * 3] * 2]
    else:
        raw = [_example(part) for part in _split(rows[base]["example"])]
    fields = [part.split(":") for part in shape.split()]
    actual, expected = [], []
    for value, (_, kind) in zip(raw, fields, strict=True):
        if kind == "i":
            actual.append(copy.deepcopy(value))
            expected.append(copy.deepcopy(value))
        elif kind == "tree":
            assert isinstance(value, list | tuple)
            actual.append((*cast("list[object]", _map(value[:2], convert)), value[2]))
            expected.append((*cast("list[object]", _map(value[:2], float)), value[2]))
        else:
            actual.append(_map(value, convert))
            expected.append(_map(value, float))
    native = (_F32 if form == "f32" else _F64)[name]
    assert getattr(x13, name)(*actual) == native(*expected)
    for i, (_, kind) in enumerate(fields):
        if kind == "w":
            assert actual[i] == expected[i]
