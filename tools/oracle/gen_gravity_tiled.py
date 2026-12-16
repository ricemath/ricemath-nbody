"""Generate the tiled pair sum reference: the full double sum in mpmath, no Rust calls."""

from __future__ import annotations

from pathlib import Path

from mpmath import mp, mpf, sqrt

ROOT = Path(__file__).resolve().parents[2]
SIZES = (2, 5, 17)
SOFTENINGS = (0.0, 0.125)


def system(n: int) -> list:
    """Return mu, x, y, z of each body: distinct dyadic values, exact in f32 and f64."""
    return [((1 + (3 * i) % 7) / 4, ((37 * i) % 64 - 32) / 16,
             ((11 * i * i + 5) % 64 - 32) / 16, (i - n // 2) / 8) for i in range(n)]


def field(bodies: list, softening: float) -> list:
    """Return per body the acceleration and the sum of the term lengths (the error scale)."""
    rows = []
    for i, (_, *target) in enumerate(bodies):
        acc = [mpf(0)] * 3
        scale = mpf(0)
        for j, (mu, *source) in enumerate(bodies):
            if i == j:
                continue
            d = [mpf(s) - mpf(t) for s, t in zip(source, target, strict=True)]
            d2 = sum(c * c for c in d) + mpf(softening) ** 2
            f = mpf(mu) / (d2 * sqrt(d2))
            acc = [a + f * c for a, c in zip(acc, d, strict=True)]
            scale += f * sqrt(sum(c * c for c in d))
        rows.append([*acc, scale])
    return rows


def main() -> None:
    """Write tests/data/gravity_tiled.tsv."""
    mp.dps = 60
    lines = ["# Made by tools/oracle/gen_gravity_tiled.py (mpmath, 60 digits). Do not edit.",
             "# case n softening mu x y z ax ay az scale"]
    case = 0
    for n in SIZES:
        bodies = system(n)
        for softening in SOFTENINGS:
            for body, ref in zip(bodies, field(bodies, softening), strict=True):
                values = [softening, *body, *(float(v) for v in ref)]
                lines.append("\t".join([str(case), str(n), *(repr(float(v)) for v in values)]))
            case += 1
    path = ROOT / "tests" / "data" / "gravity_tiled.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
