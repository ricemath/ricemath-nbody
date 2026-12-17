"""Generate the hybrid integrator reference: Newton's equations by RK4 in mpmath, no Rust calls."""

from __future__ import annotations

import math
from pathlib import Path

from mpmath import mp, mpf, sqrt

ROOT = Path(__file__).resolve().parents[2]
MASSES = (1.0, 1e-5, 1e-5)
RADII = (1.0, 1.02)
ANGLES = (0.0, 0.1)
END = 6.0


def initial() -> list:
    """Return x, y, vx, vy of each body: two close circular orbits around body 0."""
    state = [[0.0, 0.0, 0.0, 0.0]]
    for mass, radius, angle in zip(MASSES[1:], RADII, ANGLES, strict=True):
        speed = math.sqrt((MASSES[0] + mass) / radius)
        state.append([radius * math.cos(angle), radius * math.sin(angle),
                      -speed * math.sin(angle), speed * math.cos(angle)])
    return state


def rhs(mu: list, s: list) -> list:
    """Return the time derivative of the state."""
    out = [[b[2], b[3], mpf(0), mpf(0)] for b in s]
    for i in range(len(s)):
        for j in range(i + 1, len(s)):
            dx, dy = s[j][0] - s[i][0], s[j][1] - s[i][1]
            r2 = dx * dx + dy * dy
            f = 1 / (r2 * sqrt(r2))
            out[i][2] += mu[j] * dx * f
            out[i][3] += mu[j] * dy * f
            out[j][2] -= mu[i] * dx * f
            out[j][3] -= mu[i] * dy * f
    return out


def axpy(s: list, h: object, k: list) -> list:
    """Return s + h k."""
    return [[a + h * b for a, b in zip(x, y, strict=True)] for x, y in zip(s, k, strict=True)]


def rk4(mu: list, s: list, steps: int) -> tuple:
    """Integrate to END; also return the smallest distance of bodies 1 and 2."""
    h = mpf(END) / steps
    closest = mpf(10)
    for _ in range(steps):
        a = rhs(mu, s)
        b = rhs(mu, axpy(s, h / 2, a))
        c = rhs(mu, axpy(s, h / 2, b))
        d = rhs(mu, axpy(s, h, c))
        total = axpy(axpy(axpy(a, 2, b), 2, c), 1, d)
        s = axpy(s, h / 6, total)
        closest = min(closest, sqrt((s[1][0] - s[2][0]) ** 2 + (s[1][1] - s[2][1]) ** 2))
    return s, closest


def main() -> None:
    """Write the reference file; two step counts must agree."""
    mp.dps = 25
    mu = [mpf(m) for m in MASSES]
    start = [[mpf(x) for x in b] for b in initial()]
    coarse, _ = rk4(mu, start, 3000)
    fine, closest = rk4(mu, start, 6000)
    bodies = zip(coarse, fine, strict=True)
    gap = max(abs(a - b) for x, y in bodies for a, b in zip(x, y, strict=True))
    assert gap < mpf("1e-11"), gap
    lines = [
        "# gen_hybrid.py: RK4 of Newton's equations in mpmath, 25 digits, 6000 steps.",
        f"# agreement with 3000 steps: {float(gap):.1e}; closest 1-2: {float(closest):.4f}",
        "# body mu x0 y0 vx0 vy0 x y vx vy (at t = 6)",
    ]
    for i, (m, a, b) in enumerate(zip(MASSES, initial(), fine, strict=True)):
        lines.append("\t".join([str(i), repr(m), *map(repr, a), *(repr(float(x)) for x in b)]))
    (ROOT / "tests/data/hybrid.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
