"""SVERIF R2-5: fresh-point binding replay and error contracts through the ctypes package."""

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
