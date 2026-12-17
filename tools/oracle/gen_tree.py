"""Write tests/data/tree.tsv: direct pair sums in mpmath at 60 digits.

Run: python3 tools/oracle/gen_tree.py. The values do not use the crate.
"""

from __future__ import annotations

import hashlib
import pathlib

import formulas
import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOFTENING = 0.05


def uniform(key: str, low: float, high: float) -> float:
    """Return a fixed value in [low, high) from the sha256 of the key."""
    word = int.from_bytes(hashlib.sha256(key.encode()).digest()[:6], "big")
    return low + (high - low) * word / 2**48


def main() -> None:
    """Write the data file: a wide cloud and a far tight cluster of 48 bodies."""
    mu, pos = [], []
    for i in range(48):
        scale, shift = (1.0, 0.0) if i % 3 else (0.1, 4.0)
        pos.append([uniform(f"x{i}.{c}", -scale, scale) + shift for c in range(3)])
        mu.append(uniform(f"mu{i}", 0.1, 1.0))
    with mpmath.workdps(60):
        acc = formulas.s_accelerations(
            [mpmath.mpf(m) for m in mu],
            [[mpmath.mpf(x) for x in p] for p in pos],
            mpmath.mpf(SOFTENING),
        )
    lines = [
        f"# gen_tree.py, mpmath {mpmath.__version__}, 60 digits, direct pair sum",
        f"# softening {SOFTENING!r}; columns: mu x y z ax ay az",
    ]
    for m, p, a in zip(mu, pos, acc, strict=True):
        lines.append("\t".join(repr(v) for v in [m, *p, *map(float, a)]))
    (ROOT / "tests" / "data" / "tree.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
