"""Parity of the pyo3 functions of pyrmathnbody._native_pyo3 with the ctypes layer.

The gate builds python/pyo3 and names the cdylib in RICEMATH_NBODY_PYO3.
"""

import ast
import copy
import importlib.util
import inspect
import math
import os
import struct
import sys
import threading
from array import array
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathnbody import _functions

NAME = "pyrmathnbody._native_pyo3"
STUBS = Path(_functions.__file__).resolve().parent / "_native_pyo3.pyi"
HELPERS = {"status_class", "raise_rust_error"}
MU = [1.0, 0.001, 0.002]
POS = [[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [0.0, 1.5, 0.2]]
VEL = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.1], [-0.8, 0.0, 0.0]]
NAN = float("nan")


def load_pyo3() -> ModuleType:
    """Import the cdylib named by RICEMATH_NBODY_PYO3 as pyrmathnbody._native_pyo3."""
    if NAME not in sys.modules:
        spec = importlib.util.spec_from_file_location(NAME, os.environ["RICEMATH_NBODY_PYO3"])
        assert spec is not None
        assert spec.loader is not None
        sys.modules[NAME] = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(sys.modules[NAME])
    return sys.modules[NAME]


def fields(base: str) -> list[tuple[str, str]]:
    """Return the (name, kind) fields of a ctypes shape."""
    return [tuple(f.split(":")) for f in _functions.SHAPES[base][0].split()]


def arguments(base: str, bad: str | None = None) -> list:
    """Build fresh valid arguments; `bad` puts a NaN into the first input of that kind."""
    values: dict[str, object] = {}
    for key, kind in fields(base):
        value = {
            "m": list(MU),
            "v": copy.deepcopy(VEL if key == "vel" else POS),
            "w": copy.deepcopy(VEL if "vel" in key else POS),
            "x": [1.0, 0.5, 0.25] if key[0] in "rp" else [0.1, -0.2, 0.05],
            "s": 1.5 if key in {"a", "a1", "a2", "r", "r_crit"} else 0.01,
            "i": 3,
        }[kind]
        if kind == "s" and key == "r":
            value = 0.5
        if bad == kind:
            if kind == "s":
                value = NAN
            elif kind == "m":
                value[0] = NAN
            else:
                value[0] = NAN if kind == "x" else [NAN, 0.0, 0.0]
            bad = None
        values[key] = value
    args = list(values.values())
    if base == "leapfrog_kdk_compensated":
        args[4:6] = [(args[4], args[5])]
    return args


def same(a: object, b: object) -> bool:
    """Compare results, with NaN equal to NaN."""
    if isinstance(a, float) and isinstance(b, float):
        return a == b or (math.isnan(a) and math.isnan(b))
    if isinstance(a, list | tuple) and isinstance(b, list | tuple):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b, strict=True))
    return a == b


def outcome(func: object, args: list) -> tuple:
    """Run a call; return the result or the error class and fields, and the arguments after."""
    try:
        return ("ok", func(*args), args)
    except _functions.NbodyError as exc:
        return ("nbody", type(exc).__name__, exc.status, exc.position, exc.name, exc.reason)
    except (TypeError, ValueError) as exc:
        return ("other", type(exc).__name__)


def pyo3_outcome(func: object, args: list) -> tuple:
    """Run a pyo3 call like `outcome`, with the pyo3 error classes."""
    module = load_pyo3()
    try:
        return ("ok", func(*args), args)
    except module.NbodyError as exc:
        return ("nbody", type(exc).__name__, exc.status, exc.position, exc.name, exc.reason)
    except (TypeError, ValueError) as exc:
        return ("other", type(exc).__name__)


def test_public_names_and_signatures() -> None:
    """Every ctypes function exists in the pyo3 module with the same signature, and back."""
    module = load_pyo3()
    for name, func in _functions.FUNCTIONS.items():
        assert hasattr(module, name), name
        assert str(inspect.signature(getattr(module, name))) == str(inspect.signature(func)), name
    public = {
        n for n in dir(module) if not n.startswith("_") and inspect.isbuiltin(getattr(module, n))
    }
    assert public - HELPERS == set(_functions.FUNCTIONS)


@pytest.mark.parametrize("kind", ["m", "s", "x", "valid"])
def test_same_error_classes(kind: str) -> None:
    """Each call gives the same result or the same error class and fields in both layers."""
    module = load_pyo3()
    raised = 0
    for name, func in _functions.FUNCTIONS.items():
        base = name.removesuffix("_f32")
        bad = None if kind == "valid" else kind
        expected = outcome(func, arguments(base, bad))
        found = pyo3_outcome(getattr(module, name), arguments(base, bad))
        assert same(list(expected), list(found)), (name, expected, found)
        raised += expected[0] == "nbody"
    if kind in {"m", "s"}:
        assert raised >= 20, raised


