"""SVERIF R2-5: fresh-point binding replay and error contracts through the ctypes package."""

import math
from itertools import chain
from pathlib import Path

import pytest
import ricemath_nbody as nb

FRESH = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
K = 16.0
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
SUFFIX = {"f64": "", "f32": "_f32"}
COVERED = {"momentum", "energy", "hill_radius"}
# Families with a fresh row that this ctypes replay does not cover yet: listed, never silent.
UNCOVERED = {
    "angular_momentum",
    "center_of_mass",
    "min_free_fall_time",
    "min_crossing_time",
    "accelerations",
    "changeover_weight",
    "changeover_weight_derivative",
    "closest_pair",
    "from_jacobi",
    "inertia_tensor",
    "linear_closest_approach",
    "linear_collision_time",
    "merge_pair",
    "min_pair_period",
    "moment_of_inertia",
    "moment_of_inertia_rate",
    "mutual_hill_radius",
    "pair_eccentricity",
    "pair_semi_major_axis",
    "to_center_of_mass_frame",
    "to_jacobi",
    "virial_ratio",
    "kepler_drift",
    "leapfrog_dkd",
    "leapfrog_kdk",
    "leapfrog_kdk_compensated",
    "suzuki4",
    "suzuki6",
    "triple_jump6",
    "triple_jump8",
    "wisdom_holman",
    "yoshida4",
}


def table_lines() -> list[list[str]]:
    """Return the data rows of the fresh table, split into columns."""
    lines = [line for line in FRESH.read_text().splitlines() if not line.startswith("#")]
    return [line.split("\t") for line in lines[1:]]


def fresh(ty: str, name: str) -> list[tuple[list[float], int, float, float]]:
    """Return the fresh rows of one family and float type."""
    rows = [
        ([float(v) for v in c[2].split()], int(c[3]), float(c[4]), float(c[5]))
        for c in table_lines()
        if c[0] == name and c[1] == ty
    ]
    assert len(rows) >= 3, f"{name} {ty}: too few fresh rows"
    return rows


def triples(x: list[float]) -> list[list[float]]:
    """Group a flat list into 3-vectors."""
    return [x[i : i + 3] for i in range(0, len(x), 3)]


def close(got: float, want: float, scale: float, ty: str) -> None:
    """Check one value against its independent bound."""
    assert abs(got - want) <= K * EPS[ty] * scale, (got, want)


def test_given_fresh_table_when_families_listed_then_every_family_is_explicit() -> None:
    """Covered and uncovered families together are exactly the families of the table."""
    assert {c[0] for c in table_lines()} == COVERED | UNCOVERED
    assert not COVERED & UNCOVERED


@pytest.mark.parametrize("ty", ["f64", "f32"])
def test_given_fresh_points_when_replayed_then_within_bound(ty: str) -> None:
    """Momentum, energy and Hill radius meet their independent bounds in both types."""
    sfx = SUFFIX[ty]
    for x, idx, want, scale in fresh(ty, "momentum"):
        n = int(x[0])
        got = getattr(nb, "momentum" + sfx)(x[1 : 1 + n], triples(x[1 + n :]))
        close(got[idx], want, scale, ty)
    for x, _, want, scale in fresh(ty, "energy"):
        n = int(x[0])
        pos, vel = triples(x[2 + n : 2 + 4 * n]), triples(x[2 + 4 * n :])
        close(getattr(nb, "energy" + sfx)(x[2 : 2 + n], pos, vel, x[1]), want, scale, ty)
    for x, _, want, scale in fresh(ty, "hill_radius"):
        close(getattr(nb, "hill_radius" + sfx)(*x[:4]), want, scale, ty)


STEPPED = {
    "leapfrog_kdk",
    "leapfrog_dkd",
    "yoshida4",
    "triple_jump6",
    "triple_jump8",
    "suzuki4",
    "suzuki6",
}
# Families whose bound multiple is the row k, as in tests/sverif.rs check_outputs.
ROW_K = STEPPED | {"leapfrog_kdk_compensated", "kepler_drift", "wisdom_holman"}


