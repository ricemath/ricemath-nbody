"""Write tests/data/tree.tsv: the mpmath 60-digit direct pair sum, without the crate."""

from __future__ import annotations

import itertools
import pathlib

import formulas
import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main() -> None:
    """Write 48 bodies, a wide cloud and a far tight cluster, at softening 0.05."""
    # A fixed low-discrepancy sequence in [0, 1): the fractions of k^2 times the golden ratio.
    unit = ((k * k * 0.6180339887498949) % 1.0 for k in itertools.count(1))
    mu, pos = [], []
    for i in range(48):
        scale, shift = (1.0, 0.0) if i % 3 else (0.1, 4.0)
        mu.append(0.1 + 0.9 * next(unit))
        pos.append([shift + scale * (2 * next(unit) - 1) for _ in range(3)])
    with mpmath.workdps(60):
        exact = [[mpmath.mpf(x) for x in p] for p in pos]
        acc = formulas.s_accelerations(list(map(mpmath.mpf, mu)), exact, mpmath.mpf(0.05))
    lines = [f"# gen_tree.py, mpmath {mpmath.__version__}; columns: mu x y z ax ay az"]
    for m, p, a in zip(mu, pos, acc, strict=True):
        lines.append("\t".join(repr(v) for v in (m, *p, *map(float, a))))
    (ROOT / "tests" / "data" / "tree.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
