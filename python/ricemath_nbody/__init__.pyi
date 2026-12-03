from collections.abc import MutableSequence, Sequence
from typing import TypeAlias

from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NbodyError as NbodyError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import UnknownError as UnknownError
from ._functions import ClosestApproach as ClosestApproach
from ._functions import ClosestPair as ClosestPair
from ._functions import MergedPair as MergedPair
from ._native import LibraryNotFoundError as LibraryNotFoundError

Vector: TypeAlias = Sequence[float]
Vectors: TypeAlias = Sequence[Vector]
Rows: TypeAlias = MutableSequence[MutableSequence[float]]

__version__: str
__all__ = [
    "accelerations",
    "accelerations_f32",
    "add",
    "add_f32",
    "changeover_weight",
    "changeover_weight_derivative",
    "changeover_weight_derivative_f32",
    "changeover_weight_f32",
    "closest_pair",
    "closest_pair_f32",
    "cross",
    "cross_f32",
    "dot",
    "dot_f32",
    "drift",
    "drift_f32",
    "energy",
    "energy_f32",
    "kick",
    "kick_f32",
    "linear_closest_approach",
    "linear_closest_approach_f32",
    "linear_collision_time",
    "linear_collision_time_f32",
    "merge_pair",
    "merge_pair_f32",
    "mutual_hill_radius",
    "mutual_hill_radius_f32",
    "norm",
    "norm_f32",
    "scale",
    "scale_f32",
    "sub",
    "sub_f32",
    "suzuki4",
    "suzuki4_f32",
    "suzuki6",
    "suzuki6_f32",
    "triple_jump6",
    "triple_jump6_f32",
    "triple_jump8",
    "triple_jump8_f32",
    "yoshida4",
    "yoshida4_f32",
]

def kick(
    vel: Rows,
    acc: Rows,
    h: float,
) -> None: ...
def kick_f32(
    vel: Rows,
    acc: Rows,
    h: float,
) -> None: ...
def drift(
    pos: Rows,
    vel: Rows,
    h: float,
) -> None: ...
def drift_f32(
    pos: Rows,
    vel: Rows,
    h: float,
) -> None: ...
def add(a: Vector, b: Vector) -> tuple[float, ...]: ...
def add_f32(a: Vector, b: Vector) -> tuple[float, ...]: ...
def sub(a: Vector, b: Vector) -> tuple[float, ...]: ...
def sub_f32(a: Vector, b: Vector) -> tuple[float, ...]: ...
def scale(s: float, a: Vector) -> tuple[float, ...]: ...
def scale_f32(s: float, a: Vector) -> tuple[float, ...]: ...
def dot(a: Vector, b: Vector) -> float: ...
def dot_f32(a: Vector, b: Vector) -> float: ...
def cross(a: Vector, b: Vector) -> tuple[float, ...]: ...
def cross_f32(a: Vector, b: Vector) -> tuple[float, ...]: ...
def norm(a: Vector) -> float: ...
def norm_f32(a: Vector) -> float: ...
def closest_pair(pos: Vectors) -> ClosestPair: ...
def closest_pair_f32(pos: Vectors) -> ClosestPair: ...
def linear_closest_approach(
    r1: Vector, v1: Vector, r2: Vector, v2: Vector, dt: float
) -> ClosestApproach: ...
def linear_closest_approach_f32(
    r1: Vector, v1: Vector, r2: Vector, v2: Vector, dt: float
) -> ClosestApproach: ...
def linear_collision_time(
    r1: Vector,
    v1: Vector,
    r2: Vector,
    v2: Vector,
    radius_sum: float,
    dt: float,
) -> float | None: ...
def linear_collision_time_f32(
    r1: Vector,
    v1: Vector,
    r2: Vector,
    v2: Vector,
    radius_sum: float,
    dt: float,
) -> float | None: ...
def merge_pair(
    mu1: float,
    r1: Vector,
    v1: Vector,
    mu2: float,
    r2: Vector,
    v2: Vector,
) -> MergedPair: ...
def merge_pair_f32(
    mu1: float,
    r1: Vector,
    v1: Vector,
    mu2: float,
    r2: Vector,
    v2: Vector,
) -> MergedPair: ...
def changeover_weight(r: float, r_crit: float) -> float: ...
def changeover_weight_f32(r: float, r_crit: float) -> float: ...
def changeover_weight_derivative(r: float, r_crit: float) -> float: ...
def changeover_weight_derivative_f32(r: float, r_crit: float) -> float: ...
def mutual_hill_radius(
    a1: float, a2: float, mu1: float, mu2: float, mu_central: float
) -> float: ...
def mutual_hill_radius_f32(
    a1: float, a2: float, mu1: float, mu2: float, mu_central: float
) -> float: ...
def accelerations(
    mu: Vector,
    pos: Rows,
    softening: float,
    acc: Rows,
) -> None: ...
def accelerations_f32(
    mu: Vector,
    pos: Rows,
    softening: float,
    acc: Rows,
) -> None: ...
def energy(
    mu: Vector,
    pos: Vectors,
    vel: Vectors,
    softening: float,
) -> float: ...
def energy_f32(
    mu: Vector,
    pos: Vectors,
    vel: Vectors,
    softening: float,
) -> float: ...
def yoshida4(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def yoshida4_f32(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump6(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump6_f32(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump8(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump8_f32(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki4(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki4_f32(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki6(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki6_f32(
    mu: Vector,
    pos: Rows,
    vel: Rows,
    acc: Rows,
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
