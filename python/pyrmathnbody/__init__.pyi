from collections.abc import Iterator, MutableSequence, Sequence
from fractions import Fraction
from types import ModuleType
from typing import Protocol, TypeAlias, TypeVar, overload

from ._functions import InvalidInputError as InvalidInputError
from ._functions import NbodyError as NbodyError
from ._functions import NoValueError as NoValueError
from ._functions import NullPointerError as NullPointerError
from ._functions import PanicError as PanicError
from ._functions import UnknownError as UnknownError
from ._native import LibraryNotFoundError as LibraryNotFoundError

class NearLimitWarning(UserWarning): ...

class _Uncertain(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...
    def __sub__(self, other: float | _Uncertain, /) -> _Uncertain: ...
    def __rmul__(self, other: float, /) -> _Uncertain: ...
    def __radd__(self, other: float, /) -> _Uncertain: ...

class _Float32(Protocol):
    @property
    def dtype(self) -> object: ...
    def __float__(self) -> float: ...

_FloatInput: TypeAlias = float | int | _Float32
_Real: TypeAlias = _FloatInput | Fraction
_T_co = TypeVar("_T_co", covariant=True)

class _ArrayInput(Protocol[_T_co]):
    def __len__(self) -> int: ...
    def __iter__(self) -> Iterator[_T_co]: ...
    def __getitem__(self, index: int, /) -> _T_co: ...

_RatioMasses: TypeAlias = _ArrayInput[_Real]
_RatioVectors: TypeAlias = _ArrayInput[_ArrayInput[_Real]]
_RatioWork: TypeAlias = MutableSequence[list[_Real]]
Masses: TypeAlias = Sequence[_FloatInput]
Vectors: TypeAlias = Sequence[Sequence[_FloatInput]]
Work: TypeAlias = MutableSequence[list[float]]
__version__: str
BACKEND: ModuleType

def momentum(mu: _RatioMasses, vel: _RatioVectors) -> list[float]: ...
def momentum_f32(mu: _RatioMasses, vel: _RatioVectors) -> list[float]: ...
def angular_momentum(mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors) -> list[float]: ...
def angular_momentum_f32(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors
) -> list[float]: ...
def center_of_mass(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors
) -> list[list[float]]: ...
def center_of_mass_f32(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors
) -> list[list[float]]: ...
def to_center_of_mass_frame(mu: _RatioMasses, pos: _RatioWork, vel: _RatioWork) -> None: ...
def to_center_of_mass_frame_f32(mu: _RatioMasses, pos: _RatioWork, vel: _RatioWork) -> None: ...
def moment_of_inertia(mu: _RatioMasses, pos: _RatioVectors) -> float: ...
def moment_of_inertia_f32(mu: _RatioMasses, pos: _RatioVectors) -> float: ...
def moment_of_inertia_rate(mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors) -> float: ...
def moment_of_inertia_rate_f32(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors
) -> float: ...
def inertia_tensor(mu: _RatioMasses, pos: _RatioVectors) -> list[list[float]]: ...
def inertia_tensor_f32(mu: _RatioMasses, pos: _RatioVectors) -> list[list[float]]: ...
def to_jacobi(
    mu: _RatioMasses,
    pos: _RatioVectors,
    vel: _RatioVectors,
    out_pos: _RatioWork,
    out_vel: _RatioWork,
) -> None: ...
def to_jacobi_f32(
    mu: _RatioMasses,
    pos: _RatioVectors,
    vel: _RatioVectors,
    out_pos: _RatioWork,
    out_vel: _RatioWork,
) -> None: ...
def from_jacobi(
    mu: _RatioMasses,
    pos: _RatioVectors,
    vel: _RatioVectors,
    out_pos: _RatioWork,
    out_vel: _RatioWork,
) -> None: ...
def from_jacobi_f32(
    mu: _RatioMasses,
    pos: _RatioVectors,
    vel: _RatioVectors,
    out_pos: _RatioWork,
    out_vel: _RatioWork,
) -> None: ...
def kepler_drift(
    gm: _Real, pos: Sequence[_Real], vel: Sequence[_Real], dt: _Real
) -> list[list[float]]: ...
def kepler_drift_f32(
    gm: _Real, pos: Sequence[_Real], vel: Sequence[_Real], dt: _Real
) -> list[list[float]]: ...
def wisdom_holman(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    jpos: _RatioWork,
    jvel: _RatioWork,
    dt: _Real,
    steps: int,
) -> None: ...
def wisdom_holman_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    jpos: _RatioWork,
    jvel: _RatioWork,
    dt: _Real,
    steps: int,
) -> None: ...
def leapfrog_kdk(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def leapfrog_kdk_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def leapfrog_dkd(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def leapfrog_dkd_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def leapfrog_kdk_compensated(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    corr: tuple[_RatioWork, _RatioWork],
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def leapfrog_kdk_compensated_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    corr: tuple[_RatioWork, _RatioWork],
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def min_free_fall_time(mu: _RatioMasses, pos: _RatioVectors) -> float: ...
def min_free_fall_time_f32(mu: _RatioMasses, pos: _RatioVectors) -> float: ...
def min_crossing_time(pos: Vectors, vel: Vectors) -> float: ...
def min_crossing_time_f32(pos: Vectors, vel: Vectors) -> float: ...
@overload
def hill_radius(a: _Real, e: _Real, mu_body: _Real, mu_central: _Real) -> float: ...
@overload
def hill_radius(
    a: _Uncertain, e: _Uncertain, mu_body: _Uncertain, mu_central: _Uncertain
) -> _Uncertain: ...
def hill_radius_f32(a: _Real, e: _Real, mu_body: _Real, mu_central: _Real) -> float: ...
def virial_ratio(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors, softening: _Real
) -> float: ...
def virial_ratio_f32(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors, softening: _Real
) -> float: ...
def pair_semi_major_axis(mu_pair: _Real, dr: Sequence[_Real], dv: Sequence[_Real]) -> float: ...
def pair_semi_major_axis_f32(mu_pair: _Real, dr: Sequence[_Real], dv: Sequence[_Real]) -> float: ...
def pair_eccentricity(mu_pair: _Real, dr: Sequence[_Real], dv: Sequence[_Real]) -> float: ...
def pair_eccentricity_f32(mu_pair: _Real, dr: Sequence[_Real], dv: Sequence[_Real]) -> float: ...
def min_pair_period(mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors) -> float: ...
def min_pair_period_f32(mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors) -> float: ...
def accelerations(
    mu: _RatioMasses, pos: _RatioVectors, softening: _Real, acc: _RatioWork
) -> None: ...
def accelerations_f32(
    mu: _RatioMasses, pos: _RatioVectors, softening: _Real, acc: _RatioWork
) -> None: ...
def energy(mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors, softening: _Real) -> float: ...
def energy_f32(
    mu: _RatioMasses, pos: _RatioVectors, vel: _RatioVectors, softening: _Real
) -> float: ...
def closest_pair(pos: Vectors) -> tuple[int, int, float]: ...
def closest_pair_f32(pos: Vectors) -> tuple[int, int, float]: ...
def linear_closest_approach(
    r1: Sequence[_Real],
    v1: Sequence[_Real],
    r2: Sequence[_Real],
    v2: Sequence[_Real],
    dt: _Real,
) -> list[float]: ...
def linear_closest_approach_f32(
    r1: Sequence[_Real],
    v1: Sequence[_Real],
    r2: Sequence[_Real],
    v2: Sequence[_Real],
    dt: _Real,
) -> list[float]: ...
def kick(vel: Work, acc: Vectors, h: _FloatInput) -> None: ...
def kick_f32(vel: Work, acc: Vectors, h: _FloatInput) -> None: ...
def drift(pos: Work, vel: Vectors, h: _FloatInput) -> None: ...
def drift_f32(pos: Work, vel: Vectors, h: _FloatInput) -> None: ...
def add(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> list[float]: ...
def add_f32(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> list[float]: ...
def sub(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> list[float]: ...
def sub_f32(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> list[float]: ...
def scale(s: _Real, a: Sequence[_Real]) -> list[float]: ...
def scale_f32(s: _Real, a: Sequence[_Real]) -> list[float]: ...
def dot(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> float: ...
def dot_f32(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> float: ...
def cross(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> list[float]: ...
def cross_f32(a: Sequence[_FloatInput], b: Sequence[_FloatInput]) -> list[float]: ...
def norm(a: Sequence[_FloatInput]) -> float: ...
def norm_f32(a: Sequence[_FloatInput]) -> float: ...
def linear_collision_time(
    r1: Sequence[_Real],
    v1: Sequence[_Real],
    r2: Sequence[_Real],
    v2: Sequence[_Real],
    radius_sum: _Real,
    dt: _Real,
) -> float | None: ...
def linear_collision_time_f32(
    r1: Sequence[_Real],
    v1: Sequence[_Real],
    r2: Sequence[_Real],
    v2: Sequence[_Real],
    radius_sum: _Real,
    dt: _Real,
) -> float | None: ...
def merge_pair(
    mu1: _Real,
    r1: Sequence[_Real],
    v1: Sequence[_Real],
    mu2: _Real,
    r2: Sequence[_Real],
    v2: Sequence[_Real],
) -> tuple[float, list[float], list[float]]: ...
def merge_pair_f32(
    mu1: _Real,
    r1: Sequence[_Real],
    v1: Sequence[_Real],
    mu2: _Real,
    r2: Sequence[_Real],
    v2: Sequence[_Real],
) -> tuple[float, list[float], list[float]]: ...
@overload
def changeover_weight(r: _Real, r_crit: _Real) -> float: ...
@overload
def changeover_weight(r: _Uncertain, r_crit: _Uncertain) -> _Uncertain: ...
def changeover_weight_f32(r: _Real, r_crit: _Real) -> float: ...
@overload
def changeover_weight_derivative(r: _Real, r_crit: _Real) -> float: ...
@overload
def changeover_weight_derivative(r: _Uncertain, r_crit: _Uncertain) -> _Uncertain: ...
def changeover_weight_derivative_f32(r: _Real, r_crit: _Real) -> float: ...
@overload
def mutual_hill_radius(
    a1: _Real, a2: _Real, mu1: _Real, mu2: _Real, mu_central: _Real
) -> float: ...
@overload
def mutual_hill_radius(
    a1: _Uncertain,
    a2: _Uncertain,
    mu1: _Uncertain,
    mu2: _Uncertain,
    mu_central: _Uncertain,
) -> _Uncertain: ...
def mutual_hill_radius_f32(
    a1: _Real, a2: _Real, mu1: _Real, mu2: _Real, mu_central: _Real
) -> float: ...
def suzuki4(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def suzuki4_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def suzuki6(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def suzuki6_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def yoshida4(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def yoshida4_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def yoshida6(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def yoshida6_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def triple_jump6(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def triple_jump6_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def triple_jump8(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
def triple_jump8_f32(
    mu: _RatioMasses,
    pos: _RatioWork,
    vel: _RatioWork,
    acc: _RatioWork,
    softening: _Real,
    dt: _Real,
    steps: int,
) -> None: ...
