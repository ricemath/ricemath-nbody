"""Shared checked input conversion for generated number-form bindings."""

import functools
import inspect
import math
import sys
from collections.abc import Callable, Iterable, Iterator, Sequence
from fractions import Fraction
from typing import Any, SupportsFloat, TypeGuard, cast


def _sequence(value: object) -> bool:
    """Recognize lists, buffers and already imported numpy arrays."""
    numpy = sys.modules.get("numpy")
    return (isinstance(value, Sequence) and not isinstance(value, str | bytes | bytearray)) or (
        numpy is not None and isinstance(value, numpy.ndarray) and getattr(value, "ndim", 0) > 0
    )


def _leaves(value: object) -> Iterator[Any]:
    """Walk numeric sequences without treating byte buffers as nested sequences."""
    if _sequence(value):
        items: Any = value
        for item in items:
            yield from _leaves(item)
    else:
        yield value


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize numpy scalars only when numpy has already been imported."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _real(value: object, *, narrow: bool) -> object:
    """Reject booleans and lossy integers before any native conversion."""
    if isinstance(value, bool):
        msg = "bool is not a real argument"
        raise TypeError(msg)
    if isinstance(value, int | Fraction):
        rounded = float(value)
        if (isinstance(value, int) or value.denominator == 1) and rounded != value:
            msg = "integer must be exactly representable as a float"
            raise ValueError(msg)
        value = rounded
    if _is_float32(value):
        value = float(value)
    if (
        narrow
        and isinstance(value, float)
        and math.isfinite(value)
        and abs(value) > float.fromhex("0x1.fffffep+127")
    ):
        msg = "real argument is above the range of f32"
        raise ValueError(msg)
    return value


def _convert(value: object, *, narrow: bool) -> object:
    """Convert only Python containers; plain buffers keep their current layout."""
    if _sequence(value):
        items: Any = value
        return [_convert(item, narrow=narrow) for item in items]
    return _real(value, narrow=narrow)


def _parts(value: object, kind: str) -> object:
    """Exclude Boolean hybrid flags and integer shell controls from real inputs."""
    parts: Any = value
    if kind in {"work", "tree"}:
        return parts[:2]
    if kind == "shells":
        return parts[2:]
    return value


def _convert_field(value: object, kind: str, *, narrow: bool) -> object:
    """Preserve the packed shape of hybrid work and shell arguments."""
    parts: Any = value
    if kind == "work":
        return (*cast("Iterable[object]", _convert(parts[:2], narrow=narrow)), parts[2])
    if kind == "shells":
        return (*parts[:2], _real(parts[2], narrow=narrow))
    if kind == "tree":
        return (*cast("Iterable[object]", _convert(parts[:2], narrow=narrow)), parts[2])
    return _convert(value, narrow=narrow)


def _copyback(original: object, converted: object) -> None:
    """Write nested work tuples through their mutable component arrays."""
    target: Any = original
    values: Any = converted
    if isinstance(original, tuple):
        for old, new in zip(target, values, strict=True):
            _copyback(old, new)
    else:
        target[:] = values


def _wrap(
    plain: Callable[..., Any],
    single: Callable[..., Any],
    fields: tuple[tuple[str, str], ...],
    *,
    ratio: bool,
    force_f32: bool = False,
) -> Callable[..., Any]:
    """Preserve the signature, output buffers, errors and plain floating-point path."""
    signature = inspect.signature(plain)
    if all(p.kind == inspect.Parameter.VAR_POSITIONAL for p in signature.parameters.values()):
        signature = inspect.Signature(
            [inspect.Parameter(name, inspect.Parameter.POSITIONAL_ONLY) for name, _ in fields]
        )

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        real_fields = [
            (key, kind) for key, kind in fields if key in bound.arguments and kind != "i"
        ]
        leaves = [
            x for key, kind in real_fields for x in _leaves(_parts(bound.arguments[key], kind))
        ]
        narrow = force_f32 or (bool(leaves) and all(_is_float32(x) for x in leaves))
        # Validate every leaf, including booleans nested in an output/work container.
        for x in leaves:
            _real(x, narrow=narrow)
        has_ratio = any(isinstance(x, Fraction) for x in leaves)
        if has_ratio and not ratio:
            msg = "this function has no ratio form in the number-form catalogue"
            raise TypeError(msg)
        changed = []
        for key, kind in real_fields:
            original = bound.arguments[key]
            needs = any(
                isinstance(x, int | Fraction) or _is_float32(x)
                for x in _leaves(_parts(original, kind))
            )
            if needs:
                bound.arguments[key] = _convert_field(original, kind, narrow=narrow)
                if kind in {"w", "work"}:
                    changed.append((original, key))
        try:
            return (single if narrow else plain)(*bound.args, **bound.kwargs)
        finally:
            for original, key in changed:
                _copyback(original, bound.arguments[key])

    return call


def _install(
    functions: dict[str, Callable[..., Any]], forms: dict[str, tuple[str, bool, bool]]
) -> dict[str, Callable[..., Any]]:
    """Generate type-dispatch functions over the chosen backend from catalogue shapes."""
    result = functions.copy()
    for name, (shape, f32, ratio) in forms.items():
        fields = tuple((name, kind) for name, kind in (field.split(":") for field in shape.split()))
        plain = functions[name]
        single = functions[name + "_f32"] if f32 else plain
        result[name] = _wrap(plain, single, fields, ratio=ratio)
        if f32:
            result[name + "_f32"] = _wrap(single, single, fields, ratio=ratio, force_f32=True)
    return result
