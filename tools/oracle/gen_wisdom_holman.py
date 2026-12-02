"""Generate Wisdom-Holman references without calling Rust or reading package sources."""

from __future__ import annotations

import argparse
import importlib.util
import math
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import solve_ivp

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "kepler_reference", Path(__file__).with_name("gen_kepler_drift.py"))
assert SPEC is not None
assert SPEC.loader is not None
kd = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(kd)
fm = kd.fm
mp.mp.dps = 60


def mapping(mu: list, states: tuple, dt: object, steps: int, typ: object) -> list:
    """Evaluate the split map at 60 digits or in the formulas.py float arithmetic."""
    p, v = states
    ar = fm.MP if typ is mp else (fm.F32 if typ is np.float32 else fm.F64)
    state = fm.to_jacobi(ar, mu, p, v)
    jp, jv = [s[:3] for s in state], [s[3:] for s in state]
    gm, mass = [ar.c(0)], mu[0]
    for m in mu[1:]:
        previous = mass
        mass = mass + m
        gm.append(mu[0]*mass/previous)
    for _ in range(steps):
        for phase in range(2):
            cart = fm.from_jacobi(ar, mu, jp, jv)
            pos = [s[:3] for s in cart]
            acc = fm.accelerations(ar, mu, pos, ar.c(0))
            ja = fm.to_jacobi(ar, mu, acc, acc)
            for i in range(1, len(mu)):
                radius = ar.sqrt(fm.dot(jp[i], jp[i]))
                factor = gm[i]/(radius*radius*radius)
                a = [ja[i][c]+factor*jp[i][c] for c in range(3)]
                jv[i] = [jv[i][c]+(dt*ar.c(0.5))*a[c] for c in range(3)]
            if phase == 0:
                jp[0] = [x+dt*y for x, y in zip(jp[0], jv[0], strict=True)]
                for i in range(1, len(mu)):
                    out = kd.universal([gm[i], *jp[i], *jv[i], dt], typ)
                    jp[i], jv[i] = out[:3], out[3:]
    return [x for s in fm.from_jacobi(ar, mu, jp, jv) for x in s]


def independent(mu: list, p: list, v: list, duration: float) -> list:
    """Route X integrates the Cartesian equations with independent vector forces."""
    masses = np.array(mu, dtype=float)
    n = len(mu)

    def rhs(_time: float, state: np.ndarray) -> np.ndarray:
        pos, vel = state[:3*n].reshape(n, 3), state[3*n:].reshape(n, 3)
        delta = pos[None, :, :] - pos[:, None, :]
        distance = np.sum(delta*delta, axis=2)
        np.fill_diagonal(distance, np.inf)
        force = np.sum(delta*(masses[None, :]/distance**1.5)[:, :, None], axis=1)
        return np.concatenate((vel.ravel(), force.ravel()))

    initial = np.array([*np.ravel(p), *np.ravel(v)], dtype=float)
    sol = solve_ivp(rhs, (0, duration), initial, method="DOP853", rtol=1e-13, atol=1e-15)
    assert sol.success
    final = sol.y[:, -1]
    return np.concatenate((final[:3*n].reshape(n, 3),
                           final[3*n:].reshape(n, 3)), axis=1).ravel().tolist()


def systems() -> list:
    """Construct deterministic hierarchical systems from orbital scales."""
    out = []
    for name, masses, radii in [
        ("giants", [1, 0.001, 0.0003], [1, 1.84]),
        ("five_planets", [1, 1e-5, 2e-5, 3e-5, 4e-5, 5e-5], [1, 1.7, 2.8, 4.5, 7]),
        ("binary_particle", [1, 0.1, 0], [1, 8]),
        ("one_planet", [1, 0.001], [1]),
    ]:
        p, v = [[0., 0., 0.]], [[0., 0., 0.]]
        for i, radius in enumerate(radii):
            angle = i*0.7
            p.append([radius*math.cos(angle), radius*math.sin(angle), 0.])
            speed = math.sqrt((masses[0]+masses[i+1])/radius)
            v.append([-speed*math.sin(angle), speed*math.cos(angle), 0.])
        out.append((name, masses, p, v))
    return out


