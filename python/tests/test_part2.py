"""Given the C library, all part-two functions expose both precisions."""

import os
import struct
from pathlib import Path

import pytest
import ricemath_nbody as nb
from ricemath_nbody._functions import SHAPES

NAMES = [
    "momentum",
    "angular_momentum",
    "center_of_mass",
    "to_center_of_mass_frame",
    "moment_of_inertia",
    "moment_of_inertia_rate",
    "inertia_tensor",
    "to_jacobi",
    "from_jacobi",
    "kepler_drift",
    "wisdom_holman",
    "leapfrog_kdk",
    "leapfrog_dkd",
    "leapfrog_kdk_compensated",
    "min_free_fall_time",
    "min_crossing_time",
    "hill_radius",
    "virial_ratio",
    "pair_semi_major_axis",
    "pair_eccentricity",
    "min_pair_period",
]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_given_library_when_binding_requested_then_callable(name: str, suffix: str) -> None:
    """Each named function has a callable for each precision."""
    assert callable(getattr(nb, name + suffix))


# Expected hex comes from one native Rust run made by the gate fixture_results
# example, never from ctypes. f32 comparisons use struct.pack("<f", value).


def _numbers(hexes: str) -> list[float]:
    return [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in hexes.split(",")]


def _cases() -> list[tuple]:
    path = Path(os.environ.get("RICEMATH_NBODY_RESULTS", "target/python/fixture_results.tsv"))
    if not path.is_file():
        return []
    cases, seen = [], {}
    for line in path.read_text().splitlines():
        fields = line.split("\t")
        if len(fields) != 8 or fields[0] != "R":
            continue
        _, precision, name, case, inputs, expected, status, _ = fields
        key = (precision, name)
        if (
            name in NAMES
            and status == "0"
            and inputs not in seen.get(key, [])
            and len(seen.get(key, [])) < 2
        ):
            cases.append((precision, name, case, _numbers(inputs), _numbers(expected)))
            seen.setdefault(key, []).append(inputs)
    assert len(cases) == len(NAMES) * 4
    return cases


def _inputs(name: str, raw: list[float]) -> dict:
    values = iter(raw)
    fields = [field.split(":") for field in SHAPES[name][0].split()]
    scalars = [(key, kind) for key, kind in fields if kind in {"s", "i"}]
    args = {}
    n = int(next(values)) if any(kind in {"m", "v", "w"} for _, kind in fields) else 1
    for key, kind in scalars:
        args[key] = int(next(values)) if kind == "i" else next(values)
    for key, kind in fields:
        if kind == "m":
            args[key] = [next(values) for _ in range(n)]
        elif kind in {"v", "w", "x"}:
            size = 1 if kind == "x" else n
            rows = [[next(values, 0.0) for _ in range(3)] for _ in range(size)]
            args[key] = rows[0] if kind == "x" else rows
    if "pos_c" in args:
        args["corr"] = (args.pop("pos_c"), args.pop("vel_c"))
    return args


def _flat(value: object) -> list[float]:
    if isinstance(value, (list, tuple)):
        return [number for part in value for number in _flat(part)]
    return [value]


@pytest.mark.parametrize(("precision", "name", "case", "raw", "expected"), _cases())
def test_given_rust_bits_when_called_then_same_bits(
    precision: str,
    name: str,
    case: str,
    raw: list[float],
    expected: list[float],
) -> None:
    """Two distinct valid inputs per function and precision match native Rust."""
    args = _inputs(name, raw)
    result = getattr(nb, name + ("_f32" if precision == "f32" else ""))(**args)
    if result is None:
        keys = [key for key in args if key in {"pos", "vel", "acc", "jpos", "jvel", "corr"}]
        if name in {"to_jacobi", "from_jacobi"}:
            keys = ["out_pos", "out_vel"]
        result = [args[key] for key in keys]
    fmt = "<f" if precision == "f32" else "<d"
    assert [struct.pack(fmt, x) for x in _flat(result)] == [
        struct.pack(fmt, x) for x in expected
    ], case


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    "error_case",
    [
        (
            "momentum",
            ([-1.0], [[0.0] * 3]),
            257,
            "mu",
            0,
            "each value must be finite and at least 0",
        ),
        ("kepler_drift", (-1.0, [1.0, 0.0, 0.0], [0.0] * 3, 0.0), 257, "gm", 0, "must be above 0"),
        (
            "leapfrog_kdk",
            ([-1.0], [[0.0] * 3], [[0.0] * 3], [[0.0] * 3], 0.0, 0.0, 0),
            257,
            "mu",
            0,
            "each value must be finite and at least 0",
        ),
        (
            "hill_radius",
            (1.0, 1.0, 1.0, 1.0),
            513,
            "e",
            1,
            "must be finite, at least 0 and below 1",
        ),
    ],
)
def test_given_error_when_called_then_call_detail(
    suffix: str,
    error_case: tuple,
) -> None:
    """Each module preserves exact C status, argument name, position and reason."""
    name, args, status, field, position, reason = error_case
    with pytest.raises(nb.InvalidInputError) as caught:
        getattr(nb, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.position, error.reason) == (
        status,
        field,
        position,
        reason,
    )
    assert error.detail.code == status
    assert error.detail.field.decode() == field


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_given_no_value_when_next_call_succeeds_then_detail_preserved(suffix: str) -> None:
    """A later successful call cannot overwrite an earlier failure record."""
    with pytest.raises(nb.NoValueError) as caught:
        getattr(nb, "min_pair_period" + suffix)([1.0], [[0.0] * 3], [[0.0] * 3])
    error = caught.value
    before = bytes(error.detail)
    assert (error.status, error.name, error.position) == (2, "", None)
    assert error.reason
    getattr(nb, "momentum" + suffix)([1.0], [[0.0] * 3])
    assert bytes(error.detail) == before


@pytest.mark.parametrize("steps", [-1, 2**32, 1.5])
def test_given_invalid_steps_when_called_then_no_integer_wrapping(steps: float) -> None:
    """Python rejects a step count that the C uint32 ABI cannot represent."""
    with pytest.raises(ValueError, match="steps must be"):
        nb.leapfrog_kdk([1.0], [[0.0] * 3], [[0.0] * 3], [[0.0] * 3], 0.0, 0.0, steps)


@pytest.mark.parametrize("vector", [[1.0, 0.0], [1.0, 0.0, 0.0, 0.0]])
def test_given_wrong_vector_size_when_called_then_rejected(vector: list[float]) -> None:
    """Fixed vector lengths are checked before constructing C input buffers."""
    with pytest.raises(ValueError, match="exactly three"):
        nb.kepler_drift(1.0, vector, [0.0] * 3, 0.0)
