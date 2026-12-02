"""Generate inertia references; O/S use 60 digits, X uses numpy einsum."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from formulas import Ar

mpmath = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
mp = mpmath.mp

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
ROOT = HERE.parent.parent

NAN = float("nan")
INF = float("inf")
PLANET_V = 0.4385290096535146  # sqrt(1 / 5.2) to 16 digits: an input value, any value works
SYSTEMS: dict[str, list[tuple[float, list[float], list[float]]]] = {
    "kepler": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (1e-3, [1.0, 0.0, 0.0], [0.0, 1.1, 0.05])],
    "binary": [(0.6, [-0.4, 0.0, 0.0], [0.0, -0.5, 0.0]),
               (0.4, [0.6, 0.0, 0.0], [0.0, 0.75, 0.0])],
    "pythagorean": [(3.0, [1.0, 3.0, 0.0], [0.0, 0.0, 0.0]),
                    (4.0, [-2.0, -1.0, 0.0], [0.0, 0.0, 0.0]),
                    (5.0, [1.0, -1.0, 0.0], [0.0, 0.0, 0.0])],
    "planets": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
                (1e-3, [5.2, 0.0, 0.0], [0.0, PLANET_V, 0.01]),
                (3e-4, [0.0, 9.5, 0.3], [-0.324, 0.0, 0.0]),
                (0.0, [-2.0, -1.0, 0.1], [0.3, -0.55, 0.0])],
    "far6": [(1.0, [1e6, -2e6, 5e5], [0.0, 0.0, 0.0]),
             (1e-3, [1e6 + 1.0, -2e6, 5e5], [0.0, 1.1, 0.05])],
    "far3": [(1.0, [1e3, -2e3, 5e2], [0.0, 0.0, 0.0]),
             (1e-3, [1e3 + 1.0, -2e3, 5e2], [0.0, 1.1, 0.05])],
    "chain5": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (0.1, [1.0, 0.1, 0.0], [0.0, 0.3, 0.0]),
               (0.01, [-3.0, 0.5, 0.2], [0.1, -0.2, 0.05]),
               (1e-4, [0.0, 7.0, -1.0], [-0.35, 0.0, 0.0]),
               (1e-9, [1.0, 0.15, 0.0], [0.0, 0.31, 0.0])],
    "close": [(0.5, [-5e-4, 0.0, 0.0], [0.0, -0.01, 0.0]),
              (0.5, [5e-4, 0.0, 0.0], [0.0, 0.01, 0.0])],
    "single": [(1.0, [0.5, -0.25, 2.0], [1.0, 2.0, -0.5])],
    "coincident": [(1.0, [0.25, 0.5, 0.0], [0.1, 0.0, 0.0]),
                   (2.0, [0.25, 0.5, 0.0], [0.1, 0.0, 0.0])],
    "tiny": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
             (1.0, [1e-170, 0.0, 0.0], [0.0, 0.0, 0.0])],
    "massless": [(0.0, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
                 (0.0, [1.0, 0.0, 0.0], [0.0, -1.0, 0.0])],
    "resting": [(1.0, [0.0, 0.0, 0.0], [0.5, 0.0, 0.0]),
                (2.0, [3.0, 4.0, 0.0], [0.5, 0.0, 0.0])],
    "empty": [],
    "negmu": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
              (-1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])],
    "nanpos": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (1e-3, [1.0, NAN, 0.0], [0.0, 1.0, 0.0])],
    "infvel": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (1e-3, [1.0, 0.0, 0.0], [0.0, INF, 0.0])],
}
FUNCTIONS = ("moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor")


def stated(ar: Ar, bodies: list, function: str) -> tuple[list, list]:
    """Evaluate the N9 centers followed by the documented second body pass."""
    mu, pos, vel = ([ar.c(b[0]) for b in bodies],
                    [[ar.c(x) for x in b[1]] for b in bodies],
                    [[ar.c(x) for x in b[2]] if function == FUNCTIONS[1] else [ar.c(0)] * 3
                     for b in bodies])
    fm.check_bodies(mu, pos, vel if function == FUNCTIONS[1] else None)
    zero = ar.c(0)
    frame = fm.center_of_mass(ar, mu, pos, vel)
    center, bulk = frame[:3], frame[3:]
    result = [zero] * (9 if function == FUNCTIONS[2] else 1)
    scales = result.copy()
    for m, r, v in zip(mu, pos, vel, strict=True):
        d, u = fm.sub(r, center), fm.sub(v, bulk)
        d2 = fm.dot(d, d)
        if function == FUNCTIONS[0]:
            terms, bounds = [m * d2], [m * d2]
        elif function == FUNCTIONS[1]:
            terms = [m * fm.dot(d, u)]
            bounds = [m * ar.sqrt(d2) * ar.sqrt(fm.dot(u, u))]
        else:
            terms = [m * ((d2 if i == j else zero) - a * b)
                     for i, a in enumerate(d) for j, b in enumerate(d)]
            bounds = [m * (d2 + abs(a * b))
                      for a in d for b in d]
        result = [s + t for s, t in zip(result, terms, strict=True)]
        scales = [s + abs(t) for s, t in zip(scales, bounds, strict=True)]
    factor = ar.c(2 if function == FUNCTIONS[1] else 1)
    return [factor * s for s in result], [factor * s for s in scales]


def pair_form(bodies: list, function: str) -> list:
    """Independent pair identity, including its derivative and tensor form."""
    mu = [mp.mpf(b[0]) for b in bodies]
    total = mp.fsum(mu)
    result = [mp.mpf(0)] * (9 if function == FUNCTIONS[2] else 1)
    for i, (mi, ri, vi) in enumerate(bodies):
        for mj, rj, vj in bodies[i + 1:]:
            d = [mp.mpf(a) - b for a, b in zip(ri, rj, strict=True)]
            u = [mp.mpf(a) - b for a, b in zip(vi, vj, strict=True)]
            weight = mp.mpf(mi) * mj / total
            norm2 = mp.fsum(a * a for a in d)
            if function == FUNCTIONS[0]:
                terms = [weight * norm2]
            elif function == FUNCTIONS[1]:
                terms = [2 * weight * mp.fsum(a * b for a, b in zip(d, u, strict=True))]
            else:
                terms = [weight * ((norm2 if i == j else 0) - a * b)
                         for i, a in enumerate(d) for j, b in enumerate(d)]
            result = [a + b for a, b in zip(result, terms, strict=True)]
    return result


def vector_form(bodies: list, function: str) -> list:
    """Independent numpy float64 einsum evaluation of centered moments."""
    mu = np.array([b[0] for b in bodies], dtype=np.float64)
    pos, vel = (np.array([b[k] for b in bodies], dtype=np.float64) for k in (1, 2))
    d = pos - np.einsum("i,ij->j", mu, pos) / mu.sum()
    if function == FUNCTIONS[0]:
        return [float(np.einsum("i,ij,ij->", mu, d, d))]
    if function == FUNCTIONS[1]:
        u = vel - np.einsum("i,ij->j", mu, vel) / mu.sum()
        return [float(2 * np.einsum("i,ij,ij->", mu, d, u))]
    tensor = np.eye(3) * np.einsum("i,ij,ij->", mu, d, d) - np.einsum("i,ij,ik->jk", mu, d, d)
    return tensor.ravel().tolist()


def rows(ar: Ar) -> list[str]:
    """Create value and invalid-input rows with all input vectors embedded."""
    systems = SYSTEMS.copy()
    systems.update({"nanmu": [(NAN, [0.0]*3, [0.0]*3)],
                    "infmu": [(INF, [0.0]*3, [0.0]*3)],
                    "short_pos": SYSTEMS["binary"], "short_vel": SYSTEMS["binary"]})
    result = []
    for case, raw in systems.items():
        bodies = [(float(ar.c(m)), [float(ar.c(x)) for x in r],
                   [float(ar.c(x)) for x in v]) for m, r, v in raw]
        inputs = [",".join(repr(m) for m, _, _ in bodies) or "-"]
        inputs.extend(",".join(repr(x) for vector in vectors for x in vector) or "-"
                      for vectors in ([r for _, r, _ in bodies], [v for _, _, v in bodies]))
        for function in FUNCTIONS:
            error = ("InvalidInput:pos" if case == "short_pos" else
                     "InvalidInput:vel" if case == "short_vel" and function == FUNCTIONS[1]
                     else None)
            try:
                values = ["-"] * 4
                if error is None:
                    oracle, scales = stated(fm.MP, bodies, function)
                    independent = pair_form(bodies, function)
                    model, _ = stated(ar, bodies, function)
                    worst = mp.mpf(0)
                    for o, s, m, scale in zip(oracle, independent, model, scales, strict=True):
                        assert abs(o - s) <= mp.mpf("1e-30") * scale, (function, o, s)
                        model_error = abs(mp.mpf(float(m)) - o)
                        assert scale != 0 or model_error == 0, (function, bodies, oracle, model)
                        if scale:
                            worst = max(worst, model_error / (scale * np.finfo(type(ar.c(0))).eps))
                    k = 16
                    while k < 4 * worst:
                        k *= 2
                    values = [",".join(mp.nstr(x, 35) for x in oracle),
                            ",".join(mp.nstr(x, 35) for x in scales), str(k),
                            ",".join(map(repr, vector_form(bodies, function)))]
            except fm.InvalidInputError as exc:
                error, values = f"InvalidInput:{exc.args[0]}", ["-"] * 4
            except fm.NoValueError:
                error, values = "NoValue", ["-"] * 4
            result.append("\t".join([function, case, *inputs, error or "-", *values]) + "\n")
    return result


def main() -> None:
    """Write reproducible f64 and f32 files; no Rust code is called."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (f"# gen_inertia.py v1; Python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}; date {args.date}; precision 60\n"
              "# Bound |y-o| <= k eps scale; scale is sum of absolute centered terms.\n"
              "# Rate scale: 2 sum mu |d| |u|; tensor: sum mu (|d|^2 + |da db|).\n"
              "# k: least power of two >= max(16, 4*model_error/(eps*scale)); zero scale exact.\n"
              "# X: numpy float64 einsum, checked in Rust within max(k eps,1e-12)*scale.\n"
              "function\tcase\tmu\tpos\tvel\terror\to\tscale\tk\tx\n")
    for ar, suffix in ((fm.F64, ""), (fm.F32, "_f32")):
        path = ROOT / "tests" / "data" / f"inertia{suffix}.tsv"
        path.write_text(header + "".join(rows(ar)), encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