def state(x: list[float]) -> tuple[list[float], list[list[float]], list[list[float]]]:
    """Split `n, mu (n), pos (3 n), vel (3 n)`."""
    n = int(x[0])
    return x[1 : 1 + n], triples(x[1 + n : 1 + 4 * n]), triples(x[1 + 4 * n :])


def interleave(pos: list[list[float]], vel: list[list[float]]) -> list[float]:
    """Per-body state p0 v0 p1 v1 ..., as the core test tests/sverif.rs reads the index."""
    return [c for p, v in zip(pos, vel, strict=True) for c in (*p, *v)]


def zeros(n: int) -> list[list[float]]:
    """Return n zero 3-vectors."""
    return [[0.0] * 3 for _ in range(n)]


def stepped(fn: object, x: list[float]) -> list[float]:
    """Run one stepped integrator on `n soft dt steps mu pos vel`."""
    n = int(x[0])
    mu, pos, vel = x[4 : 4 + n], triples(x[4 + n : 4 + 4 * n]), triples(x[4 + 4 * n :])
    fn(mu, pos, vel, zeros(n), x[1], x[2], int(x[3]))  # type: ignore[operator]
    return interleave(pos, vel)


def compensated(fn: object, x: list[float]) -> list[float]:
    """Two calls that share the correction arrays, as in the core test."""
    n, steps = int(x[0]), int(x[3])
    mu, pos, vel = x[4 : 4 + n], triples(x[4 + n : 4 + 4 * n]), triples(x[4 + 4 * n :])
    acc, corr = zeros(n), (zeros(n), zeros(n))
    for part in (steps // 2, steps - steps // 2):
        fn(mu, pos, vel, acc, corr, x[1], x[2], part)  # type: ignore[operator]
    return interleave(pos, vel)


def holman(fn: object, x: list[float]) -> list[float]:
    """Run wisdom_holman on `n dt steps mu pos vel`."""
    n = int(x[0])
    mu, pos, vel = x[3 : 3 + n], triples(x[3 + n : 3 + 4 * n]), triples(x[3 + 4 * n :])
    fn(mu, pos, vel, zeros(n), zeros(n), zeros(n), x[1], int(x[2]))  # type: ignore[operator]
    return interleave(pos, vel)


def frame(fn: object, x: list[float]) -> list[float]:
    """Run the in-place centre-of-mass frame shift."""
    mu, pos, vel = state(x)
    fn(mu, pos, vel)  # type: ignore[operator]
    return list(chain.from_iterable(pos + vel))


def jacobi(fn: object, x: list[float]) -> list[float]:
    """Run a Jacobi transform into fresh output arrays."""
    mu, pos, vel = state(x)
    a, b = zeros(len(mu)), zeros(len(mu))
    fn(mu, pos, vel, a, b)  # type: ignore[operator]
    return list(chain.from_iterable(a + b))


def accel(fn: object, x: list[float]) -> list[float]:
    """Run accelerations on `n soft mu pos`."""
    n = int(x[0])
    acc = zeros(n)
    fn(x[2 : 2 + n], triples(x[2 + n :]), x[1], acc)  # type: ignore[operator]
    return list(chain.from_iterable(acc))


def flat(value: object) -> list[float]:
    """Flatten a scalar, a vector, nested vectors or None (no hit: NaN)."""
    if value is None:
        return [float("nan")]
    if isinstance(value, int | float):
        return [float(value)]
    return [c for v in value for c in flat(v)]  # type: ignore[attr-defined]


# Family to (wrapper, flat output vector the index reads). Layouts follow tests/sverif.rs.
CALLS = {
    "momentum": lambda f, x: f(x[1 : 1 + int(x[0])], triples(x[1 + int(x[0]) :])),
    "energy": lambda f, x: f(
        x[2 : 2 + int(x[0])],
        triples(x[2 + int(x[0]) : 2 + 4 * int(x[0])]),
        triples(x[2 + 4 * int(x[0]) :]),
        x[1],
    ),
    "angular_momentum": lambda f, x: f(*state(x)),
    "center_of_mass": lambda f, x: f(*state(x)),
    "min_free_fall_time": lambda f, x: f(x[1 : 1 + int(x[0])], triples(x[1 + int(x[0]) :])),
    "min_crossing_time": lambda f, x: f(
        triples(x[1 : 1 + 3 * int(x[0])]), triples(x[1 + 3 * int(x[0]) :])
    ),
    "accelerations": accel,
    "hill_radius": lambda f, x: f(*x[:4]),
    "to_center_of_mass_frame": frame,
    "to_jacobi": jacobi,
    "from_jacobi": jacobi,
    "closest_pair": lambda f, x: f(triples(x[1:])),
    "linear_closest_approach": lambda f, x: f(*triples(x[:12]), x[12]),
    "linear_collision_time": lambda f, x: f(*triples(x[:12]), x[12], x[13]),
    "virial_ratio": lambda f, x: f(*state([x[0], *x[2:]]), x[1]),
    "changeover_weight": lambda f, x: f(*x[:2]),
    "changeover_weight_derivative": lambda f, x: f(*x[:2]),
    "mutual_hill_radius": lambda f, x: f(*x[:5]),
    "merge_pair": lambda f, x: f(x[0], x[1:4], x[4:7], x[7], x[8:11], x[11:14]),
    "pair_semi_major_axis": lambda f, x: f(x[0], x[1:4], x[4:7]),
    "pair_eccentricity": lambda f, x: f(x[0], x[1:4], x[4:7]),
    "moment_of_inertia": lambda f, x: f(*state(x)[:2]),
    "moment_of_inertia_rate": lambda f, x: f(*state(x)),
    "inertia_tensor": lambda f, x: f(*state(x)[:2]),
    "min_pair_period": lambda f, x: f(*state(x)),
    "kepler_drift": lambda f, x: f(x[0], x[1:4], x[4:7], x[7]),
    "wisdom_holman": holman,
    "leapfrog_kdk_compensated": compensated,
    **dict.fromkeys(STEPPED, stepped),
}


def test_given_fresh_table_when_mapped_then_every_family_has_a_ctypes_call() -> None:
    """All 35 families of the fresh table have a ctypes replay."""
    assert {c[0] for c in table_lines()} == set(CALLS)
    assert len(CALLS) == 35


@pytest.mark.parametrize("ty", ["f64", "f32"])
def test_given_fresh_table_when_every_family_replayed_then_within_bound(ty: str) -> None:
    """Every fresh value meets k eps scale (k = 16, or the row k for the stepped families)."""
    cache: dict[tuple[str, str], list[float]] = {}
    bad = []
    for c in table_lines():
        if c[1] != ty:
            continue
        name, key = c[0], (c[0], c[2])
        if key not in cache:
            x = [float(v) for v in c[2].split()]
            cache[key] = flat(CALLS[name](getattr(nb, name + SUFFIX[ty]), x))
        got, want = cache[key][int(c[3])], float(c[4])
        k = float(c[7]) if name in ROW_K else K
        tol = k * EPS[ty] * float(c[5])
        ok = math.isnan(got) if math.isnan(want) else abs(got - want) <= tol
        if not ok:
            bad.append((name, c[3], got, want, tol))
    assert not bad, bad[:10]


@pytest.mark.parametrize("sfx", ["", "_f32"])
def test_given_invalid_undefined_input_then_core_variant_and_field(
    sfx: str,
) -> None:
    """Python raises the core variant with the core field name."""
    with pytest.raises(nb.InvalidInputError) as bad:
        getattr(nb, "hill_radius" + sfx)(0.0, 0.1, 1e-3, 1.0)
    assert bad.value.name == "a"
    with pytest.raises(nb.InvalidInputError) as bad:
        getattr(nb, "hill_radius" + sfx)(1.0, 1.0, 1e-3, 1.0)
    assert bad.value.name == "e"
    zero = [[0.0] * 3, [0.0] * 3]
    with pytest.raises(nb.NoValueError) as none:
        getattr(nb, "energy" + sfx)([1.0, 1.0], zero, zero, 0.0)
    assert none.value.status == 2
    with pytest.raises(nb.InvalidInputError):
        getattr(nb, "energy" + sfx)([], [], [], 0.0)
    with pytest.raises(nb.InvalidInputError):
        getattr(nb, "momentum" + sfx)([1.0, 1.0], [[0.0] * 3])
