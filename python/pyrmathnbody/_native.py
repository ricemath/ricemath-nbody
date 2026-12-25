"""Load the C library; function bindings belong to the continuation."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._errors import LibraryNotFoundError


def declare(target: object, **attributes: object) -> None:
    """Set attributes such as ctypes `argtypes` and `restype` on a function object."""
    for key, value in attributes.items():
        setattr(target, key, value)


def _module_file() -> str | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return spec.origin if spec is not None else None


def load() -> ct.CDLL:
    """Load the explicit path, the wheel library, the repository build, or the pyo3 module file."""
    suffix = ".dylib" if sys.platform == "darwin" else ".dll" if sys.platform == "win32" else ".so"
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_nbody_capi" + suffix
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_NBODY_LIB")
    module = _module_file()
    if configured:
        chosen = configured
    elif bundled.is_file():
        chosen = str(bundled)
    elif fallback.is_file() or module is None:
        chosen = str(fallback)
    else:
        chosen = module
    try:
        library = ct.CDLL(chosen)
    except OSError as exc:
        message = f"RICEMATH_NBODY_LIB={configured!r}; wheel library {bundled}; "
        message += f"repository library {fallback}; pyo3 module file {module}: {exc}"
        raise LibraryNotFoundError(message) from exc
    declare(library.rm_nbody_version, argtypes=[], restype=ct.c_char_p)
    return library


LIB = load()
