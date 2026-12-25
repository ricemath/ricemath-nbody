"""Replays the yoshida6 fixture rows (read in place) through the Python binding."""

import math
import struct
from collections.abc import Callable
from pathlib import Path

import pyrmathnbody as nb
import pytest

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"


def _systems() -> dict[str, list[list[float]]]:
    out = {}
    for line in (FIXTURES / "systems.tsv").read_text().splitlines()[3:]:
        name, _, values = line.split("\t")
        nums = [] if values == "-" else [float(v) for v in values.split(",")]
        out[name] = [nums[i : i + 7] for i in range(0, len(nums), 7)]
    return out


def _rows(name: str) -> list[list[str]]:
    lines = [x for x in (FIXTURES / name).read_text().splitlines() if not x.startswith("#")]
    return [x.split("\t") for x in lines[1:]]


def _cut(label: str, want: str, n: int) -> int:
    return n - 1 if label == want else n


def _run(
    call: Callable[..., None],
    eps: float,
    rows: list[list[str]],
    round_to: Callable[[float], float],
) -> None:
    systems = _systems()
    cache: dict[str, object] = {}
    for _, label, args, system, index, error, o, scale, k, _x in rows:
        soft, dt, steps = args.split(",")
        if label not in cache:
            bodies = systems[system]
            mu = [round_to(b[0]) for b in bodies]
            count = len(bodies)
            pos = [[round_to(c) for c in b[1:4]] for b in bodies[: _cut(label, "short_pos", count)]]
            vel = [[round_to(c) for c in b[4:7]] for b in bodies[: _cut(label, "short_vel", count)]]
            acc = [[0.0] * 3 for _ in bodies[: _cut(label, "short_acc", count)]]
            soft_r, dt_r = round_to(float(soft)), round_to(float(dt))
            try:
                call(mu, pos, vel, acc, soft_r, dt_r, int(float(steps)))
                cache[label] = [x for p, v in zip(pos, vel, strict=True) for x in (*p, *v)]
            except nb.NbodyError as exc:
                cache[label] = exc
        got = cache[label]
        if error != "-":
            assert isinstance(got, nb.NbodyError), label
            want = nb.NoValueError if error == "NoValue" else nb.InvalidInputError
            assert isinstance(got, want), (label, got)
        else:
            assert isinstance(got, list), (label, got)
            assert abs(got[int(index)] - float(o)) <= float(k) * eps * float(scale), (label, index)


def _f32(x: float) -> float:
    return struct.unpack("f", struct.pack("f", x))[0]


def test_yoshida6_replays_f64() -> None:
    """Given the f64 rows, when replayed, then each value meets its bound."""
    _run(nb.yoshida6, 2.0**-52, _rows("yoshida6.tsv"), float)


def test_yoshida6_replays_f32() -> None:
    """Given the f32 rows, when replayed, then each value meets its bound."""
    _run(nb.yoshida6_f32, 2.0**-23, _rows("yoshida6_f32.tsv"), _f32)


def test_yoshida6_rejects_a_negative_softening() -> None:
    """Given a negative softening, when called, then InvalidInputError is raised."""
    mu, pos, vel = [1.0, 0.001], [[0.0] * 3, [1.0, 0.0, 0.0]], [[0.0] * 3, [0.0, 1.0, 0.0]]
    acc = [[0.0] * 3 for _ in mu]
    with pytest.raises(nb.InvalidInputError):
        nb.yoshida6(mu, pos, vel, acc, -1.0, 0.01, 1)
    assert math.isfinite(pos[1][0])
