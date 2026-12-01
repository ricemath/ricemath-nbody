"""Generate independent Kepler references and numpy rounding bounds; no Rust calls."""

from __future__ import annotations

import argparse
import importlib.util
import math
import platform
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.integrate import solve_ivp

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("formulas", Path(__file__).with_name("formulas.py"))
assert SPEC is not None
assert SPEC.loader is not None
fm = importlib.util.module_from_spec(SPEC)
# Register before executing the dataclass declarations in the existing arithmetic module.
sys.modules[SPEC.name] = fm
SPEC.loader.exec_module(fm)
mp.mp.dps = 60


def stumpff(z: object, api: object) -> tuple[object, object]:
    """Evaluate C and S with the specified operation order."""
    c = api.mpf if api is mp else api
    if abs(z) < c(0.1):
        cc, ss = c(0.5), c(1) / c(6)
        dc, ds = cc, ss
        for k in range(1, 13):
            dc = -dc * z / c((2*k+1)*(2*k+2))
            ds = -ds * z / c((2*k+2)*(2*k+3))
            cc, ss = cc + dc, ss + ds
        return cc, ss
    q = api.sqrt(abs(z)) if api is mp else np.sqrt(abs(z))
    cos, sin = (mp.cos, mp.sin) if api is mp else (np.cos, np.sin)
    cosh, sinh = (mp.cosh, mp.sinh) if api is mp else (np.cosh, np.sinh)
    return ((c(1)-cos(q))/z, (q-sin(q))/(q*z)) if z > 0 else (
        (c(1)-cosh(q))/z, (sinh(q)-q)/(q*(-z)))


def universal(values: list, typ: object) -> list:
    """Route O uses findroot; the float model uses the prescribed Newton updates."""
    gm, px, py, pz, vx, vy, vz, dt = map(typ.mpf if typ is mp else typ, values)
    p, v = [px, py, pz], [vx, vy, vz]
    if dt == 0:
        return p + v
    ar = fm.MP if typ is mp else (fm.F32 if typ is np.float32 else fm.F64)
    r0, root = ar.sqrt(fm.dot(p, p)), ar.sqrt(gm)
    alpha = ar.c(2)/r0 - fm.dot(v, v)/gm
    radial = fm.dot(p, v)/r0
    start = root*alpha*dt if alpha > 0 else root*dt/r0

    def equation(chi: object) -> object:
        cc, ss = stumpff(alpha*chi*chi, typ)
        return r0*radial/root*chi*chi*cc + (1-alpha*r0)*chi**3*ss + r0*chi-root*dt

    if typ is mp:
        chi = mp.findroot(equation, (start, start + mp.mpf("0.01")), maxsteps=200)
    else:
        chi = start
        for _ in range(50):
            z = alpha*chi*chi
            cc, ss = stumpff(z, typ)
            a, b = r0*radial/root, ar.c(1)-alpha*r0
            residual = a*chi*chi*cc + b*chi*chi*chi*ss + r0*chi-root*dt
            delta = residual/(a*chi*(ar.c(1)-z*ss) + b*chi*chi*cc+r0)
            chi = chi-delta
            if abs(delta) <= ar.c(4)*np.finfo(typ).eps*abs(chi):
                break
        else:
            raise fm.NoValueError
    cc, ss = stumpff(alpha*chi*chi, typ)
    f, g = ar.c(1)-chi*chi*cc/r0, dt-chi*chi*chi*ss/root
    q = [f*x+g*y for x, y in zip(p, v, strict=True)]
    r = ar.sqrt(fm.dot(q, q))
    fd = root/(r*r0)*(alpha*chi*chi*chi*ss-chi)
    gd = ar.c(1)-chi*chi*cc/r
    return q + [fd*x+gd*y for x, y in zip(p, v, strict=True)]


def classical(values: list) -> list:
    """Route S: eccentric or hyperbolic anomaly for an initial periapsis."""
    gm, r, _, _, _, v, _, dt = map(mp.mpf, values)
    alpha = 2/r-v*v/gm
    e = r*v*v/gm-1
    if alpha > 0:
        a = 1/alpha
        mean = mp.sqrt(gm/a**3)*dt
        anomaly = mp.findroot(lambda u: u-e*mp.sin(u)-mean, (mean, mean+1), maxsteps=200)
        den = 1-e*mp.cos(anomaly)
        n = mp.sqrt(gm/a**3)
        return [a*(mp.cos(anomaly)-e), a*mp.sqrt(1-e*e)*mp.sin(anomaly), mp.mpf(0),
                -a*n*mp.sin(anomaly)/den, a*n*mp.sqrt(1-e*e)*mp.cos(anomaly)/den, mp.mpf(0)]
    if alpha < 0:
        a = -1/alpha
        mean = mp.sqrt(gm/a**3)*dt
        h = mp.findroot(lambda u: e*mp.sinh(u)-u-mean, mp.asinh(mean/e), maxsteps=200)
        den, n = e*mp.cosh(h)-1, mp.sqrt(gm/a**3)
        return [a*(e-mp.cosh(h)), a*mp.sqrt(e*e-1)*mp.sinh(h), mp.mpf(0),
                -a*n*mp.sinh(h)/den, a*n*mp.sqrt(e*e-1)*mp.cosh(h)/den, mp.mpf(0)]
    d = mp.findroot(lambda u: u+u**3/3-dt*mp.sqrt(gm/(2*r**3)), 0)
    rate = mp.sqrt(gm/(2*r**3))/(1+d*d)
    return [r*(1-d*d), 2*r*d, mp.mpf(0), -2*r*d*rate, 2*r*rate, mp.mpf(0)]


