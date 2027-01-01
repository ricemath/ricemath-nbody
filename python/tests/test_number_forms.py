"""Type dispatch preserves plain calls and checks exact inputs before rounding."""

import sys
from fractions import Fraction

import pyrmathnbody as nb
import pytest


def test_given_large_integer_when_rounded_then_error() -> None:
    """An integer lost by double precision must never reach the native call."""
    with pytest.raises(ValueError, match="exactly"):
        nb.changeover_weight(2**53 + 1, 1)


def test_given_boolean_when_real_then_refused() -> None:
    """Python bool is not an accepted real input, including inside vectors."""
    with pytest.raises(TypeError, match="bool"):
        nb.changeover_weight(r=True, r_crit=1.0)
    with pytest.raises(TypeError, match="bool"):
        nb.scale(1.0, [True, 0.0, 0.0])


def test_given_fractions_when_rounded_then_plain_result() -> None:
    """Ratios are rounded only at the boundary, consistently with plain doubles."""
    assert nb.changeover_weight(Fraction(1, 2), Fraction(1)) == nb.changeover_weight(0.5, 1.0)
    with pytest.raises(ZeroDivisionError):
        nb.changeover_weight(Fraction(1, 0), 1)


def test_given_plain_import_when_loaded_then_no_numpy_import() -> None:
    """The package must not load the optional numpy dependency."""
    assert "numpy" not in sys.modules
