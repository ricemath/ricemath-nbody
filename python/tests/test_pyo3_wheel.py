"""The maturin wheel, the import switch of pyrmnbody, the wheel workflow and the docs.

The gate builds the wheel and names it in RICEMATH_NBODY_WHEEL. In the source tree the
cdylib of RICEMATH_NBODY_PYO3 stands in for the module of the wheel.
"""

import importlib
import importlib.abc
import importlib.util
import inspect
import os
import re
import sys
import zipfile
from pathlib import Path
from types import ModuleType

import pyrmnbody as nb
import pytest

ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmnbody._native_pyo3"
ERRORS = [
    "NbodyError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
# The platforms of the wheel workflow before the move to maturin-action: (runner, target).
PLATFORMS = {
    ("ubuntu-24.04", "x86_64", "manylinux"),
    ("ubuntu-24.04", "x86_64", "musllinux"),
    ("ubuntu-24.04-arm", "aarch64", "manylinux"),
    ("ubuntu-24.04-arm", "aarch64", "musllinux"),
    ("macos-13", "x86_64", "macos"),
    ("macos-14", "aarch64", "macos"),
    ("windows-2022", "x64", "windows"),
}


class Block(importlib.abc.MetaPathFinder):
    """Hide the pyo3 module, as in an environment without it."""

    def find_spec(self, name: str, path: object = None, target: object = None) -> None:
        """Fail the import of the pyo3 module; leave every other import alone."""
        del path, target
        if name == NAME:
            raise ImportError(name)


def probe(*, with_pyo3: bool) -> dict:
    """Import pyrmnbody afresh with or without the pyo3 module; return names and signatures."""
    saved = {k: v for k, v in sys.modules.items() if k.split(".")[0] == "pyrmnbody"}
    for key in saved:
        del sys.modules[key]
    blocker = Block()
    try:
        if with_pyo3:
            # A pyo3 module initializes once per process: reuse the module object.
            sys.modules[NAME] = saved.get(NAME) or load_cdylib()
        else:
            sys.meta_path.insert(0, blocker)
        fresh = importlib.import_module("pyrmnbody")
        backend = fresh.BACKEND
        return {
            "backend": backend.__name__,
            "file": getattr(backend, "__file__", ""),
            "names": sorted(fresh.__all__),
            "signatures": {n: str(inspect.signature(getattr(fresh, n))) for n in fresh.__all__},
            "errors": {e: [c.__name__ for c in getattr(fresh, e).__mro__] for e in ERRORS},
            "library_error": fresh.LibraryNotFoundError.__name__,
        }
    finally:
        if blocker in sys.meta_path:
            sys.meta_path.remove(blocker)
        keep = sys.modules.get(NAME)
        for key in [k for k in sys.modules if k.split(".")[0] == "pyrmnbody"]:
            del sys.modules[key]
        sys.modules.update(saved)
        if keep is not None:
            sys.modules.setdefault(NAME, keep)


def load_cdylib() -> ModuleType:
    """Load the cdylib named by RICEMATH_NBODY_PYO3 as the pyo3 module."""
    value = os.environ.get("RICEMATH_NBODY_PYO3")
    if not value:
        pytest.fail("pyrmnbody does not use the pyo3 module and RICEMATH_NBODY_PYO3 is not set")
    spec = importlib.util.spec_from_file_location(NAME, value)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def wheel_file() -> Path:
    """Return the wheel of the gate; fail, never skip, when RICEMATH_NBODY_WHEEL is unset."""
    value = os.environ.get("RICEMATH_NBODY_WHEEL")
    if not value or not Path(value).is_file():
        pytest.fail(f"RICEMATH_NBODY_WHEEL={value!r} does not name the built wheel")
    return Path(value)


def test_native_module_in_use() -> None:
    """With the pyo3 module present, `import pyrmnbody` uses it as the compiled module."""
    view = probe(with_pyo3=True)
    assert view["backend"] == NAME
    assert re.search(r"_native_pyo3\.(abi3\.so|pyd|so)$", view["file"]), view["file"]
    if os.environ.get("RICEMATH_NBODY_INSTALLED"):
        # The installed wheel: this interpreter imported the compiled module of site-packages.
        assert nb.BACKEND is sys.modules[NAME]
        assert "site-packages" in Path(nb.BACKEND.__file__).parts


def test_ctypes_fallback() -> None:
    """Without the pyo3 module the ctypes layer is used, with the same names and signatures."""
    ctypes_view, pyo3 = probe(with_pyo3=False), probe(with_pyo3=True)
    assert ctypes_view["backend"] == "pyrmnbody._functions"
    assert ctypes_view["names"] == pyo3["names"]
    assert ctypes_view["signatures"] == pyo3["signatures"]
    assert ctypes_view["errors"] == pyo3["errors"]
    assert ctypes_view["library_error"] == pyo3["library_error"] == "LibraryNotFoundError"
    assert len(ctypes_view["names"]) > 10


def test_wheel_contents() -> None:
    """The wheel holds the abi3 pyo3 module and the ctypes layer files."""
    path = wheel_file()
    assert re.fullmatch(r"pyrmnbody-[^-]+-cp311-abi3-[^-]+\.whl", path.name), path.name
    names = zipfile.ZipFile(path).namelist()
    native = [n for n in names if re.fullmatch(r"pyrmnbody/_native_pyo3\.(abi3\.so|pyd)", n)]
    assert native, names
    for layer in ["__init__.py", "_functions.py", "_native.py", "_errors.py", "py.typed"]:
        assert f"pyrmnbody/{layer}" in names, layer
    assert "pyrmnbody/_native_pyo3.pyi" in names


def test_workflow_no_publish_no_secret() -> None:
    """wheels.yml builds with maturin-action on the same platforms, publishes nothing."""
    raw = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    # Comments may say what the workflow does not do; only the YAML lines count.
    text = "\n".join(line for line in raw.splitlines() if not line.lstrip().startswith("#"))
    assert re.search(r"uses: PyO3/maturin-action@[0-9a-f]{40} ", text)
    assert "cibuildwheel" not in text
    assert "secrets" not in text
    assert not re.search(r"publish|upload-pypi|twine|pypa/gh-action-pypi", text, re.IGNORECASE)
    rows = re.findall(r"\{ os: ([\w.-]+), target: (\w+), kind: (\w+)", text)
    assert set(rows) == PLATFORMS
    for line in re.findall(r"uses: (\S+)", text):
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", line), line


def test_docs_mention_pyo3() -> None:
    """docs/python.md says that the wheel uses the compiled pyo3 module."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmnbody._native_pyo3" in text
    assert re.search(r"wheel[^.]*compiled pyo3 module", text)
