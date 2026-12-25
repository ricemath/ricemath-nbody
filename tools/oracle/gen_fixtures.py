"""Writes the fixtures of ricemath-nbody and their MANIFEST.

Run from the repository root (well under 3 minutes):

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/systems.tsv, cases.tsv (f64), cases_f32.tsv (f32) and MANIFEST. Stops
(exit 1) when routes O and S differ, when the order check of a composition fails, or when a row
cannot be computed.

A row holds one component of the result of one case: `function`, `case` (the name of the case;
`short_pos`, `short_vel`, `short_acc`, `short_out` ask the test to pass a slice one entry too
short), `args` (the comma list of the scalar inputs, `-` for none), `system` (a system of
systems.tsv or `-`), `index` (the component of the result vector), `error` (`-`, `NoValue` or
`InvalidInput:<name>`), `o` (route O), `scale`, `k` and `x` (route X or `-`). A result `y`
passes route O when `|y - o| <= k eps scale` (`eps` of the type of the file).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from dataclasses import dataclass
from typing import TYPE_CHECKING, overload

import mpmath
import numpy as np
import scipy
from mpmath import mpf

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
COLUMNS = ["function", "case", "args", "system", "index", "error", "o", "scale", "k", "x"]
TYPES = {"f64": (fm.F64, 2.0**-52), "f32": (fm.F32, 2.0**-23)}
S_LIMIT = mpf(10) ** -30
X_DROP_CLOSED = 1e-6
X_DROP_FLOW = 0.05
INTEGRATORS = [
    "leapfrog_kdk",
    "leapfrog_dkd",
    "yoshida4",
    "triple_jump6",
    "triple_jump8",
    "yoshida6",
]
ORDERS = {"yoshida4": 4, "triple_jump6": 6, "triple_jump8": 8, "yoshida6": 6}

NAN = float("nan")
INF = float("inf")
PLANET_V = 0.4385290096535146  # sqrt(1 / 5.2) to 16 digits: an input value, any value works
SYSTEMS: dict[str, list[tuple[float, list[float], list[float]]]] = {
    "kepler": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (1e-3, [1.0, 0.0, 0.0], [0.0, 1.1, 0.05])],
    "binary": [(0.6, [-0.4, 0.0, 0.0], [0.0, -0.5, 0.0]),
               (0.4, [0.6, 0.0, 0.0], [0.0, 0.75, 0.0])],
    "pythagorean": [(3.0, [1.0, 3.0, 0.0], [0.0, 0.0, 0.0]),
                    (4.0, [-2.0, -1.0, 0.0], [0.0, 0.0, 0.0]),
                    (5.0, [1.0, -1.0, 0.0], [0.0, 0.0, 0.0])],
    "planets": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
                (1e-3, [5.2, 0.0, 0.0], [0.0, PLANET_V, 0.01]),
                (3e-4, [0.0, 9.5, 0.3], [-0.324, 0.0, 0.0]),
                (0.0, [-2.0, -1.0, 0.1], [0.3, -0.55, 0.0])],
    "far6": [(1.0, [1e6, -2e6, 5e5], [0.0, 0.0, 0.0]),
             (1e-3, [1e6 + 1.0, -2e6, 5e5], [0.0, 1.1, 0.05])],
    "far3": [(1.0, [1e3, -2e3, 5e2], [0.0, 0.0, 0.0]),
             (1e-3, [1e3 + 1.0, -2e3, 5e2], [0.0, 1.1, 0.05])],
    "chain5": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (0.1, [1.0, 0.1, 0.0], [0.0, 0.3, 0.0]),
               (0.01, [-3.0, 0.5, 0.2], [0.1, -0.2, 0.05]),
               (1e-4, [0.0, 7.0, -1.0], [-0.35, 0.0, 0.0]),
               (1e-9, [1.0, 0.15, 0.0], [0.0, 0.31, 0.0])],
    "close": [(0.5, [-5e-4, 0.0, 0.0], [0.0, -0.01, 0.0]),
              (0.5, [5e-4, 0.0, 0.0], [0.0, 0.01, 0.0])],
    "single": [(1.0, [0.5, -0.25, 2.0], [1.0, 2.0, -0.5])],
    "coincident": [(1.0, [0.25, 0.5, 0.0], [0.1, 0.0, 0.0]),
                   (2.0, [0.25, 0.5, 0.0], [0.1, 0.0, 0.0])],
    "tiny": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
             (1.0, [1e-170, 0.0, 0.0], [0.0, 0.0, 0.0])],
    "massless": [(0.0, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
                 (0.0, [1.0, 0.0, 0.0], [0.0, -1.0, 0.0])],
    "resting": [(1.0, [0.0, 0.0, 0.0], [0.5, 0.0, 0.0]),
                (2.0, [3.0, 4.0, 0.0], [0.5, 0.0, 0.0])],
    "empty": [],
    "negmu": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
              (-1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])],
    "nanpos": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (1e-3, [1.0, NAN, 0.0], [0.0, 1.0, 0.0])],
    "infvel": [(1.0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
               (1e-3, [1.0, 0.0, 0.0], [0.0, INF, 0.0])],
}


def rnd(v: float, typ: str) -> float:
    """Return the value rounded to the type, as a Python float."""
    return float(np.float32(v)) if typ == "f32" else float(v)


def text(v: object) -> str:
    """Shortest round-trip text of a float64 value."""
    return repr(float(v))


def system_in(name: str, typ: str) -> tuple[list, list, list]:
    """mu, pos, vel of a system, rounded to the type (Python floats)."""
    s = SYSTEMS[name]
    mu = [rnd(b[0], typ) for b in s]
    pos = [[rnd(x, typ) for x in b[1]] for b in s]
    vel = [[rnd(x, typ) for x in b[2]] for b in s]
    return mu, pos, vel


@overload
def conv(ar: object, v: list) -> list: ...


@overload
def conv(ar: object, v: object) -> object: ...


def conv(ar: fm.Ar, v: object) -> object:
    """Convert a nested list of floats to an arithmetic."""
    if isinstance(v, list):
        return [conv(ar, x) for x in v]
    return ar.c(v)


def flat(pos: Sequence, vel: Sequence) -> list:
    """Per body [x, y, z, vx, vy, vz]."""
    return [x for p, v in zip(pos, vel, strict=True) for x in [*p, *v]]


def norm_max(vs: Sequence) -> mpf:
    """Return the largest Euclidean norm of a list of 3-vectors."""
    return max((mpmath.sqrt(fm.dot(v, v)) for v in vs), default=mpf(0))


@dataclass
class Case:
    """Identify a fixture case and its input arguments."""

    function: str
    name: str
    args: str
    system: str


@dataclass
class Routes:
    """Hold the reference values, scale and validation routes of a case."""

    o: list
    scale: list
    model: Callable[[], list]
    s: Callable[[], list] | None
    x: list | None
    drop: float


class Gen:
    """The rows of one fixture file."""

    def __init__(self, typ: str) -> None:
        """Start an empty file of one type."""
        self.typ = typ
        self.ar, self.eps = TYPES[typ]
        self.rows: list[list[str]] = []
        self.s_worst = mpf(0)
        self.s_count = 0
        self.x_dropped = 0
        self.mirror_worst: dict[str, float] = {}

    def error(self, function: str, case: str, args: str, system: str, err: str) -> None:
        """One error row."""
        self.rows.append([function, case, args, system, "0", err, "-", "-", "-", "-"])

    def values(self, case: Case, routes: Routes) -> None:
        """Append the rows of one value case using routes O, S, X and the float model."""
        function, name, args, system = case.function, case.name, case.args, case.system
        o, scale, model, s, x, drop = (routes.o, routes.scale, routes.model,
                                      routes.s, routes.x, routes.drop)
        if s is not None and self.typ == "f64":
            self.check_s(case, routes)
        with np.errstate(all="ignore"):
            m = model()
        worst = 0.0
        for a, b, sc in zip(o, m, scale, strict=True):
            err = abs(mpf(float(b)) - a)
            if sc == 0:
                if err != 0:
                    sys.exit(f"scale 0 but the float model differs: {function} {name}")
                continue
            worst = max(worst, float(err / (sc * self.eps)))
        self.mirror_worst[function] = max(self.mirror_worst.get(function, 0.0), worst)
        k = 16.0
        while k < 4 * worst:
            k *= 2
        for i, (a, sc) in enumerate(zip(o, scale, strict=True)):
            xv = "-"
            if x is not None and x[i] is not None and math.isfinite(float(x[i])):
                if abs(mpf(float(x[i])) - a) <= drop * sc + mpf(10) ** -300:
                    xv = text(x[i])
                else:
                    self.x_dropped += 1
            self.rows.append([function, name, args, system, str(i), "-", text(a), text(sc),
                              text(k), xv])


    def check_s(self, case: Case, routes: Routes) -> None:
        """Compare route S with route O and update its summary."""
        s = routes.s
        if s is None:
            return
        function, name = case.function, case.name
        o, scale = routes.o, routes.scale
        sv = s()
        for a, b, sc in zip(o, sv, scale, strict=True):
            lim = S_LIMIT * sc if sc > 0 else mpf(10) ** -50
            if abs(a - b) > lim:
                sys.exit(f"route S differs: {function} {name}: {a} {b} scale {sc}")
            if sc > 0:
                self.s_worst = max(self.s_worst, abs(a - b) / sc)
        self.s_count += len(o)


def guarded(fn: Callable[[], object]) -> tuple[str | None, object]:
    """Run fn; return (error text, value)."""
    try:
        with np.errstate(all="ignore"):
            return None, fn()
    except fm.InvalidInputError as e:
        return f"InvalidInput:{e.args[0]}", None
    except fm.NoValueError:
        return "NoValue", None


def gen_gravity(g: Gen) -> None:
    """Accelerations and energy."""
    ar = g.ar
    for sysname, soft in [("kepler", 0.0), ("binary", 0.0), ("pythagorean", 0.0),
                          ("planets", 0.0), ("far", 0.0), ("chain5", 0.0), ("close", 0.0),
                          ("close", 1e-3), ("single", 0.0), ("coincident", 0.1),
                          ("massless", 0.0), ("pythagorean", 0.5)]:
        name = ("far6" if g.typ == "f64" else "far3") if sysname == "far" else sysname
        mu, pos, vel = system_in(name, g.typ)
        sf = rnd(soft, g.typ)
        case = f"{sysname}_s{soft}"
        mmu, mpos, mvel, ms = conv(fm.MP, mu), conv(fm.MP, pos), conv(fm.MP, vel), mpf(sf)
        acc = fm.accelerations(fm.MP, mmu, mpos, ms)
        scale = []
        for i in range(len(mu)):
            si = mpf(0)
            for j in range(len(mu)):
                if j != i:
                    d = fm.sub(mpos[j], mpos[i])
                    d2 = fm.dot(d, d) + ms * ms
                    si += mmu[j] * mpmath.sqrt(fm.dot(d, d)) / (d2 * mpmath.sqrt(d2))
            scale += [si] * 3
        g.values(Case("accelerations", case, text(sf), name),
                 Routes([x for a in acc for x in a], scale,
                 lambda mu=mu, pos=pos, sf=sf: [x for a in fm.accelerations(
                     ar, conv(ar, mu), conv(ar, pos), ar.c(sf)) for x in a],
                 lambda mmu=mmu, mpos=mpos, ms=ms: [x for a in fm.s_accelerations(
                     mmu, mpos, ms) for x in a],
                 list(fm.x_accelerations(mu, pos, sf).ravel()), X_DROP_CLOSED))
        e = fm.energy(fm.MP, mmu, mpos, mvel, ms)
        kin = sum(m * fm.dot(v, v) for m, v in zip(mmu, mvel, strict=True)) / 2
        sc = kin + (kin - e)
        g.values(Case("energy", case, text(sf), name),
                 Routes([e], [sc],
                 lambda mu=mu, pos=pos, vel=vel, sf=sf: [fm.energy(
                     ar, conv(ar, mu), conv(ar, pos), conv(ar, vel), ar.c(sf))],
                 lambda mmu=mmu, mpos=mpos, mvel=mvel, ms=ms: [fm.s_energy(mmu, mpos, mvel, ms)],
                 [fm.x_energy(mu, pos, vel, sf)], X_DROP_CLOSED))
    for fn in ("accelerations", "energy"):
        common_errors(g, fn, with_vel=fn == "energy", with_acc=fn == "accelerations",
                      args="0.0")
        g.error(fn, "bad_softening", text(-1.0), "kepler", "InvalidInput:softening")
        g.error(fn, "nan_softening", "nan", "kepler", "InvalidInput:softening")
        for sysname in ("coincident", "tiny"):
            mu, pos, vel = system_in(sysname, g.typ)
            err, _ = guarded(lambda mu=mu, pos=pos: fm.accelerations(
                g.ar, conv(g.ar, mu), conv(g.ar, pos), g.ar.c(0.0)))
            if err != "NoValue":
                sys.exit(f"{sysname} must give NoValue")
            g.error(fn, f"{sysname}_s0.0", "0.0", sysname, "NoValue")


def common_errors(g: Gen, fn: str, *, with_vel: bool, with_acc: bool, args: str) -> None:
    """Append the input error rows shared by the functions of a system."""
    g.error(fn, "empty", args, "empty", "InvalidInput:mu")
    g.error(fn, "negmu", args, "negmu", "InvalidInput:mu")
    if fn != "momentum":
        g.error(fn, "nanpos", args, "nanpos", "InvalidInput:pos")
        g.error(fn, "short_pos", args, "kepler", "InvalidInput:pos")
    if with_vel:
        g.error(fn, "infvel", args, "infvel", "InvalidInput:vel")
        g.error(fn, "short_vel", args, "kepler", "InvalidInput:vel")
    if with_acc:
        g.error(fn, "short_acc", args, "kepler", "InvalidInput:acc")


def gen_integrators(g: Gen, w: dict, names: list[str] | None = None) -> None:
    """Generate the state of the integrators `names` (all of INTEGRATORS by default) after `steps`."""
    ar = g.ar
    wt = {k: [rnd(x, g.typ) for x in v] for k, v in w.items()}
    cases = [("kepler", 0.0, 0.01, 100), ("kepler", 0.0, 0.05, 40), ("kepler", 0.0, -0.01, 100),
             ("kepler", 0.0, 0.01, 0), ("kepler", 0.0, 0.0, 5), ("binary", 0.0, 0.02, 50),
             ("pythagorean", 0.0, 0.001, 100), ("planets", 0.0, 0.1, 50),
             ("far", 0.0, 0.01, 50), ("close", 0.01, 0.001, 50), ("single", 0.0, 0.5, 3),
             ("chain5", 0.0, 0.01, 20)]
    for fn in (INTEGRATORS if names is None else names):
        for sysname, soft, dt, steps0 in cases:
            steps = steps0 // 2 if fn == "triple_jump8" and steps0 > 50 else steps0
            name = ("far6" if g.typ == "f64" else "far3") if sysname == "far" else sysname
            mu, pos, vel = system_in(name, g.typ)
            sf, h = rnd(soft, g.typ), rnd(dt, g.typ)
            args = f"{text(sf)},{text(h)},{steps}"
            case = f"{sysname}_dt{dt}_n{steps}"
            mmu = conv(fm.MP, mu)
            mpos, mvel = conv(fm.MP, pos), conv(fm.MP, vel)
            fm.run_integrator(fm.MP, fn, wt, fm.Bodies(mmu, mpos, mvel),
                              fm.Run(mpf(sf), mpf(h), steps))
            o = flat(mpos, mvel)
            big_r = max(norm_max(conv(fm.MP, pos)), norm_max(mpos))
            big_v = max(norm_max(conv(fm.MP, vel)), norm_max(mvel))
            scale = [big_r, big_r, big_r, big_v, big_v, big_v] * len(mu)

            def model(*, mu: list = mu, pos: list = pos, vel: list = vel,
                      run: tuple[float, float, int, str] = (sf, h, steps, fn)) -> list:
                sf, h, steps, fn = run
                p, v = conv(ar, pos), conv(ar, vel)
                fm.run_integrator(ar, fn, wt, fm.Bodies(conv(ar, mu), p, v),
                                  fm.Run(ar.c(sf), ar.c(h), steps))
                return flat(p, v)

            def s(*, mu: list = mu, pos: list = pos, vel: list = vel,
                  run: tuple[float, float, int, str] = (sf, h, steps, fn)) -> list:
                sf, h, steps, fn = run
                p, v = conv(fm.MP, pos), conv(fm.MP, vel)
                fm.s_run_integrator(fn, wt, fm.Bodies(conv(fm.MP, mu), p, v),
                                    fm.Run(mpf(sf), mpf(h), steps))
                return flat(p, v)

            xf = fm.x_flow(mu, pos, vel, sf, h * steps)
            x = None if xf is None else list(xf.ravel())
            g.values(Case(fn, case, args, name),
                 Routes(o, scale, model, s, x, X_DROP_FLOW))
        common_errors(g, fn, with_vel=True, with_acc=True, args="0.0,0.01,10")
        g.error(fn, "bad_softening", "-1.0,0.01,10", "kepler", "InvalidInput:softening")
        g.error(fn, "nan_softening", "nan,0.01,10", "kepler", "InvalidInput:softening")
        g.error(fn, "nan_dt", "0.0,nan,10", "kepler", "InvalidInput:dt")
        g.error(fn, "inf_dt", "0.0,inf,10", "kepler", "InvalidInput:dt")
        g.error(fn, "coincident", "0.0,0.01,10", "coincident", "NoValue")


def gen_invariants(g: Gen) -> None:
    """momentum, angular_momentum, center_of_mass, to_center_of_mass_frame."""
    ar = g.ar
    for sysname in ("kepler", "binary", "planets", "far", "chain5", "single", "massless",
                    "resting"):
        name = ("far6" if g.typ == "f64" else "far3") if sysname == "far" else sysname
        mu, pos, vel = system_in(name, g.typ)
        mmu, mpos, mvel = conv(fm.MP, mu), conv(fm.MP, pos), conv(fm.MP, vel)
        sc_p = [sum(abs(m * v[c]) for m, v in zip(mmu, mvel, strict=True)) for c in range(3)]
        g.values(Case("momentum", sysname, "-", name),
                 Routes(fm.momentum(fm.MP, mmu, mvel), sc_p,
                 lambda mu=mu, vel=vel: fm.momentum(ar, conv(ar, mu), conv(ar, vel)),
                 lambda mmu=mmu, mvel=mvel: fm.s_momentum(mmu, mvel),
                 fm.x_vector("momentum", [mu, vel]), X_DROP_CLOSED))
        sc_h = []
        for c in range(3):
            a, b = (c + 1) % 3, (c + 2) % 3
            sc_h.append(sum(m * (abs(r[a] * v[b]) + abs(r[b] * v[a]))
                            for m, r, v in zip(mmu, mpos, mvel, strict=True)))
        g.values(Case("angular_momentum", sysname, "-", name),
                 Routes(fm.angular_momentum(fm.MP, mmu, mpos, mvel), sc_h,
                 lambda mu=mu, pos=pos, vel=vel: fm.angular_momentum(
                     ar, conv(ar, mu), conv(ar, pos), conv(ar, vel)),
                 lambda mmu=mmu, mpos=mpos, mvel=mvel: fm.s_angular_momentum(mmu, mpos, mvel),
                 fm.x_vector("angular_momentum", [mu, pos, vel]), X_DROP_CLOSED))
        total = sum(mmu)
        if total == 0:
            g.error("center_of_mass", sysname, "-", name, "NoValue")
            g.error("to_center_of_mass_frame", sysname, "-", name, "NoValue")
            continue
        sc_c = ([sum(m * abs(r[c]) for m, r in zip(mmu, mpos, strict=True)) / total
                 for c in range(3)]
                + [sum(m * abs(v[c]) for m, v in zip(mmu, mvel, strict=True)) / total
                   for c in range(3)])
        g.values(Case("center_of_mass", sysname, "-", name),
                 Routes(fm.center_of_mass(fm.MP, mmu, mpos, mvel), sc_c,
                 lambda mu=mu, pos=pos, vel=vel: fm.center_of_mass(
                     ar, conv(ar, mu), conv(ar, pos), conv(ar, vel)),
                 lambda mmu=mmu, mpos=mpos, mvel=mvel: fm.s_center_of_mass(mmu, mpos, mvel),
                 fm.x_vector("center_of_mass", [mu, pos, vel]), X_DROP_CLOSED))
        p2, v2 = conv(fm.MP, pos), conv(fm.MP, vel)
        fm.to_center_of_mass_frame(fm.MP, mmu, p2, v2)
        sc_t = [abs(x) + sc_c[i % 6] for b in range(len(mu))
                for i, x in enumerate([*mpos[b], *mvel[b]])]

        def model(mu: list = mu, pos: list = pos, vel: list = vel) -> list:
            p, v = conv(ar, pos), conv(ar, vel)
            fm.to_center_of_mass_frame(ar, conv(ar, mu), p, v)
            return flat(p, v)

        def s(mmu: list = mmu, mpos: list = mpos, mvel: list = mvel) -> list:
            cm = fm.s_center_of_mass(mmu, mpos, mvel)
            return [x - cm[i % 6] for b in range(len(mmu))
                    for i, x in enumerate([*mpos[b], *mvel[b]])]

        cmx = fm.x_vector("center_of_mass", [mu, pos, vel])
        xt = [x - cmx[i % 6] for b in range(len(mu)) for i, x in enumerate([*pos[b], *vel[b]])]
        g.values(Case("to_center_of_mass_frame", sysname, "-", name),
                 Routes(flat(p2, v2), sc_t, model, s,
                 xt, X_DROP_CLOSED))
    for fn, wv in [("momentum", True), ("angular_momentum", True), ("center_of_mass", True),
                   ("to_center_of_mass_frame", True)]:
        common_errors(g, fn, with_vel=wv, with_acc=False, args="-")


def gen_encounter(g: Gen) -> None:
    """closest_pair and linear_closest_approach."""
    ar = g.ar
    for sysname in ("kepler", "pythagorean", "planets", "far", "chain5", "close", "coincident"):
        name = ("far6" if g.typ == "f64" else "far3") if sysname == "far" else sysname
        _, pos, _ = system_in(name, g.typ)
        mpos = conv(fm.MP, pos)
        o = fm.closest_pair(fm.MP, mpos)
        d = np.array(pos)
        dd = [(float(np.linalg.norm(d[j] - d[i])), i, j)
              for i in range(len(pos)) for j in range(i + 1, len(pos))]
        xd = min(dd)
        g.values(Case("closest_pair", sysname, "-", name),
                 Routes(o, [mpf(0), mpf(0), abs(o[2])],
                 lambda pos=pos: fm.closest_pair(ar, conv(ar, pos)),
                 lambda mpos=mpos: fm.s_closest_pair(mpos), [xd[1], xd[2], xd[0]],
                 X_DROP_CLOSED))
    g.error("closest_pair", "single", "-", "single", "InvalidInput:pos")
    g.error("closest_pair", "empty", "-", "empty", "InvalidInput:pos")
    g.error("closest_pair", "nanpos", "-", "nanpos", "InvalidInput:pos")
    lin = [
        ("head_on", [0, 0, 0], [0, 0, 0], [2, 0.5, 0], [-1, 0, 0], 3.0),
        ("crossing", [0, 0, 0], [1, 0, 0], [3, -2, 0.25], [0, 1, 0], 5.0),
        ("receding", [0, 0, 0], [0, 0, 0], [1, 1, 1], [0.1, 0.2, 0.3], 2.0),
        ("late", [0, 0, 0], [0, 0, 0], [10, 0.5, 0], [-1, 0, 0], 4.0),
        ("parallel", [1, 2, 3], [0.5, 0.5, 0.5], [2, 2, 3], [0.5, 0.5, 0.5], 1.0),
        ("near_miss", [0.1, 0.2, 0.3], [0, 0, 0], [1.1, 0.2 + 1e-8, 0.3],
         [-0.7, 1e-9, -2e-9], 10.0),
        ("far_out", [1e6, 2e6, 0], [3, 0, 0], [1e6 + 50, 2e6 + 1, 0], [-2, 0.01, 0], 100.0),
        ("zero_dt", [0, 0, 0], [0, 0, 0], [2, 0.5, 0], [-1, 0, 0], 0.0),
        ("glancing", [0, 0, 0], [0, 0, 0], [1, 1e-6, 0], [-1, 0, 0], 2.0),
    ]
    for case, r1, v1, r2, v2, dt in lin:
        vals = [rnd(x, g.typ) for x in [*r1, *v1, *r2, *v2, dt]]
        mv = [mpf(x) for x in vals]
        o = fm.linear_closest_approach(fm.MP, (mv[0:3], mv[3:6]), (mv[6:9], mv[9:12]), mv[12])
        dr = fm.sub(mv[6:9], mv[0:3])
        dv = fm.sub(mv[9:12], mv[3:6])
        ndr = mpmath.sqrt(fm.dot(dr, dr))
        ndv = mpmath.sqrt(fm.dot(dv, dv))
        st = abs(o[0]) + (ndr / ndv if ndv > 0 and mpf(0) < o[0] < mv[12] else 0)
        sd = abs(o[1]) + ndr + abs(o[0]) * ndv
        a = np.array(vals)
        xdr, xdv = a[6:9] - a[0:3], a[9:12] - a[3:6]
        w = float(xdv @ xdv)
        xt = 0.0 if w == 0 else min(max(-float(xdr @ xdv) / w, 0.0), vals[12])
        xd = float(np.linalg.norm(xdr + xt * xdv))
        g.values(Case("linear_closest_approach", case, ",".join(text(x) for x in vals), "-"),
                 Routes(o,
                 [st, sd],
                 lambda vals=vals: fm.linear_closest_approach(
                     ar, (conv(ar, vals[0:3]), conv(ar, vals[3:6])),
                     (conv(ar, vals[6:9]), conv(ar, vals[9:12])), ar.c(vals[12])),
                 lambda mv=mv: fm.s_linear_closest_approach(mv[0:3], mv[3:6], mv[6:9],
                                                            mv[9:12], mv[12]),
                 [xt, xd], X_DROP_CLOSED))
    base = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.5, 0.0, -1.0, 0.0, 0.0, 3.0]
    for i, name, bad in [(1, "r1", NAN), (4, "v1", INF), (8, "r2", -INF), (10, "v2", NAN),
                         (12, "dt", -1.0), (12, "dt", NAN)]:
        vals = list(base)
        vals[i] = bad
        args = ",".join(text(x) for x in vals)
        g.error("linear_closest_approach", f"bad_{name}_{text(bad)}", args, "-",
                f"InvalidInput:{name}")


def gen_jacobi(g: Gen) -> None:
    """to_jacobi and from_jacobi."""
    ar = g.ar
    for sysname in ("kepler", "binary", "planets", "far", "chain5", "single", "pythagorean"):
        name = ("far6" if g.typ == "f64" else "far3") if sysname == "far" else sysname
        mu, pos, vel = system_in(name, g.typ)
        mmu, mpos, mvel = conv(fm.MP, mu), conv(fm.MP, pos), conv(fm.MP, vel)
        big_r, big_v = norm_max(mpos), norm_max(mvel)
        scale = [big_r, big_r, big_r, big_v, big_v, big_v] * len(mu)
        for fn, inv in (("to_jacobi", False), ("from_jacobi", True)):
            f = fm.from_jacobi if inv else fm.to_jacobi
            o = [x for b in f(fm.MP, mmu, mpos, mvel) for x in b]
            a = np.array(mu)
            mat = np.zeros((len(mu), len(mu)))
            mat[0, :] = a / a.sum()
            for k in range(1, len(mu)):
                mat[k, :k] = -a[:k] / a[:k].sum()
                mat[k, k] = 1.0
            sol = np.linalg.solve if inv else (lambda m_, y_: m_ @ y_)
            xp, xv = sol(mat, np.array(pos)), sol(mat, np.array(vel))
            g.values(Case(fn, sysname, "-", name),
                 Routes(o, scale,
                     lambda mu=mu, pos=pos, vel=vel, f=f: [x for b in f(
                         ar, conv(ar, mu), conv(ar, pos), conv(ar, vel)) for x in b],
                     lambda mmu=mmu, mpos=mpos, mvel=mvel, inv=inv: [
                         x for b in fm.s_jacobi(mmu, mpos, mvel, inverse=inv) for x in b],
                     flat(xp.tolist(), xv.tolist()), X_DROP_CLOSED))
    for fn in ("to_jacobi", "from_jacobi"):
        common_errors(g, fn, with_vel=True, with_acc=False, args="-")
        g.error(fn, "short_out", "-", "kepler", "InvalidInput:out_pos")
        g.error(fn, "massless", "-", "massless", "InvalidInput:mu")


def gen_timescales(g: Gen) -> None:
    """min_free_fall_time, min_crossing_time, hill_radius, virial_ratio."""
    ar = g.ar
    for sysname in ("kepler", "binary", "pythagorean", "planets", "far", "chain5", "close",
                    "coincident", "massless", "resting", "single"):
        name = ("far6" if g.typ == "f64" else "far3") if sysname == "far" else sysname
        mu, pos, vel = system_in(name, g.typ)
        mmu, mpos, mvel = conv(fm.MP, mu), conv(fm.MP, pos), conv(fm.MP, vel)
        err, _ = guarded(lambda mmu=mmu, mpos=mpos: fm.min_free_fall_time(fm.MP, mmu, mpos))
        if err:
            g.error("min_free_fall_time", sysname, "-", name, err)
        else:
            o = fm.min_free_fall_time(fm.MP, mmu, mpos)
            m = mpos
            xs = [float(np.linalg.norm(np.array(pos[j]) - np.array(pos[i]))) ** 1.5
                  / math.sqrt(mu[i] + mu[j]) for i in range(len(mu))
                  for j in range(i + 1, len(mu)) if mu[i] + mu[j] > 0]
            g.values(Case("min_free_fall_time", sysname, "-", name),
                 Routes([o], [abs(o)],
                     lambda mu=mu, pos=pos: [fm.min_free_fall_time(
                         ar, conv(ar, mu), conv(ar, pos))],
                     lambda mmu=mmu, m=m: [fm.s_min_free_fall_time(mmu, m)], [min(xs)],
                     X_DROP_CLOSED))
        err, _ = guarded(lambda mpos=mpos, mvel=mvel: fm.min_crossing_time(fm.MP, mpos, mvel))
        if err:
            g.error("min_crossing_time", sysname, "-", name, err)
        else:
            o = fm.min_crossing_time(fm.MP, mpos, mvel)
            xs = [float(np.linalg.norm(np.array(pos[j]) - np.array(pos[i]))
                        / np.linalg.norm(np.array(vel[j]) - np.array(vel[i])))
                  for i in range(len(mu)) for j in range(i + 1, len(mu))
                  if np.linalg.norm(np.array(vel[j]) - np.array(vel[i])) > 0]
            g.values(Case("min_crossing_time", sysname, "-", name),
                 Routes([o], [abs(o)],
                     lambda pos=pos, vel=vel: [fm.min_crossing_time(
                         ar, conv(ar, pos), conv(ar, vel))],
                     lambda mpos=mpos, mvel=mvel: [fm.s_min_crossing_time(mpos, mvel)],
                     [min(xs)], X_DROP_CLOSED))
        for soft in (0.0, 0.05):
            sf = rnd(soft, g.typ)
            err, _ = guarded(lambda mmu=mmu, mpos=mpos, mvel=mvel, sf=sf: fm.virial_ratio(
                g.ar, conv(g.ar, [float(x) for x in mmu]), conv(g.ar, [[float(x) for x in p]
                                                                         for p in mpos]),
                conv(g.ar, [[float(x) for x in v] for v in mvel]), g.ar.c(sf)))
            if err:
                g.error("virial_ratio", f"{sysname}_s{soft}", text(sf), name, err)
                continue
            o = fm.virial_ratio(fm.MP, mmu, mpos, mvel, mpf(sf))
            xe = fm.x_energy(mu, pos, vel, sf)
            xk = 0.5 * sum(m * float(np.dot(v, v)) for m, v in zip(mu, vel, strict=True))
            g.values(Case("virial_ratio", f"{sysname}_s{soft}", text(sf), name),
                 Routes([o], [abs(o)],
                     lambda mu=mu, pos=pos, vel=vel, sf=sf: [fm.virial_ratio(
                         ar, conv(ar, mu), conv(ar, pos), conv(ar, vel), ar.c(sf))],
                     lambda mmu=mmu, mpos=mpos, mvel=mvel, sf=sf: [
                         fm.s_virial_ratio(mmu, mpos, mvel, mpf(sf))],
                     [2 * xk / (xk - xe)], X_DROP_CLOSED))
    for fn, wv in (("min_free_fall_time", False), ("virial_ratio", True)):
        common_errors(g, fn, with_vel=wv, with_acc=False, args="0.0" if wv else "-")
    g.error("virial_ratio", "bad_softening", "-1.0", "kepler", "InvalidInput:softening")
    g.error("min_crossing_time", "nanpos", "-", "nanpos", "InvalidInput:pos")
    g.error("min_crossing_time", "infvel", "-", "infvel", "InvalidInput:vel")
    g.error("min_crossing_time", "short_vel", "-", "kepler", "InvalidInput:vel")
    g.error("min_crossing_time", "empty", "-", "empty", "InvalidInput:pos")
    hill = [(1.0, 0.0, 1e-3, 1.0), (5.2, 0.048, 9.5e-4, 1.0), (1e3, 0.5, 3e-6, 1.0),
            (1.0, 0.999, 1e-3, 1.0), (1.5e8, 0.0167, 3.986e5, 1.327e11), (2.0, 0.1, 0.0, 1.0),
            (1e-3, 0.0, 1.0, 1.0)]
    for i, (a, e, mb, mc) in enumerate(hill):
        vals = [rnd(x, g.typ) for x in (a, e, mb, mc)]
        mv = [mpf(x) for x in vals]
        o = fm.hill_radius(fm.MP, *mv)
        g.values(Case("hill_radius", f"h{i}", ",".join(text(x) for x in vals), "-"),
                 Routes([o], [abs(o)],
                 lambda vals=vals: [fm.hill_radius(ar, *conv(ar, vals))],
                 lambda mv=mv: [fm.s_hill_radius(*mv)],
                 [vals[0] * (1 - vals[1]) * (vals[2] / (3 * vals[3])) ** (1 / 3)], X_DROP_CLOSED))
    for j, (name, vals) in enumerate([("a", [NAN, 0.1, 1e-3, 1.0]), ("a", [0.0, 0.1, 1e-3, 1.0]),
                       ("e", [1.0, 1.0, 1e-3, 1.0]), ("e", [1.0, -0.1, 1e-3, 1.0]),
                       ("mu_body", [1.0, 0.1, -1e-3, 1.0]), ("mu_central", [1.0, 0.1, 1e-3, 0.0]),
                       ("mu_central", [1.0, 0.1, 1e-3, INF])]):
        g.error("hill_radius", f"bad_{name}_{j}", ",".join(text(x) for x in vals), "-",
                f"InvalidInput:{name}")


def header(g: Gen, date: str, w: dict) -> list[str]:
    """Return the comment lines of a fixture file."""
    eps = "2^-52" if g.typ == "f64" else "2^-23"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(g.mirror_worst.items()))
    out = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()},"
        f" mpmath {mpmath.__version__}, numpy {np.__version__}, scipy {scipy.__version__};"
        f" date {date}"),
        (f"# type: {g.typ}; eps = {eps}; route O at 60 digits from the inputs rounded to the type;"
        " systems of tests/fixtures/systems.tsv rounded to the type"),
        "# route O: |y - o| <= k * eps * scale; a row with scale 0 must give o exactly",
        ("# scale: accelerations: sum_j mu_j |d| / (d2 sqrt(d2)) of the body; energy: kinetic +"
        " |potential|; integrators and Jacobi coordinates: the largest |r| (position parts) or"
        " |v| (velocity parts) of the bodies at the start and the end; invariants: sums of the"
        " absolute terms; closest_pair: 0 for the indices, |d| for the distance;"
        " linear_closest_approach: |t| + |dr| / |dv| (interior t), |d| + |dr| + |t| |dv|;"
        " the other scalars: |o|"),
        ("# k: the smallest power of two >= 4 * (largest error of the float model of the stated"
        " operations over the case, in units of eps * scale), at least 16"),
        f"# largest error of the float model per function (eps * scale): {worst}",
        ("# route X: numpy float64 (vector forms) and scipy.integrate.solve_ivp DOP853 for the"
        f" integrators; check |y - x| <= k * eps * scale + |x - o|; x dropped when |x - o| >"
        f" {X_DROP_CLOSED} scale ({X_DROP_FLOW} scale for the integrators): {g.x_dropped}"
        " dropped"),
    ]
    if g.typ == "f64":
        out.append(f"# route S: {g.s_count} values, largest |o - s| / scale ="
                   f" {mpmath.nstr(g.s_worst, 3)}")
    out.extend(f"# weights {name}: " + ", ".join(text(x) for x in w[name])
               for name in ("yoshida4", "triple_jump6", "triple_jump8", "yoshida6"))
    out.append("# error: InvalidInput:<name> (the first argument that fails its rule) or NoValue")
    return out


def main() -> None:
    """Write all fixture files and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    wmp = {name: fm.weights(order) for name, order in ORDERS.items() if name != "yoshida6"}
    wmp["yoshida6"] = fm.seven_stage_weights()
    for name, order in ORDERS.items():
        ratio = fm.order_check(wmp[name], order)
        if not 0.5 < ratio < 2.0:
            sys.exit(f"order check of {name}: error ratio / 2^{order} = {ratio}")
        if abs(mpmath.fsum(wmp[name]) - 1) > mpf(10) ** -50:
            sys.exit(f"weights of {name} do not sum to 1")
    w = {name: [float(x) for x in v] for name, v in wmp.items()}
    FIX.mkdir(parents=True, exist_ok=True)
    sys_lines = [f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}",
                 "# per body: mu, x, y, z, vx, vy, vz (float64; the f32 file rounds them)",
                 "system\tn\tvalues"]
    for name, bodies in SYSTEMS.items():
        vals = [x for b in bodies for x in [b[0], *b[1], *b[2]]]
        sys_lines.append(f"{name}\t{len(bodies)}\t" + (",".join(text(x) for x in vals) or "-"))
    files = {"systems.tsv": ("\n".join(sys_lines) + "\n", len(SYSTEMS))}
    # yoshida6 has its own files (the C binding row replays them; capi/ does not read them)
    for typ, fname, yname in (("f64", "cases.tsv", "yoshida6.tsv"),
                              ("f32", "cases_f32.tsv", "yoshida6_f32.tsv")):
        g = Gen(typ)
        gen_gravity(g)
        gen_integrators(g, w, [n for n in INTEGRATORS if n != "yoshida6"])
        gen_invariants(g)
        gen_encounter(g)
        gen_jacobi(g)
        gen_timescales(g)
        lines = header(g, date, w) + ["\t".join(COLUMNS)] + ["\t".join(r) for r in g.rows]
        files[fname] = ("\n".join(lines) + "\n", len(g.rows))
        print(f"{fname}: {len(g.rows)} rows; float model worst {g.mirror_worst}")
        gy = Gen(typ)
        gen_integrators(gy, w, ["yoshida6"])
        ylines = header(gy, date, w) + ["\t".join(COLUMNS)] + ["\t".join(r) for r in gy.rows]
        files[yname] = ("\n".join(ylines) + "\n", len(gy.rows))
        print(f"{yname}: {len(gy.rows)} rows")
    manifest = ["# sha256 rows path (written by tools/oracle/gen_fixtures.py)"]
    for fname, (body, rows) in files.items():
        data = body.encode("utf-8")
        (FIX / fname).write_bytes(data)
        manifest.append(f"{hashlib.sha256(data).hexdigest()} {rows} tests/fixtures/{fname}")
    for rel in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"):
        data = (ROOT / rel).read_bytes()
        manifest.append(f"{hashlib.sha256(data).hexdigest()} 0 {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
