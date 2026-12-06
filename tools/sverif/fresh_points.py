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

    def uniform(self, lo: float, hi: float) -> float:
        """Return a number in [lo, hi)."""
        return lo + (hi - lo) * self.random()


def dec(x: float) -> Decimal:
    """Exact Decimal of a float."""
    return Decimal(x)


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


def mpmath_version() -> str:
    """Return the mpmath version, or a SKIPPED note when mpmath is missing."""
    try:
        module = importlib.import_module("mpmath")
    except ImportError:
        return "SKIPPED(decimal-60 used)"
    return str(module.__version__)


def cbrt(x: Decimal) -> Decimal:
    """Cube root at 60 digits."""
    return (x.ln() / 3).exp()


def momentum(
    mu: list[float], vel: list[list[float]]
) -> list[tuple[int, Decimal, Decimal]]:
    """Per component: total momentum and the sum of the absolute terms."""
    rows = []
    for c in range(3):
        terms = [dec(m) * dec(v[c]) for m, v in zip(mu, vel, strict=True)]
        rows.append(
            (c, sum(terms, Decimal(0)), sum((abs(t) for t in terms), Decimal(0)))
        )
    return rows


def energy(
    mu: list[float], pos: list[list[float]], vel: list[list[float]], soft: float
) -> list[tuple[int, Decimal, Decimal]]:
    """Kinetic minus softened potential, with scale kinetic plus potential."""
    kin = (
        sum(
            (
                dec(m) * sum((dec(x) * dec(x) for x in v), Decimal(0))
                for m, v in zip(mu, vel, strict=True)
            ),
            Decimal(0),
        )
        / 2
    )
    pot = Decimal(0)
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            d2 = sum(
                ((dec(pos[j][c]) - dec(pos[i][c])) ** 2 for c in range(3)), Decimal(0)
            )
            pot += dec(mu[i]) * dec(mu[j]) / (d2 + dec(soft) ** 2).sqrt()
    return [(0, kin - pot, kin + pot)]


def hill(
    a: float, e: float, mb: float, mc: float
) -> list[tuple[int, Decimal, Decimal]]:
    """Hill radius a (1 - e) cbrt(mb / (3 mc))."""
    v = dec(a) * (1 - dec(e)) * cbrt(dec(mb) / (3 * dec(mc)))
    return [(0, v, abs(v))]


def flat(xs: list[list[float]]) -> list[float]:
    """Flatten a list of 3-vectors."""
    return list(chain.from_iterable(xs))


def main() -> None:
    """Draw fresh inputs, evaluate the oracle and write the tsv."""
    rng = Lcg(20261206)
    known = fixture_numbers()
    rows: list[Row] = []
    for ty in ("f64", "f32"):

        def r(lo: float, hi: float, ty: str = ty) -> float:
            return to_type(rng.uniform(lo, hi), ty)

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
                ("momentum", [n, *mu, *flat(vel)], momentum(mu, vel)),
                (
                    "energy",
                    [n, soft, *mu, *flat(pos), *flat(vel)],
                    energy(mu, pos, vel, soft),
                ),
                ("hill_radius", [a, e, mb, mc], hill(a, e, mb, mc)),
            ]
            for name, inputs, outs in cases:
                text = " ".join(fmt(x) for x in inputs)
                rows.extend((name, ty, text, idx, fmt(o), fmt(s)) for idx, o, s in outs)
    clash = [x for x in rows if all(float(t) in known for t in x[2].split()[2:])]
    if clash:
        sys.exit(f"input row equals a fixture row: {clash[0]!r}")
    head = (
        f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mpmath_version()} "
        "upstream none\n"
    )
    cols = "function\ttype\tinputs\tindex\toracle\tscale\tupstream\n"
    body = "".join("\t".join(map(str, x)) + "\t-\n" for x in rows)
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(head + cols + body)
    sys.stdout.write(f"wrote {len(rows)} rows\n")


if __name__ == "__main__":
    main()
