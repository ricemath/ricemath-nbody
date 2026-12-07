"""The pyo3 module pyrmnbody._native_pyo3 against the ctypes exception classes.

The gate builds python/pyo3 and names the cdylib in RICEMATH_NBODY_PYO3.
"""

import ast
import importlib.util
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmnbody import _functions

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
NAME = "pyrmnbody._native_pyo3"
NAMES = [
    "NbodyError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]


def load_pyo3() -> ModuleType:
    """Import the cdylib named by RICEMATH_NBODY_PYO3 as pyrmnbody._native_pyo3."""
    if NAME not in sys.modules:
        spec = importlib.util.spec_from_file_location(NAME, os.environ["RICEMATH_NBODY_PYO3"])
        assert spec is not None
        assert spec.loader is not None
        sys.modules[NAME] = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(sys.modules[NAME])
    return sys.modules[NAME]


def ctypes_status_map() -> dict[int, str]:
    """Read the status-to-class dict literal `errors` of the ctypes layer from its source."""
    tree = ast.parse(Path(_functions.__file__).read_text(encoding="utf-8"))
    found = [
        node.value
        for node in ast.walk(tree)
        if isinstance(node, ast.Assign)
        and ast.unparse(node.targets[0]) == "errors"
        and isinstance(node.value, ast.Dict)
    ]
    assert len(found) == 1, "one status map in the ctypes layer"
    pairs = zip(found[0].keys, found[0].values, strict=True)
    return {
        key.value: value.id
        for key, value in pairs
        if isinstance(key, ast.Constant)
        and isinstance(key.value, int)
        and isinstance(value, ast.Name)
    }


def ctypes_class_name(status: int) -> str:
    """Return the class name that the ctypes layer raises for status."""
    return ctypes_status_map().get(status & 255, "UnknownError")


def detail(reason: bytes) -> _functions.ErrorDetail:
    """Make a ctypes detail record with the reason bytes."""
    record = _functions.ErrorDetail()
    record.reason = reason
    return record


def test_module_imports() -> None:
    """The cdylib imports as pyrmnbody._native_pyo3 with its classes."""
    module = load_pyo3()
    assert module.__name__ == NAME
    assert all(getattr(module, name).__module__ == NAME for name in NAMES)


def test_workspace_excludes_pyo3() -> None:
    """python/pyo3 is no workspace member; only the exclude entry is new."""
    metadata = json.loads(Path(os.environ["RICEMATH_NBODY_METADATA"]).read_text(encoding="utf-8"))
    assert not any(Path(p["manifest_path"]).is_relative_to(PACKAGE) for p in metadata["packages"])
    assert tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"][
        "exclude"
    ] == ["python/pyo3"]
    # The commit that added the exclude entry changed no other line of the root Cargo.toml.
    command = [
        "/usr/bin/git",
        "log",
        "-p",
        "-n",
        "1",
        "--format=%H",
        "-S",
        'exclude = ["python/pyo3"]',
        "--",
        "Cargo.toml",
    ]
    patch = subprocess.run(
        command, cwd=ROOT, capture_output=True, text=True, check=True, timeout=30
    ).stdout
    lines = patch.splitlines()
    changed = [
        line
        for line in lines
        if line.startswith(("+", "-")) and not line.startswith(("+++", "---"))
    ]
    assert changed == ['+exclude = ["python/pyo3"]']


def test_error_classes_match() -> None:
    """Each class has the name, bases, fields and status of the ctypes class."""
    module = load_pyo3()
    for name in NAMES:
        mine, theirs = getattr(module, name), getattr(_functions, name)
        assert [b.__name__ for b in mine.__mro__] == [b.__name__ for b in theirs.__mro__]
        assert [b.__name__ for b in mine.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert mine.__doc__ == theirs.__doc__
    numbers = {status: cls.__name__ for status, cls in module.STATUS_CLASSES.items()}
    assert all(numbers[status] == name for status, name in ctypes_status_map().items())
    names = ["mu", "pos", "vel"]
    for status in (1, 2 | (1 << 8), 3 | (3 << 8), 4, 5 | (2 << 8), 300):
        record = detail(b"not finite")
        mine = module.status_class(status)(status, record, names)
        theirs = getattr(_functions, ctypes_class_name(status))(status, record, names)
        assert type(mine).__name__ == type(theirs).__name__
        for field in ("status", "position", "name", "reason", "args"):
            assert getattr(mine, field) == getattr(theirs, field), field
        assert mine.detail is record
        assert str(mine) == str(theirs)
    # A position past the names fails the same way in both layers.
    for layer in (_functions, module):
        with pytest.raises(IndexError):
            layer.NbodyError(9 << 8 | 1, detail(b"x"), names)


def test_status_to_class_mapping() -> None:
    """Each status and Rust error raises the class of the ctypes layer."""
    module = load_pyo3()
    for status in [0, 1, 2, 3, 4, 5, 6, 255, -1, 1 | (1 << 8), 2 | (7 << 8), 4 | (2 << 8)]:
        assert module.status_class(status).__name__ == ctypes_class_name(status), status
    assert module.status_class(1) is module.InvalidInputError
    # Each Rust error kind raises the class of its C status in capi/src/lib.rs.
    capi = (ROOT / "capi" / "src" / "lib.rs").read_text(encoding="utf-8")
    constants = dict(re.findall(r"pub const RM_NBODY_(\w+): i32 = (\d+);", capi))
    for kind in ("invalid_input", "no_value"):
        status = int(constants[kind.upper()])
        with pytest.raises(module.NbodyError) as caught:
            module.raise_rust_error(kind)
        assert type(caught.value).__name__ == ctypes_class_name(status)
        assert (caught.value.status, caught.value.position) == (status, None)
        assert caught.value.reason
    with pytest.raises(ValueError, match="not finite"):
        module.raise_rust_error("invalid_input")
    with pytest.raises(ValueError, match="unknown kind") as other:
        module.raise_rust_error("other")
    assert not isinstance(other.value, module.NbodyError)


def test_no_unsafe_no_numpy() -> None:
    """The pyo3 package has no unsafe code and no numpy crate."""
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    assert sources
    assert not [p for p in sources if re.search(r"\bunsafe\b", p.read_text(encoding="utf-8"))]
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert all(
        "numpy" not in manifest.get(t, {})
        for t in ("dependencies", "dev-dependencies", "build-dependencies")
    )
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    assert all(package["name"] != "numpy" for package in lock["package"])
