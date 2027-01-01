"""Gravitational N-body functions of ricemath-nbody.

The compiled pyo3 module `pyrmathnbody._native_pyo3` is used when it is present (the wheel holds
it). Otherwise the ctypes layer over the C library is used. Both give the same public names,
signatures and error classes; `BACKEND` is the layer in use.
"""

from importlib import import_module
from types import ModuleType

from ._errors import LibraryNotFoundError as LibraryNotFoundError

_native_pyo3: ModuleType | None
try:
    # Imported by name: the compiled module exists only in the wheel, not in the source tree.
    _native_pyo3 = import_module("._native_pyo3", __name__)
except ImportError:
    _native_pyo3 = None

_HELPERS = frozenset({"status_class", "raise_rust_error"})
BACKEND: ModuleType

if _native_pyo3 is not None:
    from importlib import metadata as _metadata

    InvalidInputError = _native_pyo3.InvalidInputError
    NbodyError = _native_pyo3.NbodyError
    NoValueError = _native_pyo3.NoValueError
    NullPointerError = _native_pyo3.NullPointerError
    PanicError = _native_pyo3.PanicError
    UnknownError = _native_pyo3.UnknownError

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
        __version__ = _metadata.version("pyrmathnbody")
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

_number_forms = import_module("._number_forms", __name__)
_number_dispatch = import_module("._number_dispatch", __name__)
FUNCTIONS = _number_dispatch._install(FUNCTIONS, _number_forms.FORMS)

_uncertain = import_module("._uncertain", __name__)
NearLimitWarning = _uncertain.NearLimitWarning

for _name in _uncertain.SCOPE:
    if _name in FUNCTIONS:
        FUNCTIONS[_name] = _uncertain.wrap(_name, FUNCTIONS[_name])

globals().update(FUNCTIONS, __all__=list(FUNCTIONS))
