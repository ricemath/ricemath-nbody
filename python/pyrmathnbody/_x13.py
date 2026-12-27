"""ctypes layer of the tree force, the tiled force and the Henon units.

The C header is `capi/include/ricemath_nbody_x13.h`.

`tree_bh86(mu, pos, (softening, theta, nodes), order, acc)`: `nodes` is the number of tree cells
(the core documentation gives the size: `8 n` cells and more for close pairs), `order` is a
writable list of `n` ints, `acc` holds one three-value row per body and is updated in place.
`tiled_nhp07(mu, pos, softening, tile, acc)` updates `acc` in place. The unit functions return
`(length, mass, time)`; `to_henon_hm86` updates `mu`, `pos` and `vel` in place.
"""

import ctypes as ct
from collections.abc import Callable, MutableSequence, Sequence
from functools import partial
from typing import Any, Protocol, cast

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
Scalar = type[ct.c_double] | type[ct.c_float]
_ERRORS = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}


class _Tiled(Protocol):
    """Signature of `tiled_nhp07` (and `_f32`): `acc` is updated in place."""

    def __call__(
        self, mu: Sequence[float], pos: Rows, softening: float, tile: int, acc: Rows, /
    ) -> None:
        """Write the tiled all-pairs accelerations of every body into `acc`."""


class _Tree(Protocol):
    """Signature of `tree_bh86` (and `_f32`): `order` and `acc` are updated in place."""

    def __call__(
        self,
        mu: Sequence[float],
        pos: Rows,
        params: tuple[float, float, int],
        order: MutableSequence[int],
        acc: Rows,
        /,
    ) -> None:
        """Write the Barnes-Hut accelerations into `acc`."""


class _HenonUnits(Protocol):
    """Signature of `henon_units_hm86` (and `_f32`): returns `(length, mass, time)`."""

    def __call__(
        self, total_mass: float, virial_radius: float, g: float, /
    ) -> tuple[float, float, float]:
        """Return the Henon units of a system."""


class _ToHenon(Protocol):
    """Signature of `to_henon_hm86` (and `_f32`): `mu`, `pos` and `vel` are updated in place."""

    def __call__(
        self, mu: MutableSequence[float], pos: Rows, vel: Rows, /
    ) -> tuple[float, float, float]:
        """Convert the system to Henon units and return the units."""


class _Convert(Protocol):
    """Signature of `to_physical` and `from_physical` (`_f32` too): `pos` and `vel` update in place."""

    def __call__(self, units: Sequence[float], pos: Rows, vel: Rows, /) -> None:
        """Convert `pos` and `vel` in place with `units = (length, mass, time)`."""


def _size(value: object, name: str) -> int:
    """Return a count that fits `size_t`; ctypes would truncate a larger one silently."""
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value < 2**64:
        msg = name + " must be an integer in 0..2**64-1"
        raise ValueError(msg)
    return value


def _fail(status: int, detail: ErrorDetail, names: Sequence[str]) -> None:
    """Raise the error class of a C status."""
    raise _ERRORS.get(status & 255, UnknownError)(status, detail, names)


def _write_back(changed: list[tuple[Rows, ct.Array]]) -> None:
    """Copy the private buffers into the caller rows."""
    for value, buffer in changed:
        value[:] = [list(row) for row in buffer]


def _declare(name: str, types: list[type]) -> Callable[..., int]:
    """Declare one C prototype."""
    cfunc = getattr(LIB, "rm_nbody_" + name)
    declare(cfunc, argtypes=[*types, ct.POINTER(ErrorDetail)], restype=ct.c_int32)
    return cfunc


def _tiled(cfunc: Callable[..., int], scalar: Scalar, *args: object) -> None:
    """Write the tiled all-pairs accelerations of every body into `acc` (`tiled_nhp07`)."""
    mu, pos, softening, tile, acc = cast("tuple[Sequence[float], Rows, float, int, Rows]", args)
    names = ["mu", "mu_len", "pos", "pos_len", "softening", "tile", "acc", "acc_len"]
    mu_b, pos_b, acc_b = _array(mu, "m", scalar), _array(pos, "v", scalar), _array(acc, "w", scalar)
    detail = ErrorDetail()
    status = cfunc(
        mu_b, len(mu), pos_b, len(pos), softening, _size(tile, "tile"),
        acc_b, len(acc), ct.byref(detail),
    )  # fmt: skip
    _write_back([(acc, acc_b)])
    if status:
        _fail(status, detail, names)


