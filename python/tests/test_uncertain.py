"""Given/When/Then checks for uncertain inputs of the scalar functions (no network)."""

import math
import subprocess
import sys
import warnings
from pathlib import Path

import pyrmathnbody as nb
import pytest

ROOT = Path(__file__).resolve().parents[2]
PLAIN_CALLS = {
    "hill_radius": (1.0, 0.1, 1e-3, 1.0),
    "mutual_hill_radius": (1.0, 2.0, 1e-3, 2e-3, 1.0),
    "changeover_weight": (0.5, 1.0),
    "changeover_weight_derivative": (0.5, 1.0),
}


class Aff:
    """Test class: a value with first-order sources; the operators keep correlations."""

    def __init__(self, nominal: float, grads: dict | None = None) -> None:
        self.nominal, self.grads, self.raw = nominal, grads or {}, None

    @classmethod
    def var(cls, nominal: float, std_dev: float) -> "Aff":
        """A new independent measured number."""
        obj = cls(nominal)
        obj.grads, obj.raw = {id(obj): (1.0, std_dev)}, std_dev
        return obj

    @property
    def std_dev(self) -> float:
        """Standard deviation from the independent sources."""
        if self.raw is not None:
            return self.raw
        return math.sqrt(sum((g * s) ** 2 for g, s in self.grads.values()))

    def _mix(self, other: "Aff", sign: float) -> "Aff":
        grads = dict(self.grads)
        for k, (g, s) in other.grads.items():
            grads[k] = (grads.get(k, (0.0, s))[0] + sign * g, s)
        return Aff(self.nominal + sign * other.nominal, grads)

    def __sub__(self, other: "Aff | float") -> "Aff":
        return self._mix(other if isinstance(other, Aff) else Aff(other), -1.0)

    def __add__(self, other: "Aff | float") -> "Aff":
        return self._mix(other if isinstance(other, Aff) else Aff(other), 1.0)

    __radd__ = __add__

    def __rmul__(self, c: float) -> "Aff":
        return Aff(c * self.nominal, {k: (c * g, s) for k, (g, s) in self.grads.items()})


def test_given_plain_numbers_when_called_then_type_same_and_no_uncertain_import() -> None:
    """The plain path is unchanged and imports no uncertainty package."""
    for name, args in PLAIN_CALLS.items():
        assert type(getattr(nb, name)(*args)) is float
    code = (
        "import sys, pyrmathnbody as n; n.hill_radius(1.0, 0.1, 1e-3, 1.0); "
        "sys.exit('pyrmathuncertain' in sys.modules)"
    )
    env = {"PYTHONPATH": str(Path(nb.__file__).parent.parent)}
    assert subprocess.run([sys.executable, "-c", code], env=env, check=False).returncode == 0


def test_given_zero_std_dev_when_called_then_value_has_plain_bits() -> None:
    """An exact uncertain input gives the plain bits and std_dev 0."""
    for name, args in PLAIN_CALLS.items():
        res = getattr(nb, name)(*(Aff.var(a, 0.0) for a in args))
        assert res.nominal.hex() == getattr(nb, name)(*args).hex()
        assert res.std_dev == 0.0


def test_given_reference_rows_when_called_then_std_dev_matches_mpmath() -> None:
    """Rows of tests/data/uncertain_reference.tsv, independent inputs."""
    rows = (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines()[2:]
    seen = 0
    for row in rows:
        name, _, values, sds, _, _, std_dev = row.split("\t")
        if name not in PLAIN_CALLS:
            continue
        xs = [
            Aff.var(float(v), float(s))
            for v, s in zip(values.split(","), sds.split(","), strict=True)
        ]
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", nb.NearLimitWarning)
            res = getattr(nb, name)(*xs)
        assert res.std_dev == pytest.approx(float(std_dev), rel=1e-9)
        seen += 1
    assert seen > 0


def test_given_one_input_used_twice_when_subtracted_then_correlation_is_kept() -> None:
    """x - x style: the same input in two calls gives std_dev 0, not the independent value."""
    x = Aff.var(0.5, 0.01)
    diff = nb.changeover_weight(x, 1.0) - nb.changeover_weight(x, 1.0)
    assert diff.std_dev == 0.0
    y = Aff.var(0.5, 0.01)
    assert (nb.changeover_weight(x, 1.0) - nb.changeover_weight(y, 1.0)).std_dev > 0.0


def test_given_bad_std_dev_when_called_then_error_raised() -> None:
    """A negative std_dev is an error of the binding naming the input."""
    with pytest.raises(nb.InvalidInputError):
        nb.changeover_weight(0.5, Aff.var(1.0, -1.0))


def test_given_input_near_limit_when_called_then_warns_with_result() -> None:
    """Eccentricity 0.99 with std_dev 0.01 is within 2 sd of 1: result plus warning."""
    with pytest.warns(nb.NearLimitWarning, match="input e "):
        res = nb.hill_radius(1.0, Aff.var(0.99, 0.01), 1e-3, 1.0)
    assert res.nominal == nb.hill_radius(1.0, 0.99, 1e-3, 1.0)


def test_given_nominal_outside_range_when_called_then_error_as_plain() -> None:
    """A nominal value outside the range is an error."""
    with pytest.raises(nb.InvalidInputError):
        nb.hill_radius(1.0, Aff.var(1.5, 0.01), 1e-3, 1.0)
