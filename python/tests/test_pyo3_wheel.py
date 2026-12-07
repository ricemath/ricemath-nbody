"""The maturin wheel, the import switch of pyrmnbody, the wheel workflow and the docs.

The gate builds the wheel and names it in RICEMATH_NBODY_WHEEL. In the source tree the
cdylib of RICEMATH_NBODY_PYO3 stands in for the module of the wheel.
"""

import json
import os
import re
import subprocess
import sys
import zipfile
from pathlib import Path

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

# Prints the layer in use, its public names, signatures and error class trees as JSON.
# argv[1]: "block" hides the pyo3 module, "load" loads it from a cdylib path in argv[2],
# "plain" imports the package as it is.
PROBE = """
import importlib.abc, importlib.util, inspect, json, sys
mode = sys.argv[1]
if mode == "block":
    class Block(importlib.abc.MetaPathFinder):
        def find_spec(self, name, path=None, target=None):
            if name == "pyrmnbody._native_pyo3":
                raise ImportError(name)
    sys.meta_path.insert(0, Block())
elif mode == "load":
    spec = importlib.util.spec_from_file_location("pyrmnbody._native_pyo3", sys.argv[2])
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
import pyrmnbody as nb
errors = %r
print(json.dumps({
    "backend": nb._backend.__name__,
    "file": getattr(nb._backend, "__file__", ""),
    "names": sorted(nb.__all__),
    "signatures": {n: str(inspect.signature(getattr(nb, n))) for n in nb.__all__},
    "errors": {e: [c.__name__ for c in getattr(nb, e).__mro__] for e in errors},
    "library_error": nb.LibraryNotFoundError.__name__,
}))
""" % (ERRORS,)


def probe(mode: str) -> dict:
    """Run PROBE in a new interpreter with the environment of this test run."""
    args = [sys.executable, "-c", PROBE, mode]
    if mode == "load":
        args.append(os.environ["RICEMATH_NBODY_PYO3"])
    done = subprocess.run(args, capture_output=True, text=True, timeout=50, check=False)
    assert done.returncode == 0, done.stderr
    return json.loads(done.stdout)


def pyo3_view() -> dict:
    """The view of the package over the pyo3 module: the installed one, else the cdylib."""
    return probe("plain" if nb._backend.__name__ == NAME else "load")


def wheel_file() -> Path:
    """Return the wheel of the gate; fail, never skip, when RICEMATH_NBODY_WHEEL is unset."""
    value = os.environ.get("RICEMATH_NBODY_WHEEL")
    if not value or not Path(value).is_file():
        pytest.fail(f"RICEMATH_NBODY_WHEEL={value!r} does not name the built wheel")
    return Path(value)


def test_native_module_in_use() -> None:
    """With the pyo3 module present, `import pyrmnbody` uses it as the compiled module."""
    view = pyo3_view()
    assert view["backend"] == NAME
    assert re.search(r"_native_pyo3\.(abi3\.so|pyd|so)$", view["file"]), view["file"]
    if os.environ.get("RICEMATH_NBODY_INSTALLED"):
        # The installed wheel: this interpreter imported the compiled module of site-packages.
        assert nb._backend is sys.modules[NAME]
        assert "site-packages" in Path(nb._backend.__file__).parts


def test_ctypes_fallback() -> None:
    """Without the pyo3 module the ctypes layer is used, with the same names and signatures."""
    ctypes_view, pyo3 = probe("block"), pyo3_view()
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
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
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