def _tree(
    cfunc: Callable[..., int], scalar: Scalar, sizes: tuple[Callable[..., int], ...], *args: object
) -> None:
    """Write the Barnes-Hut accelerations into `acc`; `order` and the cells are work."""
    names = "mu mu_len pos pos_len softening theta nodes nodes_len order order_len acc acc_len"
    node_size, node_align = sizes
    mu, pos, params, order, acc = cast(
        "tuple[Sequence[float], Rows, tuple[float, float, int], MutableSequence[int], Rows]", args
    )
    softening, theta, nodes = params
    count = _size(nodes, "nodes")
    width, align = node_size(), node_align()
    raw = ct.create_string_buffer(count * width + align)
    start = -ct.addressof(raw) % align
    mu_b, pos_b, acc_b = _array(mu, "m", scalar), _array(pos, "v", scalar), _array(acc, "w", scalar)
    order_b = (ct.c_size_t * len(order))(*order)
    detail = ErrorDetail()
    status = cfunc(
        mu_b, len(mu), pos_b, len(pos), softening, theta,
        ct.c_void_p(ct.addressof(raw) + start), count,
        order_b, len(order), acc_b, len(acc), ct.byref(detail),
    )  # fmt: skip
    order[:] = list(order_b)
    _write_back([(acc, acc_b)])
    if status:
        _fail(status, detail, names.split())


def _henon(cfunc: Callable[..., int], scalar: Scalar, *args: object) -> tuple[float, float, float]:
    """Run one Henon-unit C function: `henon_units_hm86` or `to_henon_hm86`."""
    out, detail = (scalar * 3)(), ErrorDetail()
    if isinstance(args[0], (int, float)):
        status = cfunc(*args, out, ct.byref(detail))
        names = ["total_mass", "virial_radius", "g", "out"]
    else:
        mu, pos, vel = cast("tuple[MutableSequence[float], Rows, Rows]", args)
        mu_b, pos_b = _array(mu, "m", scalar), _array(pos, "w", scalar)
        vel_b = _array(vel, "w", scalar)
        status = cfunc(mu_b, len(mu), pos_b, len(pos), vel_b, len(vel), out, ct.byref(detail))
        mu[:] = list(mu_b)
        _write_back([(pos, pos_b), (vel, vel_b)])
        names = ["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"]
    if status:
        _fail(status, detail, names)
    return cast("tuple[float, float, float]", tuple(out))


def _convert(
    cfunc: Callable[..., int], scalar: Scalar, units: Sequence[float], *rows: object
) -> None:
    """Convert `pos` and `vel` in place with `units = (length, mass, time)`."""
    pos, vel = cast("tuple[Rows, Rows]", rows)
    length, mass, time = units
    pos_b, vel_b = _array(pos, "w", scalar), _array(vel, "w", scalar)
    detail = ErrorDetail()
    status = cfunc(length, mass, time, pos_b, len(pos), vel_b, len(vel), ct.byref(detail))
    _write_back([(pos, pos_b), (vel, vel_b)])
    if status:
        _fail(status, detail, ["length", "mass", "time", "pos", "pos_len", "vel", "vel_len"])


def _bind(suffix: str, scalar: Scalar) -> dict[str, Callable[..., Any]]:
    """Declare the C functions of one precision and return the public functions."""
    one, three, size = ct.POINTER(scalar), ct.POINTER(scalar * 3), ct.c_size_t
    rows = [three, size, three, size]
    sizes = []
    for kind in ("size", "align"):
        fn = getattr(LIB, f"rm_nbody_tree_node_{kind}{suffix}")
        declare(fn, argtypes=[], restype=size)
        sizes.append(fn)
    tiled = _declare(
        "accelerations_tiled_nhp07" + suffix, [one, size, three, size, scalar, size, three, size]
    )
    tree = _declare(
        "accelerations_tree_bh86" + suffix,
        [
            *[one, size, three, size, scalar, scalar, ct.c_void_p, size],
            *[ct.POINTER(size), size, three, size],
        ],
    )  # fmt: skip
    return {
        "tiled_nhp07": partial(_tiled, tiled, scalar),
        "tree_bh86": partial(_tree, tree, scalar, tuple(sizes)),
        "henon_units_hm86": partial(
            _henon, _declare("henon_units_hm86" + suffix, [scalar, scalar, scalar, one]), scalar
        ),
        "to_henon_hm86": partial(
            _henon, _declare("to_henon_hm86" + suffix, [one, size, *rows, one]), scalar
        ),
        **{
            n: partial(_convert, _declare(n + suffix, [scalar, scalar, scalar, *rows]), scalar)
            for n in ("to_physical", "from_physical")
        },
    }


_F64, _F32 = _bind("", ct.c_double), _bind("_f32", ct.c_float)
tiled_nhp07: _Tiled = _F64["tiled_nhp07"]
tiled_nhp07_f32: _Tiled = _F32["tiled_nhp07"]
tree_bh86: _Tree = _F64["tree_bh86"]
tree_bh86_f32: _Tree = _F32["tree_bh86"]
henon_units_hm86: _HenonUnits = _F64["henon_units_hm86"]
henon_units_hm86_f32: _HenonUnits = _F32["henon_units_hm86"]
to_henon_hm86: _ToHenon = _F64["to_henon_hm86"]
to_henon_hm86_f32: _ToHenon = _F32["to_henon_hm86"]
to_physical: _Convert = _F64["to_physical"]
to_physical_f32: _Convert = _F32["to_physical"]
from_physical: _Convert = _F64["from_physical"]
from_physical_f32: _Convert = _F32["from_physical"]
