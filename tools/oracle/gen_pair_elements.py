"""Generate pair elements with independent O/S/X routes; never call the crate."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from importlib.metadata import version
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from formulas import Ar

# The oracle dependencies are optional and live in a separate environment.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
mp = fm.mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = ("pair_semi_major_axis", "pair_eccentricity", "min_pair_period")


def elements(ar: Ar, m: float, r: list, v: list) -> tuple:
    """Evaluate O or the rounded model using the shared oracle arithmetic."""
    radius = ar.sqrt(fm.dot(r, r))
    w = ar.c(2) / radius - fm.dot(v, v) / m
    projection = fm.dot(r, v)
    factor = fm.dot(v, v) - m / radius
    evec = [(factor * x - projection * y) / m for x, y in zip(r, v, strict=True)]
    return w, ar.sqrt(fm.dot(evec, evec))


def reference(m: list, p: list, v: list) -> tuple:
    """Return O and S using independent energy and angular momentum identities."""
    total = sum(m)
    r = fm.sub(p[-1], p[0]) if len(m) > 1 else p[0]
    dv = fm.sub(v[-1], v[0]) if len(m) > 1 else v[0]
    w, e = elements(fm.MP, total, r, dv)
    energy = mp.fsum(x * x for x in dv) / 2 - total / mp.sqrt(mp.fsum(x * x for x in r))
    h = fm.cross(r, dv)
    es = mp.sqrt(max(0, 1 + 2 * energy * mp.fsum(x*x for x in h) / total**2))
    if not mp.almosteq(e, es, abs_eps=mp.mpf("1e-28")):
        message = "O/S eccentricity mismatch"
        raise ValueError(message)
    if w == 0:
        return (None, e, None)
    a = 1 / w
    if not mp.almosteq(a, -total / (2 * energy)):
        message = "O/S axis mismatch"
        raise ValueError(message)
    return a, e, 2 * mp.pi * a * mp.sqrt(a / total) if w > 0 else None


def write_rows(kind: type[np.float32 | np.float64], date: str) -> None:
    """Write one type's generated reference and error rows."""
    header = (f"# gen_pair_elements.py v1; Python {sys.version.split()[0]}; "
              f"mpmath {version('mpmath')}; numpy {np.__version__}; scipy {version('scipy')}; "
              f"date {date}; precision 60\n"
              "# O: stated order; S: energy/angular momentum (generator only); X: numpy float64.\n"
              "# scale=max(1,abs(o)); k=next power of two >= max(4,4*model_error/(eps*scale)).\n")
    lines = [header, "function\tcase\tmu\tpos\tvel\terror\to\tscale\tk\tx\n"]
    cases = [("circular", 1, [1, 0, 0], [0, 1, 0]),
             ("e05", 1, [1, 0, 0], [0, np.sqrt(1.5), 0]),
             ("e099", 1, [1, 0, 0], [0, np.sqrt(1.99), 0]),
             ("hyperbolic", 1, [1, 0, 0], [0, 2, 0]),
             ("near_parabolic", 1, [1, 0, 0], [0, np.sqrt(2)*(1-1e-5), 0]),
             ("radial", 1, [2, 0, 0], [0.5, 0, 0]),
             ("three_dimensional", 3, [1, 2, 3], [-0.2, 0.3, 0.1]),
             ("mass_ratio_1e9", 1+1e-9, [1, 0, 0], [0, 1, 0]),
             ("parabolic", 0.5, [1, 0, 0], [0, 1, 0])]
    ar = fm.F32 if kind == np.float32 else fm.F64
    for name, mass, pos, vel in cases:
        for index, function in enumerate(FUNCTIONS):
            masses = [1, 1e-9] if name == "mass_ratio_1e9" and index == 2 else [mass, 0]
            mu = [kind(x) for x in (masses if index == 2 else [mass])]
            p = [[kind(x) for x in row] for row in ([[0, 0, 0], pos] if index == 2 else [pos])]
            v = [[kind(x) for x in row] for row in ([[0, 0, 0], vel] if index == 2 else [vel])]
            oracle = reference([mp.mpf(float(x)) for x in mu],
                               [[mp.mpf(float(x)) for x in row] for row in p],
                               [[mp.mpf(float(x)) for x in row] for row in v])[index]
            error, output = "NoValue", ["-", "-", "-", "-"]
            if oracle is not None:
                total = kind(sum(mu))
                r = fm.sub(p[-1], p[0]) if index == 2 else p[0]
                dv = fm.sub(v[-1], v[0]) if index == 2 else v[0]
                w, e = elements(ar, total, r, dv)
                a = kind(1) / w if w != 0 else None
                period = kind(2 * np.pi) * a * np.sqrt(a / total) if w > 0 and a is not None else None
                y = (a, e, period)[index]
                # X uses float64 energy and cross products, independent of O's order.
                mass64 = np.sum(np.asarray(mu, dtype=np.float64))
                pos64, vel64 = np.asarray(p, dtype=np.float64), np.asarray(v, dtype=np.float64)
                r64 = pos64[-1] - pos64[0] if index == 2 else pos64[0]
                dv64 = vel64[-1] - vel64[0] if index == 2 else vel64[0]
                radius = np.linalg.norm(r64)
                energy = np.dot(dv64, dv64) / 2 - mass64 / radius
                ex = np.linalg.norm(np.cross(dv64, np.cross(r64, dv64)) / mass64 - r64 / radius)
                ax = -mass64 / (2 * energy) if energy != 0 else None
                px = 2 * np.pi * ax * np.sqrt(ax / mass64) if energy < 0 and ax is not None else None
                x = (ax, ex, px)[index]
                if y is None or x is None:
                    message = "finite O value has no model or X value"
                    raise ValueError(message)
                scale = max(1, abs(oracle))
                ratio = abs(mp.mpf(float(y))-oracle) / (float(np.finfo("float32" if kind == np.float32 else "float64").eps)*scale)
                k = 2 ** int(mp.ceil(mp.log(max(4, 4*ratio), 2)))
                error = "-"
                output = [mp.nstr(oracle, 40), mp.nstr(scale, 40), str(k), str(float(x))]
            inputs = [";".join(",".join(str(float(x)) for x in row) for row in rows)
                      for rows in ([mu], p, v)]
            fields = [function, name, *inputs, error, *output]
            lines.append("\t".join(fields)+"\n")
    for function in FUNCTIONS:
        system = function == "min_pair_period"
        errors = [("bad_mu", "nan", "1,0,0", "0,1,0", "mu" if system else "mu_pair"),
                  ("bad_pos", "1", "nan,0,0", "0,1,0", "pos" if system else "dr"),
                  ("bad_vel", "1", "1,0,0", "inf,0,0", "vel" if system else "dv")]
        if not system:
            errors.append(("zero_position", "1", "0,0,0", "0,1,0", "dr"))
        for name, mu, p, v, arg in errors:
            lines.append(f"{function}\t{name}\t{mu}\t{p}\t{v}\tInvalidInput:{arg}\t-\t-\t-\t-\n")
    lines.append("min_pair_period\tsingle\t1\t0,0,0\t0,0,0\tNoValue\t-\t-\t-\t-\n")
    suffix = "_f32" if kind == np.float32 else ""
    path = ROOT / "tests" / "data" / f"pair_elements{suffix}.tsv"
    path.write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for kind in (np.float64, np.float32):
            write_rows(kind, args.date)
