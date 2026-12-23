"""Numbers with an uncertainty for the scalar functions of the uncertainty scope.

The plain call is unchanged: this module is used only after the plain path has found that an
argument is not a number. An uncertain number is any object with the attributes `nominal` and
`std_dev` (for example pyrmathuncertain.Uncertain). The package does not import such a package.
"""

import contextlib
import ctypes as ct
import importlib
import inspect
import math
import warnings
from collections.abc import Callable
from typing import Any

# Functions in scope (docs/uncertainty-scope.md) with a Python binding, and their input names.
SCOPE = {
    "hill_radius": ["a", "e", "mu_body", "mu_central"],
    "mutual_hill_radius": ["a1", "a2", "mu1", "mu2", "mu_central"],
    "changeover_weight": ["r", "r_crit"],
    "changeover_weight_derivative": ["r", "r_crit"],
}
_ERROR_NAMES = {
    1: "InvalidInputError",
    2: "NoValueError",
    3: "NullPointerError",
    4: "PanicError",
    6: "InvalidInputError",
    7: "InvalidInputError",
    8: "NoValueError",
}


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of the edge of its range."""


def _is_uncertain(x: object) -> bool:
    """Tell whether x has the number attributes; asked only after the plain test failed."""
    return hasattr(x, "nominal") and hasattr(x, "std_dev")


def _correlation(items: list[Any]) -> list | None:
    """Correlation matrix of the uncertain inputs when their type has a covariance function."""
    idx = [i for i, x in enumerate(items) if _is_uncertain(x)]
    if len(idx) < 2:
        return None
    try:
        module = importlib.import_module(type(items[idx[0]]).__module__.split(".")[0])
    except ImportError:
        return None
    cov_fn: Any = getattr(module, "covariance_matrix", None)
    if not callable(cov_fn):
        return None
    try:
        cov = cov_fn([items[i] for i in idx])
    except (TypeError, ValueError):
        return None
    corr = [[1.0 if i == j else 0.0 for j in range(len(items))] for i in range(len(items))]
    for p, i in enumerate(idx):
        for q, j in enumerate(idx):
            scale = math.sqrt(cov[p][p] * cov[q][q])
            if i != j and scale > 0:
                corr[i][j] = float(cov[p][q]) / scale
    return corr


def _propagate(name: str, names: list[str], items: list[Any]) -> tuple[float, list[float]]:
    """Call rm_nbody_<name>_propagate; return the value and gradient, warn on near_limit."""
    n = len(items)
    # The C library is loaded here, not at import: a plain call never needs it.
    functions = importlib.import_module("._functions", __package__)
    native = importlib.import_module("._native", __package__)
    error_detail = functions.ErrorDetail
    cfunc: Any = getattr(native.LIB, f"rm_nbody_{name}_propagate")
    dp = ct.POINTER(ct.c_double)
    cfunc.argtypes =  # noqa [dp, dp, dp, dp, dp, ct.POINTER(ct.c_int32), dp, ct.POINTER(error_detail)]
    cfunc.restype = ct.c_int32
    value = (ct.c_double * n)(*(float(x.nominal if _is_uncertain(x) else x) for x in items))
    sds = (ct.c_double * n)(*(float(x.std_dev) if _is_uncertain(x) else 0.0 for x in items))
    corr = _correlation(items)
    flat = (ct.c_double * (n * n))(*(v for row in corr for v in row)) if corr else None
    out_value, out_sd, note = ct.c_double(), ct.c_double(), ct.c_int32()
    grad = (ct.c_double * n)()
    detail = error_detail()
    status = cfunc(
        value,
        sds,
        flat,
        ct.byref(out_value),
        ct.byref(out_sd),
        ct.byref(note),
        grad,
        ct.byref(detail),
    )
    if status:
        error_class = getattr(functions, _ERROR_NAMES.get(status & 255, "UnknownError"))
        raise error_class(status, detail, names)
    if note.value & 255 == 1:
        text = f"near_limit: input {names[(note.value >> 8) - 1]} is within 2 standard deviations"
        warnings.warn(text, NearLimitWarning, stacklevel=4)
    return out_value.value, list(grad)


def wrap(name: str, plain: Callable[..., object]) -> Callable[..., object]:
    """Return `plain` extended for uncertain inputs; a call with plain numbers goes straight on."""
    names = SCOPE[name]

    def call(*args: object, **kwargs: object) -> object:
        """Plain call, or an uncertain call when an argument has `nominal` and `std_dev`."""
        items: list[Any] = list(args)
        if len(args) + len(kwargs) == len(names):
            items += [kwargs[k] for k in names[len(args) :] if k in kwargs]
        if len(items) != len(names) or all(isinstance(x, int | float) for x in items):
            return plain(*args, **kwargs)
        if not all(isinstance(x, int | float) or _is_uncertain(x) for x in items):
            return plain(*args, **kwargs)
        value, grad = _propagate(name, names, items)
        result = value
        for x, g in zip(items, grad, strict=True):
            if _is_uncertain(x) and g != 0.0:
                result = result + g * (x - x.nominal)
        return result

    call.__name__ = name
    call.__doc__ = plain.__doc__
    # A compiled function without a text signature keeps the generic one.
    with contextlib.suppress(TypeError, ValueError):
        call.__signature__ = inspect.signature(plain)  # type: ignore[attr-defined]
    return call
