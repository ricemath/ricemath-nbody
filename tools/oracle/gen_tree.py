"""Write tests/data/tree.tsv: direct pair sums in mpmath at 60 digits.

Run: python3 tools/oracle/gen_tree.py. The values do not use the crate.
"""

from __future__ import annotations

import hashlib
import pathlib

import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIGITS = 60
SOFTENING = 0.05
BODIES = 48


def uniform(key: str, low: float, high: float) -> float:
    """Return a fixed value in [low, high) from the sha256 of the key."""
    word = int.from_bytes(hashlib.sha256(key.encode()).digest()[:6], "big")
    return low + (high - low) * word / 2**48


def system() -> list[tuple[float, list[float]]]:
    """Return a deterministic system: a wide cloud and a far tight cluster."""
    bodies = []
    for i in range(BODIES):
        scale, shift = (1.0, 0.0) if i % 3 else (0.1, 4.0)
        pos = [uniform(f"x{i}.{c}", -scale, scale) + shift for c in range(3)]
        bodies.append((uniform(f"mu{i}", 0.1, 1.0), pos))
    return bodies


def direct(bodies: list[tuple[float, list[float]]], i: int) -> list[mpmath.mpf]:
    """Return the softened direct-sum acceleration of body i."""
    total = [mpmath.mpf(0)] * 3
    for j, (mu, pos) in enumerate(bodies):
        if j == i:
            continue
        d = [mpmath.mpf(b) - mpmath.mpf(a) for a, b in zip(bodies[i][1], pos, strict=True)]
        d2 = mpmath.fsum(x * x for x in d) + mpmath.mpf(SOFTENING) ** 2
        f = mpmath.mpf(mu) / (d2 * mpmath.sqrt(d2))
        total = [t + f * x for t, x in zip(total, d, strict=True)]
    return total


def main() -> None:
    """Write the data file."""
    mpmath.mp.dps = DIGITS
    bodies = system()
    lines = [
        f"# gen_tree.py, mpmath {mpmath.__version__}, {DIGITS} digits, direct pair sum",
        f"# softening {SOFTENING!r}; columns: mu x y z ax ay az",
    ]
    for i, (mu, pos) in enumerate(bodies):
        values = [mu, *pos, *(float(a) for a in direct(bodies, i))]
        lines.append("\t".join(repr(v) for v in values))
    path = ROOT / "tests" / "data" / "tree.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
