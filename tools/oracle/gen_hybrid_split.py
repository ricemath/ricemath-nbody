"""Generate no-encounter democratic-heliocentric split maps, independent of Rust.

Definition: src/hybrid.rs module Hamiltonian. This is a split-map reference, not
an exact Cartesian trajectory. Kepler motion uses the independent eccentric-anomaly
route; no formulas.py or production code is called.
"""

import platform
import runpy
import struct
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from tools.sverif.split_routes import Scalar

ROOT = Path(__file__).resolve().parents[2]
ellipse = runpy.run_path(str(ROOT / "tools/sverif/split_routes.py"))["ellipse"]
mp.mp.dps = 60


def advance(mu: list, pos: list, vel: list, dt: "Scalar", steps: int) -> list:
    """Far-pair kick, central-momentum drift, Kepler drift, reverse outer stages."""
    mass = sum(mu)
    com = [sum(m * p[c] for m, p in zip(mu, pos, strict=True)) / mass for c in range(3)]
    cv = [sum(m * v[c] for m, v in zip(mu, vel, strict=True)) / mass for c in range(3)]
    q = [[p[c] - pos[0][c] for c in range(3)] for p in pos[1:]]
    w = [[v[c] - cv[c] for c in range(3)] for v in vel[1:]]
    for _ in range(steps):
        for phase in range(2):
            _pair_kick(mu[1:], q, w, dt / 2)
            shift = [dt / (2 * mu[0]) * sum(m * v[c] for m, v in
                     zip(mu[1:], w, strict=True)) for c in range(3)]
            q = [[p[c] + shift[c] for c in range(3)] for p in q]
            if phase == 0:
                maps = [ellipse(mu[0], p, v, dt) for p, v in zip(q, w, strict=True)]
                q, w = [p for p, _ in maps], [v for _, v in maps]
        com = [p + dt * v for p, v in zip(com, cv, strict=True)]
    origin = [com[c] - sum(m * p[c] for m, p in zip(mu[1:], q, strict=True)) / mass
              for c in range(3)]
    sun_v = [cv[c] - sum(m * v[c] for m, v in zip(mu[1:], w, strict=True)) / mu[0]
             for c in range(3)]
    pos = [origin, *[[p[c] + origin[c] for c in range(3)] for p in q]]
    vel = [sun_v, *[[v[c] + cv[c] for c in range(3)] for v in w]]
    return [x for p, v in zip(pos, vel, strict=True) for x in (*p, *v)]


def _pair_kick(mu: list, q: list, w: list, half: "Scalar") -> None:
    """Directed full sum for the noncentral pair potential."""
    for i, p in enumerate(q):
        for j, other in enumerate(q):
            if i != j:
                d = [b - a for a, b in zip(p, other, strict=True)]
                r = mp.norm(d)
                for c in range(3):
                    w[i][c] += half * mu[j] * d[c] / r**3


def generate() -> None:
    """Emit type-rounded inputs and independent states for signed and zero steps."""
    rows = [(f"# gen_hybrid_split.py v1; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; 60 digits; eccentric-anomaly split map"),
            "# Bound 256 eps scale: three bodies, at most four steps; scale=max(1, input, output).",
            "type\tdt\tsteps\tinputs\toutput\tscale"]
    for ty in ("f32", "f64"):
        values = [1, 1/256, 1/512, 0, 0, 0, 1, 0, 0, 0, 2, 0,
                  0, 0, 0, 0, 7/8, 0, -5/8, 0, 0]
        rounded = [struct.unpack("f", struct.pack("f", x))[0] if ty == "f32" else x
                   for x in values]
        x = list(map(mp.mpf, rounded))
        mu = x[:3]
        pos, vel = ([x[k:k+3] for k in range(a, a+9, 3)] for a in (3, 12))
        for h, steps in ((1/16, 1), (1/16, 4), (-1/16, 4), (0, 1), (1/16, 0)):
            out = advance(mu, pos, vel, mp.mpf(h), steps)
            scale = max(mp.mpf(1), *map(abs, x), *map(abs, out))
            rows.append("\t".join((ty, str(h), str(steps),
                         " ".join(map(str, rounded)), " ".join(map(str, out)), str(scale))))
    (ROOT / "tests/sverif/generated/hybrid_split.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    generate()
