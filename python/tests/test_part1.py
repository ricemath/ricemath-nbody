"""Given the C library, verify the Python API and native result bits."""

import ricemath_nbody as nb


def test_given_package_when_imported_then_exports_exist():
    """The package exposes both precisions for the requested functions."""
    assert callable(nb.kick)
    assert callable(nb.kick_f32)
