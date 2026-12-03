"""Pure Python ctypes bindings to the ricemath-nbody C library."""

from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NbodyError as NbodyError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import UnknownError as UnknownError
from ._functions import FUNCTIONS, factory
from ._functions import ClosestApproach as ClosestApproach
from ._functions import ClosestPair as ClosestPair
from ._functions import MergedPair as MergedPair
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = [n for name in FUNCTIONS for n in (name, name + "_f32")]
globals().update({name: factory(name, FUNCTIONS[name.removesuffix("_f32")]) for name in __all__})
__version__ = LIB.rm_nbody_version().decode()
