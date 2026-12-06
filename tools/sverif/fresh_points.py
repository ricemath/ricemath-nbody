"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Uses the standard library decimal module at 60 digits; the header names the mpmath
version when mpmath is installed. Never types a reference value.
Usage: python3 -I tools/sverif/fresh_points.py
"""

import contextlib
import importlib
import struct
import sys
from decimal import Context, Decimal, setcontext
from itertools import chain
from pathlib import Path

setcontext(Context(prec=60))
ROOT = Path(__file__).resolve().parents[2]
DATE = "2026-12-06"
Row = tuple[str, str, str, int, str, str]


def to_type(x: float, ty: str) -> float:
    """Round x to the float type ty ('f32' or 'f64')."""
    return struct.unpack("f", struct.pack("f", x))[0] if ty == "f32" else x


class Lcg:
    """A small deterministic generator (64-bit linear congruential)."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def random(self) -> float:
        """Return the next number in [0, 1)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 11) / 2**53


def fmt(v: float | Decimal) -> str:
    """Write a value with 17 significant digits."""
    return f"{float(v):.17g}"


def fixture_numbers() -> set[float]:
    """Every number that appears in tests/fixtures/."""
    out: set[float] = set()
    for name in ("systems.tsv", "cases.tsv", "cases_f32.tsv"):
        text = (ROOT / "tests/fixtures" / name).read_text()
        for tok in text.replace("\t", " ").split():
            with contextlib.suppress(ValueError):
                out.add(float(tok))
    return out


def momentum(mu: list[float], vel: list[list[float]]) -> list[tuple[int, Decimal, Decimal]]:
    """Per component: total momentum and the sum of the absolute terms."""
    rows = []
    for c in range(3):
        terms = [Decimal(m) * Decimal(v[c]) for m, v in zip(mu, vel, strict=True)]
        rows.append((c, sum(terms, Decimal(0)), sum((abs(t) for t in terms), Decimal(0))))
    return rows


def energy(
    mu: list[float], pos: list[list[float]], vel: list[list[float]], soft: float
) -> list[tuple[int, Decimal, Decimal]]:
    """Kinetic minus softened potential, with scale kinetic plus potential."""
    kin = (
        sum(
            (
                Decimal(m) * sum((Decimal(x) * Decimal(x) for x in v), Decimal(0))
                for m, v in zip(mu, vel, strict=True)
            ),
            Decimal(0),
        )
        / 2
    )
    pot = Decimal(0)
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            d2 = sum(((Decimal(pos[j][c]) - Decimal(pos[i][c])) ** 2 for c in range(3)), Decimal(0))
            pot += Decimal(mu[i]) * Decimal(mu[j]) / (d2 + Decimal(soft) ** 2).sqrt()
    return [(0, kin - pot, kin + pot)]


def hill(a: float, e: float, mb: float, mc: float) -> list[tuple[int, Decimal, Decimal]]:
    """Hill radius a (1 - e) cbrt(mb / (3 mc))."""
    v = Decimal(a) * (1 - Decimal(e)) * (Decimal(mb) / (3 * Decimal(mc))).ln().__truediv__(3).exp()
    return [(0, v, abs(v))]


Out = list[tuple[int, Decimal, Decimal]]


def _d(v: list[float]) -> list[Decimal]:
    return [Decimal(x) for x in v]


def _sub(a: list[float], b: list[float]) -> list[Decimal]:
    return [Decimal(x) - Decimal(y) for x, y in zip(a, b, strict=True)]


def _cross(a: list[Decimal], b: list[Decimal]) -> list[Decimal]:
    return [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]


def angular(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Sum of mu (pos x vel), scale the sum of the absolute terms."""
    terms = [
        [Decimal(m) * c for c in _cross(_d(p), _d(v))] for m, p, v in zip(mu, pos, vel, strict=True)
    ]
    return [
        (c, sum((t[c] for t in terms), Decimal(0)), sum((abs(t[c]) for t in terms), Decimal(0)))
        for c in range(3)
    ]


