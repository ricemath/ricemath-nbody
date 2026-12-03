"""Pure Python loader for the ricemath-nbody C library."""

from ._functions import FUNCTIONS
from ._functions import InvalidInputError as InvalidInputError
from ._functions import NbodyError as NbodyError
from ._functions import NoValueError as NoValueError
from ._functions import NullPointerError as NullPointerError
from ._functions import PanicError as PanicError
from ._functions import UnknownError as UnknownError
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

globals().update(FUNCTIONS)
__all__ = list(FUNCTIONS)
__version__ = LIB.rm_nbody_version().decode()
