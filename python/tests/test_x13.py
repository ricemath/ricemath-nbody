"""Tree force, tiled force and Henon units through the ctypes layer.

The reference is the oracle data of the Rust tests (`tests/data/tree.tsv`, `tests/data/units.tsv`,
made by `tools/oracle`), with the tolerances of `tests/gravity_tree_bh86.rs` and `tests/units.rs`.
"""

import math
from pathlib import Path

import pytest
from pyrmathnbody import _functions, _x13, x13

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


def table(name: str) -> list[list[float]]:
    """Read a tab-separated oracle file without its comment lines."""
    lines = (DATA / name).read_text().splitlines()
    return [
        [float(x) for x in line.split("\t")]
        for line in lines
        if not line.startswith("#")
    ]


def tree_system() -> tuple[list[float], list[list[float]], list[list[float]]]:
    """Return mu, pos and the reference accelerations (softening 0.05)."""
    rows = table("tree.tsv")
    return [r[0] for r in rows], [r[1:4] for r in rows], [r[4:7] for r in rows]


def worst(got: list[list[float]], ref: list[list[float]]) -> float:
    """Largest error of one body, relative to the size of its reference vector."""
    return max(math.dist(g, r) / math.hypot(*r) for g, r in zip(got, ref, strict=True))


def test_public_names_are_the_ctypes_functions() -> None:
    """Given the public module, when its names are listed, then each is callable from _x13."""
    for name in x13.__all__:
        assert getattr(x13, name) is getattr(_x13, name)


def test_tiled_matches_reference() -> None:
    """Given the oracle system, when tiled runs for tiles 1 to n+3, then it agrees to 1e-12."""
    mu, pos, ref = tree_system()
    for tile in (1, 4, len(mu), len(mu) + 3):
        acc = [[math.nan] * 3 for _ in mu]
        x13.tiled_nhp07(mu, pos, 0.05, tile, acc)
        assert worst(acc, ref) < 1e-12


def test_tiled_agrees_with_direct_sum() -> None:
    """Given the oracle system, when tiled and the direct sum run, then they agree to 1e-12."""
    mu, pos, _ = tree_system()
    direct = [[0.0] * 3 for _ in mu]
    _functions.FUNCTIONS["accelerations"](mu, pos, 0.05, direct)
    acc = [[0.0] * 3 for _ in mu]
    x13.tiled_nhp07(mu, pos, 0.05, 5, acc)
    assert worst(acc, direct) < 1e-12


def test_tiled_errors() -> None:
    """Given tile 0, when called, then InvalidInputError names tile; f32 form is callable."""
    with pytest.raises(_functions.InvalidInputError) as info:
        x13.tiled_nhp07([1.0], [[0.0] * 3], 0.1, 0, [[0.0] * 3])
    assert info.value.name == "tile"
    with pytest.raises(ValueError, match="tile must"):
        x13.tiled_nhp07([1.0], [[0.0] * 3], 0.1, -1, [[0.0] * 3])
    acc = [[0.0] * 3, [0.0] * 3]
    x13.tiled_nhp07_f32([1.0, 1.0], [[0.0] * 3, [1.0, 0.0, 0.0]], 0.0, 1, acc)
    assert acc[0] == pytest.approx([1.0, 0, 0], rel=1e-6)


def test_tree_matches_reference() -> None:
    """Given the oracle system, when theta is 0, then the tree is exact; 0.3 within 1e-2."""
    mu, pos, ref = tree_system()
    for theta, limit in ((0.0, 1e-12), (0.3, 1e-2)):
        acc, order = [[0.0] * 3 for _ in mu], [0] * len(mu)
        x13.tree_bh86(mu, pos, (0.05, theta, 512), order, acc)
        assert worst(acc, ref) < limit
        assert sorted(order) == list(range(len(mu)))


def test_tree_f32_and_errors() -> None:
    """Given bad input, when called, then the errors name the argument."""
    mu, pos, ref = tree_system()
    acc, order = [[0.0] * 3 for _ in mu], [0] * len(mu)
    x13.tree_bh86_f32(mu, pos, (0.05, 0.0, 512), order, acc)
    assert worst(acc, ref) < 1e-4
    with pytest.raises(_functions.InvalidInputError) as info:
        x13.tree_bh86(mu, pos, (0.05, 0.5, 1), order, acc)
    assert info.value.name == "nodes"
    with pytest.raises(_functions.InvalidInputError) as info:
        x13.tree_bh86([], [], (0.1, 0.5, 16), [], [])
    assert info.value.name == "mu"
    same = [[1.0] * 3] * 3
    with pytest.raises(_functions.NoValueError):
        x13.tree_bh86([1.0] * 3, same, (0.0, 0.5, 512), [0] * 3, [[0.0] * 3] * 3)
    with pytest.raises(ValueError, match="nodes must"):
        x13.tree_bh86(mu, pos, (0.05, 0.5, -1), order, acc)


def close(a: float, b: float) -> bool:
    """Compare with the relative tolerance 1e-12 of tests/units.rs."""
    return abs(a - b) <= 1e-12 * max(abs(b), 1e-3)


def test_henon_matches_reference_and_round_trips() -> None:
    """Given the oracle system, when scaled, then it matches; physical conversion inverts it."""
    rows = table("units.tsv")
    body, last = rows[:-1], rows[-1]
    mu: list[float] = [r[0] for r in body]
    pos: list[list[float]] = [r[1:4] for r in body]
    vel: list[list[float]] = [r[4:7] for r in body]
    length, mass, time = x13.to_henon_hm86(mu, pos, vel)
    assert close(mass, last[0])
    assert close(length, last[1])
    assert close(time, last[2])
    for i, row in enumerate(body):
        assert close(mu[i], row[7])
        assert all(
            close(a, b) for a, b in zip([*pos[i], *vel[i]], row[8:14], strict=True)
        )
    before = [p.copy() for p in pos]
    x13.to_physical((length, mass, time), pos, vel)
    x13.from_physical((length, mass, time), pos, vel)
    assert all(
        close(a, b)
        for p, q in zip(pos, before, strict=True)
        for a, b in zip(p, q, strict=True)
    )


def test_units_functions_and_errors() -> None:
    """Given G, mass and radius, when units are made, then time is sqrt(L^3/(G M))."""
    length, mass, time = x13.henon_units_hm86(4.0, 2.0, 0.5)
    assert (length, mass) == (2.0, 4.0)
    assert close(time, math.sqrt(8.0 / 2.0))
    assert x13.henon_units_hm86_f32(4.0, 2.0, 0.5)[2] == pytest.approx(2.0, rel=1e-6)
    with pytest.raises(_functions.InvalidInputError) as info:
        x13.henon_units_hm86(0.0, 1.0, 1.0)
    assert info.value.name == "total_mass"
    with pytest.raises(_functions.InvalidInputError) as info:
        x13.to_physical((0.0, 1.0, 1.0), [[1.0] * 3], [[1.0] * 3])
    assert info.value.name == "length"
    with pytest.raises(_functions.NoValueError):
        x13.to_henon_hm86([1.0, 1.0], [[0.0] * 3, [1.0] * 3], [[5.0] * 3, [-5.0] * 3])
    pos, vel = [[1.0, 2.0, 3.0]], [[1.0, 0.0, 0.0]]
    x13.to_physical_f32((2.0, 1.0, 4.0), pos, vel)
    assert pos == [[2.0, 4.0, 6.0]]
    assert vel == [[0.5, 0.0, 0.0]]
    x13.from_physical_f32((2.0, 1.0, 4.0), pos, vel)
    assert pos == [[1.0, 2.0, 3.0]]