def test_marshal_errors() -> None:
    """A wrong row length, step count or corr pair raises the same class in both layers."""
    module = load_pyo3()
    for name, mutate in [
        ("energy", lambda a: a[1].__setitem__(0, [0.0, 0.0])),
        ("dot", lambda a: a[0].pop()),
        ("leapfrog_kdk", lambda a: a.__setitem__(6, -1)),
        ("leapfrog_kdk", lambda a: a.__setitem__(6, 2.0)),
        ("leapfrog_kdk_compensated", lambda a: a.__setitem__(4, (a[1],))),
        ("kick", lambda a: a[1].pop()),
    ]:
        args = arguments(name)
        mutate(args)
        expected = outcome(_functions.FUNCTIONS[name], copy.deepcopy(args))
        assert expected[0] == "other"
        assert pyo3_outcome(getattr(module, name), copy.deepcopy(args)) == expected, name


def f32(value: float) -> bool:
    """Whether a float is exactly a 32-bit float."""
    return math.isnan(value) or struct.unpack("f", struct.pack("f", value))[0] == value


def test_f64_f32_forms() -> None:
    """Both forms exist; the f32 form gives f32 values and the f64 form the ctypes f64 bits."""
    module = load_pyo3()
    for base in _functions.SHAPES:
        assert callable(getattr(module, base))
        assert callable(getattr(module, base + "_f32"))
    for base in ["energy", "norm", "moment_of_inertia", "virial_ratio"]:
        wide = getattr(module, base)(*arguments(base))
        narrow = getattr(module, base + "_f32")(*arguments(base))
        assert wide == _functions.FUNCTIONS[base](*arguments(base))
        assert narrow == _functions.FUNCTIONS[base + "_f32"](*arguments(base))
        assert f32(narrow)
        assert not f32(wide) or wide == narrow
    args = arguments("leapfrog_kdk")
    module.leapfrog_kdk_f32(*args)
    assert all(f32(x) for row in args[1] for x in row)


def flat(rows: list[list[float]], code: str = "d") -> array:
    """Flatten body rows into an array of the type code."""
    return array(code, [x for row in rows for x in row])


def test_buffer_inputs_edge_cases() -> None:
    """array.array, bytes-like and memoryview inputs; wrong format or length fails like ctypes."""
    module = load_pyo3()
    ct = _functions.FUNCTIONS
    expected = module.energy(MU, POS, VEL, 0.01)
    assert module.energy(array("d", MU), flat(POS), memoryview(flat(VEL)), 0.01) == expected
    raw = memoryview(flat(POS).tobytes()).cast("d")
    assert module.energy(MU, raw, flat(VEL), 0.01) == expected
    assert module.energy_f32(array("f", MU), flat(POS, "f"), VEL, 0.01) == ct["energy_f32"](
        MU, POS, VEL, 0.01
    )
    assert module.momentum(b"\x01\x02\x03", VEL) == ct["momentum"](b"\x01\x02\x03", VEL)
    assert module.norm(array("d", [3.0, 4.0, 0.0])) == 5.0
    lists = arguments("leapfrog_kdk")
    buffers = [array("d", MU), flat(POS), flat(VEL), flat(POS), 0.01, 0.01, 3]
    module.leapfrog_kdk(*lists)
    module.leapfrog_kdk(*buffers)
    assert list(buffers[1]) == [x for row in lists[1] for x in row]
    assert list(buffers[2]) == [x for row in lists[2] for x in row]
    for bad in [array("d", [0.0] * 5), array("i", [0] * 9)]:
        assert outcome(ct["energy"], [MU, bad, VEL, 0.01])[0:2] == ("other", "TypeError")
        assert pyo3_outcome(module.energy, [MU, bad, VEL, 0.01])[0:2] == ("other", "TypeError")
    short = array("d", [1.0, 2.0])
    assert outcome(ct["norm"], [short]) == ("other", "ValueError")
    assert pyo3_outcome(module.norm, [short]) == ("other", "ValueError")
    frozen = memoryview(flat(POS).tobytes()).cast("d")
    args = [MU, frozen, flat(VEL), flat(POS), 0.01, 0.01, 1]
    assert pyo3_outcome(module.leapfrog_kdk, args) == ("other", "TypeError")


def test_gil_released() -> None:
    """Two threads run a long integration at the same time with correct results."""
    module = load_pyo3()
    reference = arguments("leapfrog_kdk")
    reference[6] = 20000
    module.leapfrog_kdk(*reference)
    barrier = threading.Barrier(2)
    results: list[list] = []

    def work() -> None:
        args = arguments("leapfrog_kdk")
        args[6] = 20000
        barrier.wait()
        module.leapfrog_kdk(*args)
        results.append(args)

    threads = [threading.Thread(target=work) for _ in range(2)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(timeout=50)
    assert len(results) == 2
    assert all(r[1] == reference[1] and r[2] == reference[2] for r in results)


def test_stubs_match() -> None:
    """Each public function of the module has a stub with the same parameter names."""
    module = load_pyo3()
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    classes = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    for name in dir(module):
        value = getattr(module, name)
        if name.startswith("_"):
            continue
        if inspect.isclass(value):
            assert name in classes, name
            continue
        if not inspect.isbuiltin(value):
            continue
        assert name in stubs, name
        stub = stubs[name].args
        assert not stub.defaults, name
        assert not stub.kwonlyargs, name
        params = list(inspect.signature(value).parameters.values())
        assert [a.arg for a in stub.args] == [p.name for p in params], name
        assert all(p.default is inspect.Parameter.empty for p in params), name
    assert set(stubs) <= {n for n in dir(module) if not n.startswith("_")}
