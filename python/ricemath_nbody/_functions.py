"""Table-driven public calls; mutable body arrays are copied back even on error."""

import ctypes as ct
from collections.abc import Callable, MutableSequence, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail

FUNCTIONS = {
    "kick": "vel acc h",
    "drift": "pos vel h",
    "add": "a b",
    "sub": "a b",
    "scale": "s a",
    "dot": "a b",
    "cross": "a b",
    "norm": "a",
    "closest_pair": "pos",
    "linear_closest_approach": "r1 v1 r2 v2 dt",
    "linear_collision_time": "r1 v1 r2 v2 radius_sum dt",
    "merge_pair": "mu1 r1 v1 mu2 r2 v2",
    "changeover_weight": "r r_crit",
    "changeover_weight_derivative": "r r_crit",
    "mutual_hill_radius": "a1 a2 mu1 mu2 mu_central",
    "accelerations": "mu pos softening acc",
    "energy": "mu pos vel softening",
    **dict.fromkeys(
        ("yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6"),
        "mu pos vel acc softening dt steps",
    ),
}


@dataclass(frozen=True)
class ClosestPair:
    """Indices and distance of the first closest pair."""

    i: int
    j: int
    distance: float


@dataclass(frozen=True)
class ClosestApproach:
    """Time and distance of closest approach."""

    time: float
    distance: float


@dataclass(frozen=True)
class MergedPair:
    """Combined gravitational parameter, position and velocity."""

    mu: float
    pos: tuple[float, ...]
    vel: tuple[float, ...]


def factory(name: str, parameters: str) -> Callable[..., object]:
    """Make a call with the Rust parameter names and ctypes ABI conversions."""
    base = name.removesuffix("_f32")
    annotations = {p: parameter_type(p) for p in parameters.split()}
    annotations["return"] = return_type(base)
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[p])
            for p in parameters.split()
        ],
        return_annotation=annotations["return"],
    )
    declaration = next(d for n, d, _ in PROTOTYPES if n == name)
    scalar = ct.c_float if name.endswith("_f32") else ct.c_double
    mutable = {"kick": {"vel"}, "drift": {"pos"}, "accelerations": {"acc"}}.get(
        base,
        {"pos", "vel", "acc"}
        if base in ("yoshida4", "triple_jump6", "triple_jump8", "suzuki4", "suzuki6")
        else set(),
    )

    def invoke(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments
        buffers, outputs, call = {}, {}, []
        detail = ErrorDetail()
        for field in declaration.split():
            parameter, kind = field.split(":")
            if kind == "d":
                call.append(ct.byref(detail))
            elif parameter.endswith("_len"):
                call.append(len(values[parameter[:-4]]))
            elif parameter.startswith("out"):
                count = output_count(base, parameter)
                buffer = ((ct.c_size_t if kind == "j" else scalar) * count)()
                outputs[parameter] = buffer
                call.append(buffer)
            elif kind == "p":
                buffer = input_buffer(parameter, values[parameter], scalar)
                buffers[parameter] = buffer
                call.append(buffer)
            else:
                value = values[parameter]
                if kind == "u" and (not isinstance(value, int) or not 0 <= value <= 0xFFFFFFFF):
                    message = "steps must be an integer in uint32 range"
                    raise ValueError(message)
                call.append(value)
        code = getattr(LIB, "rm_nbody_" + name)(*call)
        for parameter in mutable:
            for i, row in enumerate(values[parameter]):
                row[:] = buffers[parameter][3 * i : 3 * i + 3]
        check(code, detail)
        return result(base, outputs)

    invoke.__name__ = name
    invoke.__doc__ = (
        f"Call {base} in {'f32' if name.endswith('_f32') else 'f64'}; body arrays use mutable rows."
    )
    invoke.__annotations__ = annotations
    invoke.__signature__ = signature
    return invoke


def result(base: str, outputs: dict) -> object:
    """Convert output buffers to immutable Python results."""
    if base == "closest_pair":
        return ClosestPair(*(outputs[p][0] for p in ("out_i", "out_j", "out_distance")))
    if base == "linear_closest_approach":
        return ClosestApproach(*outputs["out"])
    if base == "merge_pair":
        return MergedPair(outputs["out"][0], tuple(outputs["out"][1:4]), tuple(outputs["out"][4:7]))
    if base == "linear_collision_time":
        return outputs["out"][0] if outputs["out_present"][0] else None
    if outputs:
        output = outputs["out"]
        return output[0] if len(output) == 1 else tuple(output)
    return None


def output_count(base: str, parameter: str) -> int:
    """Size of a fixed output buffer."""
    if base == "merge_pair":
        return 7
    if parameter in ("out_pos", "out_vel") or base in ("add", "sub", "scale", "cross"):
        return 3
    return 2 if base == "linear_closest_approach" else 1


def input_buffer(parameter: str, value: object, scalar: type) -> object:
    """Validate fixed vector shapes before ctypes receives their pointers."""
    body_array = parameter in ("pos", "vel", "acc")
    flat = [x for row in value for x in row] if body_array else list(value)
    if (body_array and any(len(row) != 3 for row in value)) or (
        not body_array and parameter != "mu" and len(flat) != 3
    ):
        message = f"{parameter} must contain three components per vector"
        raise ValueError(message)
    return (scalar * max(1, len(flat)))(*flat)


def parameter_type(parameter: str) -> object:
    """Public annotation for a Rust parameter."""
    if parameter in ("pos", "vel", "acc"):
        return MutableSequence[MutableSequence[float]]
    if parameter in ("a", "b", "r1", "r2", "v1", "v2", "mu"):
        return Sequence[float]
    return int if parameter == "steps" else float


def return_type(base: str) -> object:
    """Public result annotation for a table entry."""
    if base in (
        "kick",
        "drift",
        "accelerations",
        "yoshida4",
        "triple_jump6",
        "triple_jump8",
        "suzuki4",
        "suzuki6",
    ):
        return None
    return {
        "add": tuple[float, ...],
        "sub": tuple[float, ...],
        "cross": tuple[float, ...],
        "scale": tuple[float, ...],
        "closest_pair": ClosestPair,
        "linear_closest_approach": ClosestApproach,
        "merge_pair": MergedPair,
        "linear_collision_time": float | None,
    }.get(base, float)