def encode(values: list) -> str:
    """Serialize rounded inputs and independent reference values."""
    return ",".join(str(float(x)) for x in np.ravel(values))


def generate(typ: object, date: str) -> None:
    """Emit complete states, measured float bounds and named input failures."""
    eps = float(np.finfo(typ).eps)
    rows = []
    for name, masses, positions, velocities in systems():
        mu = list(map(typ, masses))
        p, v = [list(map(typ, s)) for s in positions], [list(map(typ, s)) for s in velocities]
        for denominator, steps in [(20, 1), (50, 10), (100, 1000), (20, 0), (-50, 10)]:
            dt = typ(2*math.pi/math.sqrt(1+masses[1])/denominator)
            o = mapping(list(map(mp.mpf, map(float, mu))),
                        ([[mp.mpf(float(x)) for x in s] for s in p],
                         [[mp.mpf(float(x)) for x in s] for s in v]),
                        mp.mpf(float(dt)), steps, mp)
            model = mapping(mu, (p, v), dt, steps, typ)
            scale = max(1., *map(abs, map(float, o)), *map(abs, np.ravel(p)),
                        *map(abs, np.ravel(v)))
            k = max(64., 8*max(float(abs(mp.mpf(float(y))-z))
                              for y, z in zip(model, o, strict=True))/(eps*scale))
            x = independent(mu, p, v, float(dt)*steps) if steps else [
                float(z) for pp, vv in zip(p, v, strict=True) for z in [*pp, *vv]]
            discrepancy = max(abs(float(y)-z) for y, z in zip(o, x, strict=True))/scale
            assert discrepancy < 0.05, (name, discrepancy)
            rows.append([f"{name}_{denominator}_{steps}", encode(mu), encode(p), encode(v),
                         str(float(dt)), str(steps), "-", encode(o), str(scale), str(k), encode(x)])
        print(f"{typ.__name__}: {name} complete", flush=True)
    for case, error in [
        ("empty", "InvalidInput:mu"), ("negative_mu", "InvalidInput:mu"),
        ("nan_mu", "InvalidInput:mu"), ("central_zero", "InvalidInput:mu"),
        ("short_pos", "InvalidInput:pos"), ("nan_pos", "InvalidInput:pos"),
        ("short_vel", "InvalidInput:vel"), ("nan_vel", "InvalidInput:vel"),
        ("short_acc", "InvalidInput:acc"), ("nan_dt", "InvalidInput:dt"),
        ("short_jpos", "InvalidInput:jpos"), ("short_jvel", "InvalidInput:jvel"),
        ("collision", "NoValue"), ("inner_zero", "NoValue"), ("overflow", "NoValue"),
    ]:
        rows.append([case, "-", "-", "-", "-", "-", error, "-", "-", "-", "-"])
    suffix = "_f32" if typ is np.float32 else ""
    header = (f"# gen_wisdom_holman.py v1; date {date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
              "# O: 60 digits; X: Cartesian DOP853 rtol=1e-13 atol=1e-15.\n"
              "# Bound: |y-o| <= k eps scale, scale=max(1, input/output coordinates); "
              "k=max(64,8*float-model-error/(eps*scale)). No Rust calls.\n"
              "# States: body-major x,y,z,vx,vy,vz; error cases mutate the test baseline.\n"
              "function\tcase\tmu\tpos\tvel\tdt\tsteps\terror\to\tscale\tk\tx\n")
    (ROOT / f"tests/data/wisdom_holman{suffix}.tsv").write_text(
        header + "\n".join("wisdom_holman\t" + "\t".join(row) for row in rows) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dtype in (np.float64, np.float32):
        generate(dtype, args.date)
