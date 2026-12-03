from collections.abc import MutableSequence, Sequence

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

__version__: str
__all__ = [
    "kick",
    "drift",
    "add",
    "sub",
    "scale",
    "dot",
    "cross",
    "norm",
    "closest_pair",
    "linear_closest_approach",
    "linear_collision_time",
    "merge_pair",
    "changeover_weight",
    "changeover_weight_derivative",
    "mutual_hill_radius",
    "accelerations",
    "energy",
    "yoshida4",
    "triple_jump6",
    "triple_jump8",
    "suzuki4",
    "suzuki6",
]

def kick(
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    h: float,
) -> None: ...
def kick_f32(
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    h: float,
) -> None: ...
def drift(
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    h: float,
) -> None: ...
def drift_f32(
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    h: float,
) -> None: ...
def add(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def add_f32(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def sub(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def sub_f32(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def scale(s: float, a: Sequence[float]) -> tuple[float, ...]: ...
def scale_f32(s: float, a: Sequence[float]) -> tuple[float, ...]: ...
def dot(a: Sequence[float], b: Sequence[float]) -> float: ...
def dot_f32(a: Sequence[float], b: Sequence[float]) -> float: ...
def cross(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def cross_f32(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def norm(a: Sequence[float]) -> float: ...
def norm_f32(a: Sequence[float]) -> float: ...
def closest_pair(pos: Sequence[Sequence[float]]) -> ClosestPair: ...
def closest_pair_f32(pos: Sequence[Sequence[float]]) -> ClosestPair: ...
def linear_closest_approach(
    r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], dt: float
) -> ClosestApproach: ...
def linear_closest_approach_f32(
    r1: Sequence[float], v1: Sequence[float], r2: Sequence[float], v2: Sequence[float], dt: float
) -> ClosestApproach: ...
def linear_collision_time(
    r1: Sequence[float],
    v1: Sequence[float],
    r2: Sequence[float],
    v2: Sequence[float],
    radius_sum: float,
    dt: float,
) -> float | None: ...
def linear_collision_time_f32(
    r1: Sequence[float],
    v1: Sequence[float],
    r2: Sequence[float],
    v2: Sequence[float],
    radius_sum: float,
    dt: float,
) -> float | None: ...
def merge_pair(
    mu1: float,
    r1: Sequence[float],
    v1: Sequence[float],
    mu2: float,
    r2: Sequence[float],
    v2: Sequence[float],
) -> MergedPair: ...
def merge_pair_f32(
    mu1: float,
    r1: Sequence[float],
    v1: Sequence[float],
    mu2: float,
    r2: Sequence[float],
    v2: Sequence[float],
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
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    softening: float,
    acc: MutableSequence[MutableSequence[float]],
) -> None: ...
def accelerations_f32(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    softening: float,
    acc: MutableSequence[MutableSequence[float]],
) -> None: ...
def energy(
    mu: Sequence[float],
    pos: Sequence[Sequence[float]],
    vel: Sequence[Sequence[float]],
    softening: float,
) -> float: ...
def energy_f32(
    mu: Sequence[float],
    pos: Sequence[Sequence[float]],
    vel: Sequence[Sequence[float]],
    softening: float,
) -> float: ...
def yoshida4(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def yoshida4_f32(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump6(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump6_f32(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump8(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def triple_jump8_f32(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki4(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki4_f32(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki6(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
def suzuki6_f32(
    mu: Sequence[float],
    pos: MutableSequence[MutableSequence[float]],
    vel: MutableSequence[MutableSequence[float]],
    acc: MutableSequence[MutableSequence[float]],
    softening: float,
    dt: float,
    steps: int,
) -> None: ...
