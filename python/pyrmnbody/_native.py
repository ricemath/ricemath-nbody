"""Load the C library; function bindings belong to the continuation."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository library could not be loaded."""


def declare(target: object, **attributes: object) -> None:
    """Set attributes such as ctypes `argtypes` and `restype` on a function object."""
    for key, value in attributes.items():
        setattr(target, key, value)


def load() -> ct.CDLL:
    """Load the explicit path, the library of the installed wheel, or the repository build."""
    suffix = ".dylib" if sys.platform == "darwin" else ".dll" if sys.platform == "win32" else ".so"
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_nbody_capi" + suffix
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_NBODY_LIB")
    if configured:
        candidate = Path(configured)
    elif bundled.is_file():
        candidate = bundled
    else:
        candidate = fallback
    try:
        library = ct.CDLL(str(candidate))
    except OSError as exc:
        message = (
            f"RICEMATH_NBODY_LIB={configured!r}; wheel library {bundled}; "
            f"repository library {fallback}: {exc}"
        )
        raise LibraryNotFoundError(message) from exc
    declare(library.rm_nbody_version, argtypes=[], restype=ct.c_char_p)
    return library


LIB = load()
