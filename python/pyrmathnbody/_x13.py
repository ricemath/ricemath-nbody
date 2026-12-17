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
from typing import Any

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


def _tiled(scalar: Scalar, suffix: str) -> Callable[..., None]:
    """Make `tiled_nhp07` of one precision."""
    one, three = ct.POINTER(scalar), ct.POINTER(scalar * 3)
    names = ["mu", "mu_len", "pos", "pos_len", "softening", "tile", "acc", "acc_len"]
    cfunc = _declare(
        "accelerations_tiled_nhp07" + suffix,
        [one, ct.c_size_t, three, ct.c_size_t, scalar, ct.c_size_t, three, ct.c_size_t],
    )

    def tiled(
        mu: Sequence[float], pos: Sequence, softening: float, tile: int, acc: Rows
    ) -> None:
        """Write the tiled all-pairs accelerations of every body into `acc`."""
        mu_b, pos_b = _array(mu, "m", scalar), _array(pos, "v", scalar)
        acc_b = _array(acc, "w", scalar)
        detail = ErrorDetail()
        status = cfunc(
            mu_b, len(mu), pos_b, len(pos), softening, _size(tile, "tile"),
            acc_b, len(acc), ct.byref(detail),
        )  # fmt: skip
        _write_back([(acc, acc_b)])
        if status:
            _fail(status, detail, names)

    return tiled


def _tree(scalar: Scalar, suffix: str) -> Callable[..., None]:
    """Make `tree_bh86` of one precision."""
    one, three = ct.POINTER(scalar), ct.POINTER(scalar * 3)
    names = "mu mu_len pos pos_len softening theta nodes nodes_len order order_len acc acc_len"
    cfunc = _declare(
        "accelerations_tree_bh86" + suffix,
        [one, ct.c_size_t, three, ct.c_size_t, scalar, scalar, ct.c_void_p, ct.c_size_t,
         ct.POINTER(ct.c_size_t), ct.c_size_t, three, ct.c_size_t],
    )  # fmt: skip
    node_size = getattr(LIB, "rm_nbody_tree_node_size" + suffix)
    node_align = getattr(LIB, "rm_nbody_tree_node_align" + suffix)
    for fn in (node_size, node_align):
        declare(fn, argtypes=[], restype=ct.c_size_t)

    def tree(
        mu: Sequence[float], pos: Sequence,
        params: tuple[float, float, int], order: MutableSequence[int], acc: Rows,
    ) -> None:  # fmt: skip
        """Write the Barnes-Hut accelerations into `acc`; `order` and the cells are work."""
        softening, theta, nodes = params
        count = _size(nodes, "nodes")
        width, align = node_size(), node_align()
        raw = ct.create_string_buffer(count * width + align)
        start = -ct.addressof(raw) % align
        mu_b, pos_b = _array(mu, "m", scalar), _array(pos, "v", scalar)
        acc_b = _array(acc, "w", scalar)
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

    return tree


def _units(suffix: str, scalar: Scalar) -> dict[str, Callable[..., Any]]:
    """Make the unit functions of one precision."""
    one, three = ct.POINTER(scalar), ct.POINTER(scalar * 3)
    henon_c = _declare("henon_units_hm86" + suffix, [scalar, scalar, scalar, one])
    to_c = _declare(
        "to_henon_hm86" + suffix,
        [one, ct.c_size_t, three, ct.c_size_t, three, ct.c_size_t, one],
    )
    phys = {
        n: _declare(
            n + suffix, [scalar, scalar, scalar, three, ct.c_size_t, three, ct.c_size_t]
        )
        for n in ("to_physical", "from_physical")
    }

    def henon_units(
        total_mass: float, virial_radius: float, g: float
    ) -> tuple[float, ...]:
        """Return `(length, mass, time)` of the Henon system for the given `G`."""
        out, detail = (scalar * 3)(), ErrorDetail()
        status = henon_c(total_mass, virial_radius, g, out, ct.byref(detail))
        if status:
            _fail(status, detail, ["total_mass", "virial_radius", "g", "out"])
        return tuple(out)

    def to_henon(mu: MutableSequence[float], pos: Rows, vel: Rows) -> tuple[float, ...]:
        """Shift to the center-of-mass frame and scale; return `(length, mass, time)`."""
        mu_b, pos_b = _array(mu, "m", scalar), _array(pos, "w", scalar)
        vel_b = _array(vel, "w", scalar)
        out, detail = (scalar * 3)(), ErrorDetail()
        status = to_c(
            mu_b, len(mu), pos_b, len(pos), vel_b, len(vel), out, ct.byref(detail)
        )
        mu[:] = list(mu_b)
        _write_back([(pos, pos_b), (vel, vel_b)])
        if status:
            _fail(
                status,
                detail,
                ["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"],
            )
        return tuple(out)

    def convert(cfunc: Callable[..., int]) -> Callable[..., None]:
        """Make a `(units, pos, vel)` conversion with `units = (length, mass, time)`."""

        def call(units: Sequence[float], pos: Rows, vel: Rows) -> None:
            """Convert `pos` and `vel` in place."""
            length, mass, time = units
            pos_b, vel_b = _array(pos, "w", scalar), _array(vel, "w", scalar)
            detail = ErrorDetail()
            status = cfunc(
                length, mass, time, pos_b, len(pos), vel_b, len(vel), ct.byref(detail)
            )
            _write_back([(pos, pos_b), (vel, vel_b)])
            if status:
                _fail(
                    status,
                    detail,
                    ["length", "mass", "time", "pos", "pos_len", "vel", "vel_len"],
                )

        return call

    return {
        "henon_units_hm86": henon_units,
        "to_henon_hm86": to_henon,
        "to_physical": convert(phys["to_physical"]),
        "from_physical": convert(phys["from_physical"]),
    }


tiled_nhp07 = _tiled(ct.c_double, "")
tiled_nhp07_f32 = _tiled(ct.c_float, "_f32")
tree_bh86 = _tree(ct.c_double, "")
tree_bh86_f32 = _tree(ct.c_float, "_f32")
_F64, _F32 = _units("", ct.c_double), _units("_f32", ct.c_float)
henon_units_hm86 = _F64["henon_units_hm86"]
henon_units_hm86_f32 = _F32["henon_units_hm86"]
to_henon_hm86 = _F64["to_henon_hm86"]
to_henon_hm86_f32 = _F32["to_henon_hm86"]
to_physical = _F64["to_physical"]
to_physical_f32 = _F32["to_physical"]
from_physical = _F64["from_physical"]
from_physical_f32 = _F32["from_physical"]
