"""Write tests/data/units.tsv: the mpmath 60-digit Henon scaling of a system, without the crate."""

from __future__ import annotations

import itertools
import pathlib

import mpmath

N = 12


def main() -> None:
    """Write 12 bodies (mu pos vel), the scaled bodies, and a last row: mass length time."""
    unit = ((k * k * 0.6180339887498949) % 1.0 for k in itertools.count(1))
    mu = [0.5 + next(unit) for _ in range(N)]
    pos = [[4 * next(unit) - 1 for _ in range(3)] for _ in range(N)]
    vel = [[0.3 * (next(unit) - 0.5) for _ in range(3)] for _ in range(N)]
    mpmath.mp.dps = 60
    m = [mpmath.mpf(x) for x in mu]
    total = mpmath.fsum(m)
    com = [mpmath.fsum(m[i] * mpmath.mpf(pos[i][c]) for i in range(N)) / total for c in range(3)]
    cov = [mpmath.fsum(m[i] * mpmath.mpf(vel[i][c]) for i in range(N)) / total for c in range(3)]
    r = [[mpmath.mpf(pos[i][c]) - com[c] for c in range(3)] for i in range(N)]
    v = [[mpmath.mpf(vel[i][c]) - cov[c] for c in range(3)] for i in range(N)]
    kin = mpmath.fsum(m[i] * mpmath.fsum(x**2 for x in v[i]) / 2 for i in range(N))
    pot = mpmath.fsum(
        m[i] * m[j] / mpmath.sqrt(mpmath.fsum((r[i][c] - r[j][c]) ** 2 for c in range(3)))
        for i in range(N)
        for j in range(i + 1, N)
    )
    energy = kin - pot
    length = -(total**2) / (4 * energy)
    time = mpmath.sqrt(length**3 / total)
    head = f"# gen_units.py, mpmath {mpmath.__version__}; columns: mu x y z vx vy vz, then the"
    head += " scaled mu x y z vx vy vz; last row: mass length time"
    lines = [head]
    for i in range(N):
        out = [m[i] / total, *(x / length for x in r[i]), *(x * time / length for x in v[i])]
        lines.append("\t".join(repr(x) for x in (mu[i], *pos[i], *vel[i], *map(float, out))))
    lines.append("\t".join(repr(float(x)) for x in (total, length, time)))
    out_path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/units.tsv"
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
