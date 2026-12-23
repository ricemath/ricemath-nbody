"""Reference derivatives of the in-scope functions, for the `_u` and `_propagate` tests.

Each function is written once from its formula in spec/ (quintic changeover, mutual Hill radius,
Hill radius, Henon units). The partial derivatives come from mpmath numerical differentiation at
50 digits of the formula itself; no Rust derivative is read. Points lie inside the smooth part of
each formula (no seam, no limit), so the derivative is single valued there.

Output: tests/data/uncertain_reference.tsv, columns
function, case, values, std_devs, value, gradient, std_dev (lists are comma separated).
std_dev = sqrt(sum (g_i u_i)^2), identity correlation.

Run from the repository root: python3 -I tools/oracle/uncertain_reference.py
"""

from __future__ import annotations

import pathlib
from typing import Any

import mpmath

Num = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "uncertain_reference.tsv"


def _y(r: Num, rc: Num) -> Num:
    """Scaled distance of the quintic."""
    return (r - rc / 10) / (rc * mpmath.mpf(9) / 10)


def weight(r: Num, rc: Num) -> Num:
    """Quintic changeover weight."""
    y = _y(r, rc)
    return y**3 * (10 - 15 * y + 6 * y**2)


def weight_derivative(r: Num, rc: Num) -> Num:
    """Radial slope of the weight."""
    y = _y(r, rc)
    return (30 * y**2 - 60 * y**3 + 30 * y**4) / (rc * mpmath.mpf(9) / 10)


def mutual_hill(a1: Num, a2: Num, m1: Num, m2: Num, mc: Num) -> Num:
    """Mutual Hill radius."""
    return (a1 + a2) / 2 * mpmath.cbrt((m1 + m2) / (3 * mc))


def hill(a: Num, e: Num, mb: Num, mc: Num) -> Num:
    """Hill radius."""
    return a * (1 - e) * mpmath.cbrt(mb / (3 * mc))


def henon_length(_m: Num, r: Num, _g: Num) -> Num:
    """Length unit."""
    return r


def henon_mass(m: Num, _r: Num, _g: Num) -> Num:
    """Mass unit."""
    return m


def henon_time(m: Num, r: Num, g: Num) -> Num:
    """Time unit."""
    return mpmath.sqrt(r**3 / (g * m))


# name, function, cases: (values, std_devs)
FUNCTIONS = [
    (
        "changeover_weight",
        weight,
        [
            ((0.5, 1.0), (0.01, 0.02)),
            ((0.3, 0.7), (0.0, 0.05)),
            ((0.9, 1.3), (0.02, 0.0)),
        ],
    ),
    (
        "changeover_weight_derivative",
        weight_derivative,
        [
            ((0.5, 1.0), (0.01, 0.02)),
            ((0.3, 0.7), (0.0, 0.05)),
            ((0.9, 1.3), (0.02, 0.0)),
        ],
    ),
    (
        "mutual_hill_radius",
        mutual_hill,
        [
            ((1.0, 1.1, 3e-4, 2e-4, 1.3), (0.01, 0.02, 1e-5, 1e-5, 0.03)),
            ((0.1, 10.0, 1e-5, 3e-5, 2.0), (0.0, 0.5, 0.0, 1e-6, 0.0)),
        ],
    ),
    (
        "hill_radius",
        hill,
        [
            ((1.0, 0.2, 3e-4, 1.3), (0.01, 0.02, 1e-5, 0.03)),
            ((10.0, 0.05, 1e-8, 1e3), (0.1, 0.0, 1e-9, 0.0)),
        ],
    ),
    ("henon_units_hm86_length", henon_length, [((2.0, 3.0, 1.0), (0.1, 0.1, 0.0))]),
    ("henon_units_hm86_mass", henon_mass, [((2.0, 3.0, 1.0), (0.1, 0.1, 0.0))]),
    (
        "henon_units_hm86_time",
        henon_time,
        [
            ((2.0, 3.0, 1.0), (0.1, 0.1, 0.0)),
            ((5.0, 0.5, 2.0), (0.0, 0.01, 0.1)),
        ],
    ),
]


def fmt(x: Num) -> str:
    """Text of a number with 25 digits."""
    return str(mpmath.nstr(x, 25))


def _write() -> None:
    """Write the reference file."""
    rows = [
        "# uncertain_reference.py v1; mpmath " + mpmath.__version__ + "; precision 50; "
        "identity correlation\n",
        "function\tcase\tvalues\tstd_devs\tvalue\tgradient\tstd_dev\n",
    ]
    for name, f, cases in FUNCTIONS:
        for k, (vals, sds) in enumerate(cases):
            v = [mpmath.mpf(x) for x in vals]
            n = len(v)
            grad = []
            for i in range(n):
                order = tuple(1 if j == i else 0 for j in range(n))
                grad.append(mpmath.diff(f, v, order))
            var = sum((g * mpmath.mpf(s)) ** 2 for g, s in zip(grad, sds, strict=True))
            rows.append(
                "\t".join(
                    [
                        name,
                        str(k),
                        ",".join(repr(x) for x in vals),
                        ",".join(repr(x) for x in sds),
                        fmt(f(*v)),
                        ",".join(fmt(g) for g in grad),
                        fmt(mpmath.sqrt(var)),
                    ]
                )
                + "\n"
            )
    OUT.write_text("".join(rows), encoding="utf-8")


def main() -> None:
    """Write the reference file at 50 digits."""
    with mpmath.workdps(50):
        _write()


if __name__ == "__main__":
    main()
