"""ctypes layer of the hybrid integrators (`capi/include/ricemath_nbody_hybrid.h`).

Body 0 is the central body. `pos`, `vel` and the work arrays `work = (q, v, close)` update in
place: `q` and `v` hold one three-value row per body, `close` one flag per body.
`shells = (levels, substeps, ratio)`. The core crate documentation gives units and valid ranges.
"""

import ctypes as ct
import inspect
from collections.abc import Callable, MutableSequence, Sequence
from typing import Protocol, cast

from ._functions import (
    ErrorDetail,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
    _array,
)
from ._native import LIB, declare

Rows = MutableSequence[Sequence[float]]
Work = tuple[Rows, Rows, MutableSequence[bool]]
Scalar = type[ct.c_double] | type[ct.c_float]


class _Substeps(Protocol):
    """Signature of `c99` and `c99_f32`: the substep count is the last argument."""

    def __call__(
        self,
        mu: Sequence[float],
        pos: Rows,
        vel: Rows,
        r_crit: Sequence[float],
        work: Work,
        dt: float,
        steps: int,
        substeps: int,
        /,
    ) -> None:
        """Advance `steps` steps of `dt`; the body arrays update in place."""


class _Shells(Protocol):
    """Signature of `dll98` and `dll98_f32`: the shells `(levels, substeps, ratio)` are last."""

    def __call__(
        self,
        mu: Sequence[float],
        pos: Rows,
        vel: Rows,
        r_crit: Sequence[float],
        work: Work,
        dt: float,
        steps: int,
        shells: tuple[int, int, float],
        /,
    ) -> None:
        """Advance `steps` steps of `dt`; the body arrays update in place."""
_ERRORS = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}
_NAMES = "mu mu_len pos pos_len vel vel_len r_crit r_crit_len q q_len v v_len close close_len"


def _count(value: object, limit: int, message: str) -> int:
    """Return an int in `0..limit`; ctypes would truncate a larger one without an error."""
    if not isinstance(value, int) or not 0 <= value <= limit:
        raise ValueError(message)
    return value


def _steps(value: object) -> int:
    """Return a 32-bit step count."""
    return _count(value, 0xFFFFFFFF, "steps must be an integer in 0..2**32-1")


def _small(value: object) -> int:
    """Return an 8-bit level or sub-step count."""
    return _count(value, 0xFF, "levels and substeps must be integers in 0..255")


def _bind(name: str, scalar: Scalar, extra: list[tuple[str, type]]) -> Callable[..., None]:
    """Declare one C prototype and return the call over the common arguments."""
    one, three = ct.POINTER(scalar), ct.POINTER(scalar * 3)
    types: list[type] = []
    for pointer in (one, three, three, one, three, three, ct.POINTER(ct.c_uint8)):
        types += [pointer, ct.c_size_t]
    types += [scalar, ct.c_uint32, *(kind for _, kind in extra), ct.POINTER(ErrorDetail)]
    cfunc = getattr(LIB, "rm_nbody_" + name)
    declare(cfunc, argtypes=types, restype=ct.c_int32)
    names = [*_NAMES.split(), "dt", "steps", *(key for key, _ in extra)]

    def run(
        arrays: tuple[Sequence[float], Rows, Rows, Sequence[float]],
        work: Work,
        dt: float,
        steps: int,
        tail: Sequence[float],
    ) -> None:
        """Call the C function with private buffers and write the changed arrays back."""
        mu, pos, vel, r_crit = arrays
        q, v, close = work
        args: list[object] = []
        changed = []
        for value, kind in ((mu, "m"), (pos, "w"), (vel, "w"), (r_crit, "m"), (q, "w"), (v, "w")):
            buffer = _array(value, kind, scalar)
            args += [buffer, len(value)]
            if kind == "w":
                changed.append((value, buffer))
        flags = (ct.c_uint8 * len(close))()
        detail = ErrorDetail()
        status = cfunc(*args, flags, len(close), dt, _steps(steps), *tail, ct.byref(detail))
        for value, buffer in changed:
            value[:] = [list(row) for row in buffer]
        close[:] = [bool(flag) for flag in flags]
        if status:
            raise _ERRORS.get(status & 255, UnknownError)(status, detail, names)

    return run


def _form(name: str, scalar: Scalar) -> Callable[..., None]:
    """Make one method of one precision, with a signature like the functions of `_functions`."""
    nested = "dll98" in name
    extra = [("substeps", ct.c_uint32)]
    if nested:
        extra = [("levels", ct.c_uint8), ("substeps", ct.c_uint8), ("ratio", scalar)]
    run = _bind(name, scalar, extra)
    params = ["mu", "pos", "vel", "r_crit", "work", "dt", "steps"]
    params.append("shells" if nested else "substeps")
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params]
    )

    def call(*args: object, **kwargs: object) -> None:
        """Advance `steps` steps of `dt`; the body arrays update in place."""
        *arrays, work, dt, steps, last = signature.bind(*args, **kwargs).args
        if nested:
            levels, substeps, ratio = last
            tail = [_small(levels), _small(substeps), ratio]
        else:
            tail = [_steps(last)]
        run(arrays, work, dt, steps, tail)

    short = name.removeprefix("hybrid_")
    declare(call, __name__=short, __signature__=signature)
    return call


c99: _Substeps = cast(_Substeps, _form("hybrid_c99", ct.c_double))
c99_f32: _Substeps = cast(_Substeps, _form("hybrid_c99_f32", ct.c_float))
dll98: _Shells = cast(_Shells, _form("hybrid_dll98", ct.c_double))
dll98_f32: _Shells = cast(_Shells, _form("hybrid_dll98_f32", ct.c_float))
