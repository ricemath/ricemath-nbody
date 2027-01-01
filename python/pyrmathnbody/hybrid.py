"""Hybrid encounter-switching integrators: `c99`, `dll98` and their `_f32` forms.

`from pyrmathnbody import hybrid`. The parameters are
`c99(mu, pos, vel, r_crit, work, dt, steps, substeps)` and
`dll98(mu, pos, vel, r_crit, work, dt, steps, shells)`, with `work = (q, v, close)` and
`shells = (levels, substeps, ratio)`. The pyo3 module is used when the package has it.
"""

from . import BACKEND
from ._hybrid import c99, c99_f32, dll98, dll98_f32
from ._number_dispatch import _install
from ._number_forms import HYBRID_FORMS

__all__ = ["c99", "c99_f32", "dll98", "dll98_f32"]

# The compiled module replaces the ctypes functions, which also give the static signatures.
if BACKEND.__name__.endswith("._native_pyo3"):
    globals().update({name: getattr(BACKEND.hybrid, name) for name in __all__})

globals().update(_install({name: globals()[name] for name in __all__}, HYBRID_FORMS))