def generate(typ: object, date: str) -> None:
    """Write one precision's rows with bounds measured before any Rust evaluation."""
    rows = []
    for e in (0, 0.5, 0.9, 0.999, 1, 1.5, 5):
        period = 2*math.pi/(abs(1-e)**1.5 if e != 1 else 1)
        for multiple in (0, 0.1, -0.1, 1, -1, 10):
            gm, speed = (2, 2) if e == 1 else (1, math.sqrt(1+e))
            values = [float(typ(x)) for x in (gm, 1, 0, 0, 0, speed, 0,
                                             multiple*period/math.sqrt(gm))]
            oracle, independent = universal(values, mp), classical(values)
            scale = max(mp.mpf(1), *(abs(x) for x in oracle))
            assert max(abs(a-b) for a, b in zip(oracle, independent, strict=True)) < (
                scale*mp.mpf("1e-40"))
            try:
                with np.errstate(all="ignore"):
                    model = universal(values, typ)
            except fm.NoValueError:
                rows.append(["kepler_drift", f"e{e}_t{multiple}",
                             ",".join(map(repr, values)), "-", "0", "NoValue",
                             "-", "-", "-", "-"])
                continue
            eps = mp.mpf(float(np.finfo(typ).eps))
            worst = max(abs(mp.mpf(float(y))-o)/(eps*scale)
                        for y, o in zip(model, oracle, strict=True))
            k = 16
            while k < 4*worst:
                k *= 2
            if values[-1] == 0:
                xv = values[1:7]
            else:
                def rhs(_t: float, y: np.ndarray, mu: float = values[0]) -> np.ndarray:
                    return np.concatenate((y[3:], -mu*y[:3]/np.linalg.norm(y[:3])**3))
                solution = solve_ivp(rhs, (0, values[-1]), values[1:7], method="DOP853",
                                     rtol=1e-12, atol=1e-13)
                assert solution.success
                xv = solution.y[:, -1]
            for i, (o, x) in enumerate(zip(oracle, xv, strict=True)):
                assert abs(mp.mpf(float(x))-o) <= mp.mpf("0.05")*scale
                rows.append(["kepler_drift", f"e{e}_t{multiple}", ",".join(map(repr, values)),
                             "-", str(i), "-", mp.nstr(o, 55), mp.nstr(scale, 55), str(k),
                             repr(float(x))])
    for case, values, error in (
        ("zero_gm", [0, 1, 0, 0, 0, 1, 0, 0], "InvalidInput:gm"),
        ("neg_gm", [-1, 1, 0, 0, 0, 1, 0, 0], "InvalidInput:gm"),
        ("nan_gm", [math.nan, 1, 0, 0, 0, 1, 0, 0], "InvalidInput:gm"),
        ("zero_pos", [1, 0, 0, 0, 0, 1, 0, 0], "InvalidInput:pos"),
        ("nanpos", [1, math.nan, 0, 0, 0, 1, 0, 0], "InvalidInput:pos"),
        ("infvel", [1, 1, 0, 0, 0, math.inf, 0, 0], "InvalidInput:vel"),
        ("nan_dt", [1, 1, 0, 0, 0, 1, 0, math.nan], "InvalidInput:dt"),
        ("overflow", [1, 1, 0, 0, 0, 1e30, 0, 1e30], "NoValue"),
        ("nonconvergent", [1, 1, 0, 0, 0, 3, 0, 100], "NoValue"),
    ):
        rows.append(["kepler_drift", case, ",".join(map(str, values)), "-", "0", error,
                     "-", "-", "-", "-"])
    suffix = "_f32" if typ is np.float32 else ""
    header = (f"# generator: tools/oracle/gen_kepler_drift.py 1.0; date {date}; precision 60\n"
              f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}\n"
              "# bound: |y-o| <= k eps scale; scale=max(1,abs(output components)); "
              "k power of two >= max(16,4*model error/(eps scale)); X bound 0.05 scale\n"
              "# args: gm,px,py,pz,vx,vy,vz,dt; index 0..5; P=2pi/|1-e|^1.5, "
              "parabolic P=2pi; times divided by sqrt(gm); initial periapsis=1; "
              "gm=2 and speed=2 for exact parabola, gm=1 otherwise; "
              "float-model nonconvergence emits NoValue\n")
    (ROOT / "tests" / "data" / f"kepler_drift{suffix}.tsv").write_text(
        header + "function\tcase\targs\tsystem\tindex\terror\to\tscale\tk\tx\n"
        + "\n".join("\t".join(row) for row in rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for precision in (np.float64, np.float32):
        generate(precision, args.date)
