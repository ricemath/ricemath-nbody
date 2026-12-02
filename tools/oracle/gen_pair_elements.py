"""Generate pair elements with independent O/S/X routes; never call the crate."""

from __future__ import annotations

import argparse
import pathlib
import sys

import mpmath
import numpy as np
import scipy
from mpmath import mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = ("pair_semi_major_axis", "pair_eccentricity", "min_pair_period")


def dot(a: list, b: list) -> object:
    """Use the vector helper's left-associated operation order."""
    return (a[0] * b[0] + a[1] * b[1]) + a[2] * b[2]


def elements(m: object, r: list, v: list, sqrt: object) -> tuple:
    """Evaluate the stated O operations, also used with numpy scalar rounding."""
    radius = sqrt(dot(r, r))
    w = type(m)(2) / radius - dot(v, v) / m
    projection = dot(r, v)
    factor = dot(v, v) - m / radius
    evec = [(factor * x - projection * y) / m for x, y in zip(r, v, strict=True)]
    return w, sqrt(dot(evec, evec))


def reference(m: list, p: list, v: list) -> tuple:
    """Return O and S using independent energy and angular momentum identities."""
    total = sum(m)
    r = [b - a for a, b in zip(p[0], p[-1], strict=True)] if len(m) > 1 else p[0]
    dv = [b - a for a, b in zip(v[0], v[-1], strict=True)] if len(m) > 1 else v[0]
    w, e = elements(total, r, dv, mp.sqrt)
    energy = mp.fsum(x * x for x in dv) / 2 - total / mp.sqrt(mp.fsum(x * x for x in r))
    h = [r[1]*dv[2]-r[2]*dv[1], r[2]*dv[0]-r[0]*dv[2], r[0]*dv[1]-r[1]*dv[0]]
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


def model(m: list, p: list, v: list, kind: object) -> tuple:
    """Round every operation to the chosen float type, independent of Rust."""
    total = kind(sum(m))
    r = list(np.subtract(p[-1], p[0])) if len(m) > 1 else p[0]
    dv = list(np.subtract(v[-1], v[0])) if len(m) > 1 else v[0]
    w, e = elements(total, r, dv, np.sqrt)
    if w == 0:
        return None, e, None
    a = kind(1) / w
    return a, e, kind(2 * np.pi) * a * np.sqrt(a / total) if w > 0 else None


def encode(v: list) -> str:
    """Serialize rounded inputs, including intentional nonfinite error inputs."""
    return ",".join(str(float(x)) for x in v)


def independent_x(m: list, p: list, v: list) -> tuple:
    """Compute float64 references using energy and a velocity/angular-momentum cross product."""
    total = np.sum(np.asarray(m, dtype=np.float64))
    pos, vel = np.asarray(p, dtype=np.float64), np.asarray(v, dtype=np.float64)
    r = pos[-1] - pos[0] if len(m) > 1 else pos[0]
    dv = vel[-1] - vel[0] if len(m) > 1 else vel[0]
    radius = np.linalg.norm(r)
    energy = np.dot(dv, dv) / 2 - total / radius
    e = np.linalg.norm(np.cross(dv, np.cross(r, dv)) / total - r / radius)
    if energy == 0:
        return None, e, None
    a = -total / (2 * energy)
    return a, e, 2 * np.pi * a * np.sqrt(a / total) if energy < 0 else None


def write_rows(kind: object, date: str) -> None:
    """Write one type's generated reference and error rows."""
    header = (f"# gen_pair_elements.py v1; Python {sys.version.split()[0]}; "
              f"mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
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
                y = model(mu, p, v, kind)[index]
                x = independent_x(mu, p, v)[index]
                scale = max(1, abs(oracle))
                ratio = abs(mp.mpf(float(y))-oracle) / (float(np.finfo(kind).eps)*scale)
                k = 2 ** int(mp.ceil(mp.log(max(4, 4*ratio), 2)))
                error = "-"
                output = [mp.nstr(oracle, 40), mp.nstr(scale, 40), str(k), str(float(x))]
            fields = [function, name, encode(mu), ";".join(map(encode, p)),
                      ";".join(map(encode, v)), error, *output]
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


def main() -> None:
    """Generate both precisions with an explicit reproducibility date."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.dps = 60
    for kind in (np.float64, np.float32):
        write_rows(kind, args.date)


if __name__ == "__main__":
    main()
