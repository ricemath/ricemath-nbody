"""Errors that exist before a native layer is chosen (no import of the C library)."""


class LibraryNotFoundError(OSError):
    """The configured or repository library could not be loaded."""
