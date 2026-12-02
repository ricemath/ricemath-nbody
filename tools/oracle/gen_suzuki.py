"""Generate Suzuki O/X reference rows; never reads fixtures or calls Rust."""

from __future__ import annotations

import argparse
import copy
import importlib
import pathlib
import platform
import sys
from typing import TYPE_CHECKING

import mpmath
import numpy as np
import scipy
from mpmath import mp, mpf
from scipy.integrate import solve_ivp

if TYPE_CHECKING:
    from typing import Any

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
gf = importlib.import_module("gen_fixtures")
fm = importlib.import_module("formulas")
SYSTEMS = copy.deepcopy(gf.SYSTEMS)


def weights(order: int) -> list[mpf]:
    """Build exact fractal weights at the current mpmath precision."""
    result = [mpf(1)]
    for lower in range(2, order, 2):
        p = 1 / (4 - mpf(4) ** (mpf(1) / (lower + 1)))
        result = [a * b for a in (p, p, 1 - 4 * p, p, p) for b in result]
    return result


def period(mu: list, pos: list, soft: float) -> float:
    """Use the shortest softened circular pair period, or unit time for a free body."""
    periods = [2 * np.pi * ((sum((a - b) ** 2 for a, b in zip(pos[i], pos[j],
               strict=True)) + soft**2) ** 1.5 / (mu[i] + mu[j])) ** 0.5
               for i in range(len(mu)) for j in range(i + 1, len(mu))
               if mu[i] + mu[j] > 0]
    return min(periods, default=1.0)


def cross_check(system: tuple, soft: float, time: float) -> list:
    """Integrate the continuous equations with DOP853 at rtol 1e-13."""
    mu, pos, vel = system
    n = len(mu)
    if time == 0:
        return gf.flat(pos, vel)

    def rhs(_time: float, y: np.ndarray) -> np.ndarray:
        return np.concatenate([y[3 * n:], fm.x_accelerations(
            mu, y[:3 * n].reshape(n, 3), soft).ravel()])

    sol = solve_ivp(rhs, (0, time), np.array(pos + vel).ravel(), method="DOP853",
                    rtol=1e-13, atol=1e-15)
    assert sol.success, sol.message
    y = sol.y[:, -1]
    return gf.flat(y[:3 * n].reshape(n, 3), y[3 * n:].reshape(n, 3))


def add_case(g: Any, order: int, name: str, args: tuple) -> None:
    """Measure the float model against a 60-digit composition."""
    soft, dt, steps = args
    soft, dt = gf.rnd(soft, g.typ), gf.rnd(dt, g.typ)
    mu, pos, vel = gf.system_in(name, g.typ)
    exact = weights(order)
    rounded = [float(w) for w in exact]

    def run(ar: Any, w: list) -> list:
        mmu, p, v = (gf.conv(ar, a) for a in (mu, pos, vel))
        if dt != 0 and steps != 0:
            fm.compose(ar, w, mmu, p, v, ar.c(soft), ar.c(dt), steps)
        return gf.flat(p, v)

    oracle = run(fm.MP, exact)
    rscale = max([abs(x) for b in pos for x in b] +
                 [abs(x) for i, x in enumerate(oracle) if i % 6 < 3])
    vscale = max([abs(x) for b in vel for x in b] +
                 [abs(x) for i, x in enumerate(oracle) if i % 6 >= 3])
    scale = [mpf(x) for _ in mu for x in [rscale] * 3 + [vscale] * 3]
    g.values(f"suzuki{order}", f"{name}_s{soft}_h{dt}_n{steps}",
             f"{soft!r},{dt!r},{steps}", name, oracle, scale,
             lambda: run(g.ar, rounded), None, cross_check((mu, pos, vel), soft, dt * steps),
             0.05)


def generate(typ: str, date: str) -> None:
    """Write both compositions, their input errors, and self-contained inputs."""
    g = gf.Gen(typ)
    cases = [("kepler", 0.0), ("binary", 0.0), ("pythagorean", 0.0),
             ("planets", 0.0), ("far6" if typ == "f64" else "far3", 0.0),
             ("close", 0.01), ("single", 0.0), ("chain5", 0.0)]
    for order in (4, 6):
        for name, soft in cases:
            mu, pos, _ = gf.system_in(name, typ)
            for divisor in (50, 200):
                for steps in (1, 10, 100):
                    add_case(g, order, name, (soft, period(mu, pos, soft) / divisor, steps))
        for args in [(0.0, -0.01, 10), (0.0, 0.0, 10), (0.0, 0.01, 0)]:
            add_case(g, order, "kepler", args)
        add_case(g, order, "coincident", (0.1, 0.001, 10))
        fn = f"suzuki{order}"
        gf.common_errors(g, fn, with_vel=True, with_acc=True, args="0.0,0.01,1")
        for case, args, error in [("bad_soft", "-1.0,0.01,1", "InvalidInput:softening"),
                                  ("nan_soft", "nan,0.01,1", "InvalidInput:softening"),
                                  ("nan_dt", "0.0,nan,1", "InvalidInput:dt"),
                                  ("inf_dt", "0.0,inf,1", "InvalidInput:dt")]:
            g.error(fn, case, args, "kepler", error)
        g.error(fn, "coincident", "0.0,0.01,1", "coincident", "NoValue")
    header = [f"# generator: tools/oracle/gen_suzuki.py 1.0; date {date}",
              f"# python {platform.python_version()}; mpmath {mpmath.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}",
              f"# type {typ}; O: mpmath {mp.dps} digits, exact fractal weights, rounded inputs",
              "# bound: |y-o| <= k eps scale; eps=2^-52 (f64), 2^-23 (f32)",
              "# scale: maximum absolute position/velocity component at start and end",
              "# k: power of two >= 4 worst float-model error/(eps scale), minimum 16",
              "# float model: formulas.py merged DKD with f64 weights rounded to type",
              "# X: solve_ivp DOP853 rtol=1e-13 atol=1e-15; omit if |x-o| > 0.05 scale",
              "# X bound: |y-x| <= k eps scale + |x-o|; errors: InvalidInput:<name>, NoValue",
              "# args: softening,dt,steps; result per body: x,y,z,vx,vy,vz",
              "# dt: shortest softened pair period / 50 or / 200; free body period = 1"]
    for order in (4, 6):
        header.append(f"# suzuki{order} weights: " + ",".join(mp.nstr(w, 60)
                                                              for w in weights(order)))
    for name, bodies in SYSTEMS.items():
        header.append(f"# system\t{name}\t" + ",".join(
            repr(x) for m, p, v in bodies for x in [m, *p, *v]))
    suffix = "_f32" if typ == "f32" else ""
    path = ROOT / "tests" / "data" / f"suzuki{suffix}.tsv"
    path.write_text("\n".join(header + ["\t".join(gf.COLUMNS)] +
                              ["\t".join(row) for row in g.rows]) + "\n", encoding="utf-8")
    print(f"{path.name}: {len(g.rows)} rows")


def main() -> None:
    """Generate both precisions with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.dps = 60
    for typ in ("f64", "f32"):
        generate(typ, args.date)


if __name__ == "__main__":
    main()
