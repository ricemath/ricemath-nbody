"""Typed C prototypes and Python function factory for all fixture functions.

Body arrays are sequences of three-value sequences. Mutable arrays must support
slice assignment. Scalar and fixed-vector results are returned; system outputs
and work arrays are updated in place, including the state retained after errors.
"""

import ctypes as ct
import inspect
from collections.abc import Callable, Sequence

from ._native import LIB, declare


class ErrorDetail(ct.Structure):
    """Caller-owned C error record; never shared between calls."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


class NbodyError(Exception):
    """C failure with the status, argument name, position and per-call detail."""

    status: int
    detail: ErrorDetail
    position: int | None
    name: str
    reason: str

    def __init__(self, status: int, detail: ErrorDetail, names: list[str]) -> None:
        """Decode the C argument position without losing the original record."""
        self.status, self.detail = status, detail
        self.position = (status >> 8) - 1 if status >> 8 else None
        self.name = names[self.position] if self.position is not None else ""
        self.reason = detail.reason.decode()
        super().__init__(f"{self.name}: {self.reason} (status {status})")


class InvalidInputError(NbodyError, ValueError):
    """The C library rejected an input."""


class NoValueError(NbodyError):
    """Valid inputs have no representable result."""


class NullPointerError(NbodyError):
    """A C pointer was null."""


class PanicError(NbodyError):
    """The C boundary caught an internal panic."""


class UnknownError(NbodyError):
    """The C library returned an unknown failure kind."""


# m: masses, v: read-only body vectors, w: mutable body vectors, x: fixed vector,
# s: scalar, i: step count; the result count is zero for in-place operations.
SHAPES = {
    "accelerations": ("mu:m pos:v softening:s acc:w", 0),
    "energy": ("mu:m pos:v vel:v softening:s", 1),
    "closest_pair": ("pos:v", 3),
    "linear_closest_approach": ("r1:x v1:x r2:x v2:x dt:s", 2),
    "kick": ("vel:w acc:v h:s", 0),
    "drift": ("pos:w vel:v h:s", 0),
    "add": ("a:x b:x", 3),
    "sub": ("a:x b:x", 3),
    "scale": ("s:s a:x", 3),
    "dot": ("a:x b:x", 1),
    "cross": ("a:x b:x", 3),
    "norm": ("a:x", 1),
    "linear_collision_time": ("r1:x v1:x r2:x v2:x radius_sum:s dt:s", 1),
    "merge_pair": ("mu1:s r1:x v1:x mu2:s r2:x v2:x", 7),
    "changeover_weight": ("r:s r_crit:s", 1),
    "changeover_weight_derivative": ("r:s r_crit:s", 1),
    "mutual_hill_radius": ("a1:s a2:s mu1:s mu2:s mu_central:s", 1),
    "suzuki4": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "suzuki6": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "yoshida4": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "triple_jump6": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "yoshida6": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "triple_jump8": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "momentum": ("mu:m vel:v", 3),
    "angular_momentum": ("mu:m pos:v vel:v", 3),
    "center_of_mass": ("mu:m pos:v vel:v", 6),
    "to_center_of_mass_frame": ("mu:m pos:w vel:w", 0),
    "moment_of_inertia": ("mu:m pos:v", 1),
    "moment_of_inertia_rate": ("mu:m pos:v vel:v", 1),
    "inertia_tensor": ("mu:m pos:v", 9),
    "to_jacobi": ("mu:m pos:v vel:v out_pos:w out_vel:w", 0),
    "from_jacobi": ("mu:m pos:v vel:v out_pos:w out_vel:w", 0),
    "kepler_drift": ("gm:s pos:x vel:x dt:s", 6),
    "wisdom_holman": ("mu:m pos:w vel:w acc:w jpos:w jvel:w dt:s steps:i", 0),
    "leapfrog_kdk": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "leapfrog_dkd": ("mu:m pos:w vel:w acc:w softening:s dt:s steps:i", 0),
    "leapfrog_kdk_compensated": (
        "mu:m pos:w vel:w acc:w pos_c:w vel_c:w softening:s dt:s steps:i",
        0,
    ),
    "min_free_fall_time": ("mu:m pos:v", 1),
    "min_crossing_time": ("pos:v vel:v", 1),
    "hill_radius": ("a:s e:s mu_body:s mu_central:s", 1),
    "virial_ratio": ("mu:m pos:v vel:v softening:s", 1),
    "pair_semi_major_axis": ("mu_pair:s dr:x dv:x", 1),
    "pair_eccentricity": ("mu_pair:s dr:x dv:x", 1),
    "min_pair_period": ("mu:m pos:v vel:v", 1),
}
PROTOTYPES = {}


def _array(value: Sequence, kind: str, scalar: type[ct.c_double] | type[ct.c_float]) -> ct.Array:
    """Copy a sequence into a correctly shaped ctypes buffer."""
    if kind == "m":
        return (scalar * len(value))(*value)
    vector = scalar * 3
    if kind == "x":
        if len(value) != 3:
            msg = "a fixed vector must contain exactly three values"
            raise ValueError(msg)
        return vector(*value)
    if any(len(row) != 3 for row in value):
        msg = "each body vector must contain exactly three values"
        raise ValueError(msg)
    return (vector * len(value))(*(vector(*row) for row in value))


def _arguments(
    fields: list[tuple[str, str]], values: dict, scalar: type[ct.c_double] | type[ct.c_float]
) -> tuple:
    """Marshal inputs, retaining each writable buffer for error-path copyback."""
    args, changed = [], []
    for name, kind in fields:
        value = values[name]
        if kind in {"s", "i"}:
            if kind == "i" and (not isinstance(value, int) or not 0 <= value <= 0xFFFFFFFF):
                msg = "steps must be an integer in 0..2**32-1"
                raise ValueError(msg)
            args.append(value)
            continue
        buffer = _array(value, kind, scalar)
        args.append(buffer)
        if kind != "x":
            args.append(len(value))
        if kind == "w":
            changed.append((value, buffer))
    return args, changed


def _prototype(
    name: str, fields: list, count: int, scalar: type[ct.c_double] | type[ct.c_float]
) -> tuple:
    """Build the flat ABI argument types and C argument names."""
    types, names = [], []
    for key, kind in fields:
        types.append(
            scalar
            if kind == "s"
            else ct.c_uint32
            if kind == "i"
            else ct.POINTER(scalar)
            if kind == "m"
            else ct.POINTER(scalar * 3)
        )
        names.append(key)
        if kind in {"m", "v", "w"}:
            types.append(ct.c_size_t)
            names.append(key + "_len")
    base = name.removesuffix("_f32")
    if base == "closest_pair":
        types.extend([ct.POINTER(ct.c_size_t)] * 2 + [ct.POINTER(scalar)])
    elif base == "linear_collision_time":
        types.extend([ct.POINTER(ct.c_size_t), ct.POINTER(scalar)])
    elif base == "linear_closest_approach":
        types.append(ct.POINTER(scalar * 2))
    elif count:
        types.extend(
            [ct.POINTER(scalar * 3)] * 2
            if base == "center_of_mass"
            else [ct.POINTER(scalar * 3)]
            if count == 3
            else [ct.POINTER(scalar)]
        )
    return types, names


def _result(
    base: str, count: int, out: ct.Array, first: ct.c_size_t, second: ct.c_size_t
) -> object:
    """Return scalars, vectors or matrices using the core result shape."""
    if base == "closest_pair":
        return first.value, second.value, out[0]
    if base == "linear_collision_time":
        return out[0] if first.value else None
    if base == "merge_pair":
        return out[0], out[1:4], out[4:7]
    if count == 1:
        return out[0]
    if count in {2, 3}:
        return list(out)
    return [out[i : i + 3] for i in range(0, count, 3)] if count else None


def _outputs(base: str, count: int, scalar: type[ct.c_double] | type[ct.c_float]) -> tuple:
    """Allocate per-call output storage with the exact pointer layout of the C ABI."""
    out = (scalar * max(count, 1))()
    first, second = ct.c_size_t(), ct.c_size_t()
    args = []
    if base == "closest_pair":
        args.extend([ct.byref(first), ct.byref(second), out])
    elif base == "linear_collision_time":
        args.extend([ct.byref(first), out])
    elif base == "linear_closest_approach":
        args.append(ct.cast(out, ct.POINTER(scalar * 2)))
    elif base == "center_of_mass":
        args.extend(
            [
                ct.cast(out, ct.POINTER(scalar * 3)),
                ct.cast(ct.byref(out, 3 * ct.sizeof(scalar)), ct.POINTER(scalar * 3)),
            ]
        )
    elif count == 3:
        args.append(ct.cast(out, ct.POINTER(scalar * 3)))
    elif count:
        args.append(out)
    return out, first, second, args


def _factory(
    name: str, shape: str, count: int, scalar: type[ct.c_double] | type[ct.c_float]
) -> Callable[..., object]:
    """Install an explicit ABI prototype and a signature preserving core names."""
    fields = [(key, kind) for key, kind in (field.split(":") for field in shape.split())]
    params = [key for key, _ in fields]
    if name.startswith("leapfrog_kdk_compensated"):
        params[4:6] = ["corr"]
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params]
    )
    base = name.removesuffix("_f32")
    types, names = _prototype(name, fields, count, scalar)
    types.append(ct.POINTER(ErrorDetail))
    cfunc = getattr(LIB, "rm_nbody_" + name)
    declare(cfunc, argtypes=types, restype=ct.c_int32)
    PROTOTYPES[name] = (types, ct.c_int32)

    def call(*args: object, **kwargs: object) -> object:
        """Call the C function with private buffers and a private error detail."""
        values = signature.bind(*args, **kwargs).arguments.copy()
        if "corr" in values:
            values["pos_c"], values["vel_c"] = values.pop("corr")
        if base in {"kick", "drift"}:
            lengths = [len(values[key]) for key, kind in fields if kind in {"v", "w"}]
            if len(set(lengths)) != 1:
                msg = "stage arrays must have equal body counts"
                raise ValueError(msg)
        cargs, changed = _arguments(fields, values, scalar)
        out, first, second, outputs = _outputs(base, count, scalar)
        cargs.extend(outputs)
        detail = ErrorDetail()
        status = cfunc(*cargs, ct.byref(detail))
        for value, buffer in changed:
            value[:] = [list(row) for row in buffer]
        if status:
            errors = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}
            raise errors.get(status & 255, UnknownError)(status, detail, names)
        return _result(base, count, out, first, second)

    declare(
        call,
        __name__=name,
        __doc__=f"Call {name}{signature}; mutable body arrays update in place.",
        __signature__=signature,
    )
    return call


FUNCTIONS = {
    name + suffix: _factory(name + suffix, shape, count, scalar)
    for name, (shape, count) in SHAPES.items()
    for suffix, scalar in [("", ct.c_double), ("_f32", ct.c_float)]
}
