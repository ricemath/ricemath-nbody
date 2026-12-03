"""Per-call C status and detail translated to Python exceptions."""

from enum import IntEnum

from ._native import LIB, ErrorDetail


class ErrorKind(IntEnum):
    """Stable C status kinds."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class NbodyError(Exception):
    """C failure with field, position and optional numeric context."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status = status
        self.kind = ErrorKind(status & 255)
        self.kind_name = LIB.rm_nbody_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(NbodyError, ValueError):
    """An input is invalid."""


class NoValueError(NbodyError, ArithmeticError):
    """The numerical calculation has no value."""


class NullPointerError(NbodyError, ValueError):
    """A required C pointer is null."""


class PanicError(NbodyError, ArithmeticError):
    """The C boundary caught a panic."""


class UnknownError(NbodyError):
    """A C error variant is unknown."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the matching exception for a nonzero C status."""
    if code:
        classes = (InvalidInputError, NoValueError, NullPointerError, PanicError, UnknownError)
        raise classes[(code & 255) - 1](code, detail)
