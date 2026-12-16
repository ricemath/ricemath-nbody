"""Hybrid encounter-switching integrators: `c99`, `dll98` and their `_f32` forms.

`from pyrmathnbody import hybrid`. The parameters are
`c99(mu, pos, vel, r_crit, work, dt, steps, substeps)` and
`dll98(mu, pos, vel, r_crit, work, dt, steps, shells)`, with `work = (q, v, close)` and
`shells = (levels, substeps, ratio)`. The pyo3 module is used when the package has it.
"""

from typing import TYPE_CHECKING

from . import _native_pyo3

if TYPE_CHECKING or _native_pyo3 is None:
    from ._hybrid import c99, c99_f32, dll98, dll98_f32
else:
    c99, c99_f32 = _native_pyo3.hybrid.c99, _native_pyo3.hybrid.c99_f32
    dll98, dll98_f32 = _native_pyo3.hybrid.dll98, _native_pyo3.hybrid.dll98_f32

__all__ = ["c99", "c99_f32", "dll98", "dll98_f32"]
