"""The maturin wheel, the import switch of pyrmathnbody, the wheel workflow and the docs.

The gate builds the wheel and names it in RICEMATH_NBODY_WHEEL. In the source tree the
cdylib of RICEMATH_NBODY_PYO3 stands in for the module of the wheel.
"""

import importlib
import inspect
import os
import re
import sys
import zipfile
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathnbody as nb
import pytest
from test_pyo3_errors import load_pyo3

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmathnbody._native_pyo3"
ERRORS = [
    "NbodyError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
# The names and runners of the pinned platform template.
PLATFORMS = {
    ("linux-x86_64", "ubuntu-24.04"),
    ("linux-aarch64", "ubuntu-24.04-arm"),
    ("linux-i686", "ubuntu-24.04"),
    ("musllinux-x86_64", "ubuntu-24.04"),
    ("musllinux-aarch64", "ubuntu-24.04-arm"),
    ("macos-x86_64", "macos-15-intel"),
    ("macos-arm64", "macos-15"),
    ("windows-x64", "windows-2025"),
    ("windows-arm64", "windows-11-arm"),
}


def probe(*, with_pyo3: bool) -> dict:
    """Import pyrmathnbody afresh with or without the pyo3 module; return names and signatures."""
    saved = {k: v for k, v in sys.modules.items() if k.split(".")[0] == "pyrmathnbody"}
    for key in saved:
        del sys.modules[key]
    try:
        # A pyo3 module initializes once per process: reuse the module object. A None entry in
        # sys.modules makes the import fail, as in an environment without the pyo3 module.
        blocker = (saved.get(NAME) or load_pyo3()) if with_pyo3 else None
        # The import system accepts None here; the typeshed type of sys.modules does not.
        sys.modules[NAME] = cast("ModuleType", blocker)
        fresh = importlib.import_module("pyrmathnbody")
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
        keep = sys.modules.get(NAME)
        for key in [k for k in sys.modules if k.split(".")[0] == "pyrmathnbody"]:
            del sys.modules[key]
        sys.modules.update(saved)
        if keep is not None:
            sys.modules.setdefault(NAME, keep)


def wheel_file() -> Path:
    """Return the wheel of the gate; fail, never skip, when RICEMATH_NBODY_WHEEL is unset."""
    value = os.environ.get("RICEMATH_NBODY_WHEEL")
    if not value or not Path(value).is_file():
        pytest.fail(f"RICEMATH_NBODY_WHEEL={value!r} does not name the built wheel")
    return Path(value)


def test_native_module_in_use() -> None:
    """With the pyo3 module present, `import pyrmathnbody` uses it as the compiled module."""
    view = probe(with_pyo3=True)
    assert view["backend"] == NAME
    assert re.search(r"_native_pyo3\.(abi3\.so|pyd|so)$", view["file"]), view["file"]
    if os.environ.get("RICEMATH_NBODY_INSTALLED"):
        # The installed wheel: this interpreter imported the compiled module of site-packages.
        assert nb.BACKEND is sys.modules[NAME]
        assert "site-packages" in Path(str(nb.BACKEND.__file__)).parts


def test_ctypes_fallback() -> None:
    """Without the pyo3 module the ctypes layer is used, with the same names and signatures."""
    ctypes_view, pyo3 = probe(with_pyo3=False), probe(with_pyo3=True)
    assert ctypes_view["backend"] == "pyrmathnbody._functions"
    assert ctypes_view["names"] == pyo3["names"]
    assert ctypes_view["signatures"] == pyo3["signatures"]
    assert ctypes_view["errors"] == pyo3["errors"]
    assert ctypes_view["library_error"] == pyo3["library_error"] == "LibraryNotFoundError"
    assert len(ctypes_view["names"]) > 10


def test_wheel_contents() -> None:
    """The wheel holds the abi3 pyo3 module and the ctypes layer files."""
    path = wheel_file()
    assert re.fullmatch(r"pyrmathnbody-[^-]+-cp311-abi3-[^-]+\.whl", path.name), path.name
    names = zipfile.ZipFile(path).namelist()
    native = [n for n in names if re.fullmatch(r"pyrmathnbody/_native_pyo3\.(abi3\.so|pyd)", n)]
    assert native, names
    for layer in ("__init__.py", "_functions.py", "_native.py", "_errors.py", "py.typed"):
        assert f"pyrmathnbody/{layer}" in names, layer
    assert "pyrmathnbody/_native_pyo3.pyi" in names


def test_workflow_publish_is_trusted_and_tag_gated() -> None:
    """wheels.yml uses maturin; upload runs only in the py-v tag job, no secret."""
    raw = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    # Comments may say what the workflow does not do; only the YAML lines count.
    text = "\n".join(line for line in raw.splitlines() if not line.lstrip().startswith("#"))
    assert text.count("-m maturin build --release --locked --out ../wheelhouse") == 2
    assert "cibuildwheel" not in text
    assert "secrets" not in text
    assert "PYPI_API_TOKEN" not in text
    assert "password:" not in text
    # The upload action appears once, inside the publish job, which runs only on a py-v tag.
    assert len(re.findall(r"pypa/gh-action-pypi-publish@", text)) == 1
    publish = text.split("\n  publish:", 1)[1]
    assert "startsWith(github.ref, 'refs/tags/py-v')" in publish
    assert "pypa/gh-action-pypi-publish@" in publish
    rows = re.findall(r"\{ name: ([\w.-]+), os: ([\w.-]+)", text)
    assert set(rows) == PLATFORMS
    for line in re.findall(r"uses: (\S+)", text):
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", line), line


def test_docs_mention_pyo3() -> None:
    """docs/python.md says that the wheel uses the compiled pyo3 module."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmathnbody._native_pyo3" in text
    assert re.search(r"wheel[^.]*compiled pyo3 module", text)
