"""Pure Python loader for the ricemath-nbody C library."""

from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__: list[str] = []
__version__ = LIB.rm_nbody_version().decode()
