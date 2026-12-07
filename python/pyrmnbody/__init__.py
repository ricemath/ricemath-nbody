"""Gravitational N-body functions of ricemath-nbody.

The compiled pyo3 module `pyrmnbody._native_pyo3` is used when it is present (the wheel holds
it). Otherwise the ctypes layer over the C library is used. Both give the same public names,
signatures and error classes; `BACKEND` is the layer in use.
"""

from types import ModuleType

from ._errors import LibraryNotFoundError as LibraryNotFoundError

try:
    from . import _native_pyo3
except ImportError:
    _native_pyo3 = None

_HELPERS = frozenset({"status_class", "raise_rust_error"})
BACKEND: ModuleType

if _native_pyo3 is not None:
    from importlib import metadata as _metadata

    from ._native_pyo3 import InvalidInputError as InvalidInputError
    from ._native_pyo3 import NbodyError as NbodyError
    from ._native_pyo3 import NoValueError as NoValueError
    from ._native_pyo3 import NullPointerError as NullPointerError
    from ._native_pyo3 import PanicError as PanicError
    from ._native_pyo3 import UnknownError as UnknownError

    BACKEND = _native_pyo3
    FUNCTIONS = {
        name: getattr(_native_pyo3, name)
        for name in sorted(dir(_native_pyo3))
        if not name.startswith("_")
        and name not in _HELPERS
        and callable(getattr(_native_pyo3, name))
        and not isinstance(getattr(_native_pyo3, name), type)
    }
    LIB = None
    try:
        __version__ = _metadata.version("pyrmnbody")
    except _metadata.PackageNotFoundError:
        __version__ = "0.0.0+unknown"
else:
    from . import _functions
    from ._functions import FUNCTIONS
    from ._functions import InvalidInputError as InvalidInputError
    from ._functions import NbodyError as NbodyError
    from ._functions import NoValueError as NoValueError
    from ._functions import NullPointerError as NullPointerError
    from ._functions import PanicError as PanicError
    from ._functions import UnknownError as UnknownError
    from ._native import LIB

    BACKEND = _functions

    __version__ = LIB.rm_nbody_version().decode()

globals().update(FUNCTIONS, __all__=list(FUNCTIONS))
