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
NAMES = [
    "NbodyError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
EXCLUDE_LINE = 'exclude = ["python/pyo3"]\n'


def load_pyo3() -> ModuleType:
    """Import the cdylib named by RICEMATH_NBODY_PYO3 as pyrmnbody._native_pyo3."""
    name = "pyrmnbody._native_pyo3"
    if name in sys.modules:
        return sys.modules[name]
    path = os.environ.get("RICEMATH_NBODY_PYO3")
    assert path, "RICEMATH_NBODY_PYO3 must name the built pyo3 cdylib"
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def ctypes_status_map() -> dict[int, str]:
    """Read the status-to-class dict literal of the ctypes layer from its source."""
    tree = ast.parse(Path(_functions.__file__).read_text(encoding="utf-8"))
    for node in ast.walk(tree):
        if (
            isinstance(node, ast.Assign)
            and isinstance(node.targets[0], ast.Name)
            and node.targets[0].id == "errors"
            and isinstance(node.value, ast.Dict)
        ):
            return {
                key.value: value.id
                for key, value in zip(node.value.keys, node.value.values, strict=True)
                if isinstance(key, ast.Constant) and isinstance(value, ast.Name)
            }
    pytest.fail("no status map in the ctypes layer")
    return {}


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
    assert module.__name__ == "pyrmnbody._native_pyo3"
    for name in NAMES:
        assert getattr(module, name).__module__ == "pyrmnbody._native_pyo3"


def test_workspace_excludes_pyo3() -> None:
    """python/pyo3 is no workspace member; only the exclude entry is new."""
    path = os.environ.get("RICEMATH_NBODY_METADATA")
    assert path, "RICEMATH_NBODY_METADATA must name the output of cargo metadata"
    members = json.loads(Path(path).read_text(encoding="utf-8"))["packages"]
    for package in members:
        assert not Path(package["manifest_path"]).is_relative_to(PACKAGE)
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    workspace = tomllib.loads(text)["workspace"]
    assert workspace["exclude"] == ["python/pyo3"]
    assert text.count(EXCLUDE_LINE) == 1
    # The previous root Cargo.toml: the newest committed one without the exclude entry.
    log = subprocess.run(
        ["/usr/bin/git", "log", "-n", "40", "--format=%H", "--", "Cargo.toml"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    # The commits go on standard input, so the command line holds only literals.
    commits = log.stdout.split()
    batch = subprocess.run(
        ["/usr/bin/git", "cat-file", "--batch"],
        cwd=ROOT,
        input="".join(f"{commit}:Cargo.toml\n" for commit in commits).encode(),
        capture_output=True,
        check=True,
        timeout=30,
    ).stdout
    for _ in commits:
        header, _, batch = batch.partition(b"\n")
        size = int(header.split()[2])
        old, batch = batch[:size].decode("utf-8"), batch[size + 1 :]
        if EXCLUDE_LINE not in old:
            assert text.replace(EXCLUDE_LINE, "") == old
            return
    pytest.fail("no earlier root Cargo.toml without the exclude entry")


def test_error_classes_match() -> None:
    """Each class has the name, bases, fields and status of the ctypes class."""
    module = load_pyo3()
    for name in NAMES:
        mine, theirs = getattr(module, name), getattr(_functions, name)
        assert [base.__name__ for base in mine.__bases__] == [
            base.__name__ for base in theirs.__bases__
        ]
        assert [base.__name__ for base in mine.__mro__] == [
            base.__name__ for base in theirs.__mro__
        ]
        assert mine.__doc__ == theirs.__doc__
    assert issubclass(module.InvalidInputError, ValueError)
    assert issubclass(module.NoValueError, module.NbodyError)
    # The status number of each class is the one of the ctypes layer.
    numbers = {status: cls.__name__ for status, cls in module.STATUS_CLASSES.items()}
    for status, name in ctypes_status_map().items():
        assert numbers[status] == name
    names = ["mu", "pos", "vel"]
    fields = ("status", "position", "name", "reason", "args")
    for status in (1, 2 | (1 << 8), 3 | (3 << 8), 4, 5 | (2 << 8), 300):
        record = detail(b"not finite")
        mine = module.status_class(status)(status, record, names)
        theirs = getattr(_functions, ctypes_class_name(status))(status, record, names)
        assert type(mine).__name__ == type(theirs).__name__
        for field in fields:
            assert getattr(mine, field) == getattr(theirs, field), field
        assert mine.detail is record
        assert str(mine) == str(theirs)
    # A position past the names fails the same way in both layers.
    with pytest.raises(IndexError):
        _functions.NbodyError(9 << 8 | 1, detail(b"x"), names)
    with pytest.raises(IndexError):
        module.NbodyError(9 << 8 | 1, detail(b"x"), names)


def test_status_to_class_mapping() -> None:
    """Each status and Rust error raises the class of the ctypes layer."""
    module = load_pyo3()
    statuses = [0, 1, 2, 3, 4, 5, 6, 255, -1, 1 | (1 << 8), 2 | (7 << 8), 4 | (2 << 8)]
    for status in statuses:
        assert module.status_class(status).__name__ == ctypes_class_name(status), status
    # Each Rust error kind raises the class of its C status in capi/src/lib.rs.
    capi = (ROOT / "capi" / "src" / "lib.rs").read_text(encoding="utf-8")
    constants = {
        name: int(value)
        for name, value in re.findall(r"pub const (RM_NBODY_\w+): i32 = (\d+);", capi)
    }
    rust_kinds = {
        "invalid_input": constants["RM_NBODY_INVALID_INPUT"],
        "no_value": constants["RM_NBODY_NO_VALUE"],
    }
    for kind, status in rust_kinds.items():
        with pytest.raises(module.NbodyError) as caught:
            module.raise_rust_error(kind)
        assert type(caught.value).__name__ == ctypes_class_name(status)
        assert caught.value.status == status
        assert caught.value.position is None
        assert caught.value.reason
    with pytest.raises(ValueError, match="not finite"):
        module.raise_rust_error("invalid_input")
    assert module.status_class(1) is module.InvalidInputError
    with pytest.raises(ValueError, match="unknown kind") as caught:
        module.raise_rust_error("other")
    assert not isinstance(caught.value, module.NbodyError)


def test_no_unsafe_no_numpy() -> None:
    """The pyo3 package has no unsafe code and no numpy crate."""
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    assert sources
    for path in sources:
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    for table in ("dependencies", "dev-dependencies", "build-dependencies"):
        assert "numpy" not in manifest.get(table, {})
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    assert all(package["name"] != "numpy" for package in lock["package"])