def com(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Mass-weighted mean position (index 0 to 2) and velocity (3 to 5)."""
    total = sum(_d(mu), Decimal(0))
    out: Out = []
    for k, arr in enumerate((pos, vel)):
        for c in range(3):
            terms = [Decimal(m) * Decimal(a[c]) for m, a in zip(mu, arr, strict=True)]
            out.append(
                (
                    3 * k + c,
                    sum(terms, Decimal(0)) / total,
                    sum((abs(t) for t in terms), Decimal(0)) / total,
                )
            )
    return out


def free_fall(mu: list[float], pos: list[list[float]]) -> Out:
    """Smallest r sqrt(r / (mu_i + mu_j)) over pairs."""
    best = None
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            r = sum((x * x for x in _sub(pos[j], pos[i])), Decimal(0)).sqrt()
            t = r * (r / (Decimal(mu[i]) + Decimal(mu[j]))).sqrt()
            best = t if best is None else min(best, t)
    assert best is not None
    return [(0, best, best)]


def crossing(pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Smallest sqrt(dr.dr / dv.dv) over pairs."""
    best = None
    for i in range(len(pos)):
        for j in range(i + 1, len(pos)):
            dr = sum((x * x for x in _sub(pos[j], pos[i])), Decimal(0))
            dv = sum((x * x for x in _sub(vel[j], vel[i])), Decimal(0))
            t = (dr / dv).sqrt()
            best = t if best is None else min(best, t)
    assert best is not None
    return [(0, best, best)]


def accel(mu: list[float], pos: list[list[float]], soft: float) -> Out:
    """Softened acceleration of each body (index 3 i + c)."""
    out: Out = []
    for i in range(len(mu)):
        terms: list[list[Decimal]] = []
        for j in range(len(mu)):
            if j != i:
                d = _sub(pos[j], pos[i])
                d2 = sum((x * x for x in d), Decimal(0)) + Decimal(soft) ** 2
                w = Decimal(mu[j]) / (d2 * d2.sqrt())
                terms.append([w * x for x in d])
        out.extend(
            (
                3 * i + c,
                sum((t[c] for t in terms), Decimal(0)),
                sum((abs(t[c]) for t in terms), Decimal(0)),
            )
            for c in range(3)
        )
    return out


def main() -> None:
    """Draw fresh inputs, evaluate the oracle and write the tsv."""
    rng = Lcg(20261206)
    known = fixture_numbers()

    def flat_(xs: list[list[float]]) -> list[float]:
        return list(chain.from_iterable(xs))

    try:
        mp_version = str(importlib.import_module("mpmath").__version__)
    except ImportError:
        mp_version = "SKIPPED(decimal-60 used)"
    rows: list[Row] = []
    for ty in ("f64", "f32"):

        def r(lo: float, hi: float, ty: str = ty) -> float:
            return to_type(lo + (hi - lo) * rng.random(), ty)

        for k in range(5):
            n = 3 + k % 3
            mu = [r(0.1, 3.0) for _ in range(n)]
            pos = [[r(-7.3, 7.3) for _ in range(3)] for _ in range(n)]
            vel = [[r(-1.9, 1.9) for _ in range(3)] for _ in range(n)]
            soft = r(0.0, 0.2) if k else 0.0
            # hill_radius: main range, near e = 0, near e = 1
            e = to_type([0.37, 1e-6, 0.999][k % 3] * (1 + 0.001 * rng.random()), ty)
            a, mb, mc = r(0.5, 30.0), r(1e-6, 1e-3), r(0.5, 2.0)
            cases = [
                ("momentum", [n, *mu, *flat_(vel)], momentum(mu, vel)),
                (
                    "energy",
                    [n, soft, *mu, *flat_(pos), *flat_(vel)],
                    energy(mu, pos, vel, soft),
                ),
                ("hill_radius", [a, e, mb, mc], hill(a, e, mb, mc)),
                (
                    "angular_momentum",
                    [n, *mu, *flat_(pos), *flat_(vel)],
                    angular(mu, pos, vel),
                ),
                (
                    "center_of_mass",
                    [n, *mu, *flat_(pos), *flat_(vel)],
                    com(mu, pos, vel),
                ),
                ("min_free_fall_time", [n, *mu, *flat_(pos)], free_fall(mu, pos)),
                (
                    "min_crossing_time",
                    [n, *flat_(pos), *flat_(vel)],
                    crossing(pos, vel),
                ),
                (
                    "accelerations",
                    [n, soft, *mu, *flat_(pos)],
                    accel(mu, pos, soft),
                ),
            ]
            for name, inputs, outs in cases:
                text = " ".join(fmt(x) for x in inputs)
                rows.extend((name, ty, text, idx, fmt(o), fmt(s)) for idx, o, s in outs)
    clash = [x for x in rows if all(float(t) in known for t in x[2].split()[2:])]
    if clash:
        sys.exit(f"input row equals a fixture row: {clash[0]!r}")
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp_version} upstream none\n"
    cols = "function\ttype\tinputs\tindex\toracle\tscale\tupstream\n"
    body = "".join("\t".join(map(str, x)) + "\t-\n" for x in rows)
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(head + cols + body)
    sys.stdout.write(f"wrote {len(rows)} rows\n")


if __name__ == "__main__":
    main()
