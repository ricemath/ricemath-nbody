"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Uses the standard library decimal module at 60 digits; the header names the mpmath
version when mpmath is installed. Never types a reference value.
Usage: python3 -I tools/sverif/fresh_points.py
"""

import contextlib
import importlib
import math
import runpy
import struct
import sys
import types
from decimal import Context, Decimal, setcontext
from itertools import chain
from pathlib import Path

setcontext(Context(prec=60))
ROOT = Path(__file__).resolve().parents[2]
DATE = "2026-12-06"
Row = tuple[str, str, str, int, str, str]


def to_type(x: float, ty: str) -> float:
    """Round x to the float type ty ('f32' or 'f64')."""
    return struct.unpack("f", struct.pack("f", x))[0] if ty == "f32" else x


class Lcg:
    """A small deterministic generator (64-bit linear congruential)."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def random(self) -> float:
        """Return the next number in [0, 1)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return (self.state >> 11) / 2**53


def fmt(v: float | Decimal) -> str:
    """Write a value with 17 significant digits."""
    return f"{float(v):.17g}"


def fixture_numbers() -> set[float]:
    """Every number that appears in tests/fixtures/."""
    out: set[float] = set()
    for name in ("systems.tsv", "cases.tsv", "cases_f32.tsv"):
        text = (ROOT / "tests/fixtures" / name).read_text()
        for tok in text.replace("\t", " ").split():
            with contextlib.suppress(ValueError):
                out.add(float(tok))
    return out


def momentum(mu: list[float], vel: list[list[float]]) -> list[tuple[int, Decimal, Decimal]]:
    """Per component: total momentum and the sum of the absolute terms."""
    rows = []
    for c in range(3):
        terms = [Decimal(m) * Decimal(v[c]) for m, v in zip(mu, vel, strict=True)]
        rows.append((c, sum(terms, Decimal(0)), sum((abs(t) for t in terms), Decimal(0))))
    return rows


def energy(
    mu: list[float], pos: list[list[float]], vel: list[list[float]], soft: float
) -> list[tuple[int, Decimal, Decimal]]:
    """Kinetic minus softened potential, with scale kinetic plus potential."""
    kin = (
        sum(
            (
                Decimal(m) * sum((Decimal(x) * Decimal(x) for x in v), Decimal(0))
                for m, v in zip(mu, vel, strict=True)
            ),
            Decimal(0),
        )
        / 2
    )
    pot = Decimal(0)
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            d2 = sum(((Decimal(pos[j][c]) - Decimal(pos[i][c])) ** 2 for c in range(3)), Decimal(0))
            pot += Decimal(mu[i]) * Decimal(mu[j]) / (d2 + Decimal(soft) ** 2).sqrt()
    return [(0, kin - pot, kin + pot)]


def hill(a: float, e: float, mb: float, mc: float) -> list[tuple[int, Decimal, Decimal]]:
    """Hill radius a (1 - e) cbrt(mb / (3 mc))."""
    v = Decimal(a) * (1 - Decimal(e)) * (Decimal(mb) / (3 * Decimal(mc))).ln().__truediv__(3).exp()
    return [(0, v, abs(v))]


Out = list[tuple[int, Decimal, Decimal]]


def _d(v: list[float]) -> list[Decimal]:
    return [Decimal(x) for x in v]


def _sub(a: list[float], b: list[float]) -> list[Decimal]:
    return [Decimal(x) - Decimal(y) for x, y in zip(a, b, strict=True)]


def _cross(a: list[Decimal], b: list[Decimal]) -> list[Decimal]:
    return [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]


def angular(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Sum of mu (pos x vel), scale the sum of the absolute terms."""
    terms = [
        [Decimal(m) * c for c in _cross(_d(p), _d(v))] for m, p, v in zip(mu, pos, vel, strict=True)
    ]
    return [
        (c, sum((t[c] for t in terms), Decimal(0)), sum((abs(t[c]) for t in terms), Decimal(0)))
        for c in range(3)
    ]


def com(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Mass-weighted mean position (index 0 to 2) and velocity (3 to 5)."""
    total = sum(_d(mu), Decimal(0))
    out: Out = []
    for k, arr in enumerate((pos, vel)):
        for c in range(3):
            terms = [Decimal(m) * Decimal(a[c]) for m, a in zip(mu, arr, strict=True)]
            out.append(
                (
                    3 * k + c,
                    sum(terms, Decimal(0)) / total,
                    sum((abs(t) for t in terms), Decimal(0)) / total,
                )
            )
    return out


def free_fall(mu: list[float], pos: list[list[float]]) -> Out:
    """Smallest r sqrt(r / (mu_i + mu_j)) over pairs."""
    best = None
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            r = sum((x * x for x in _sub(pos[j], pos[i])), Decimal(0)).sqrt()
            t = r * (r / (Decimal(mu[i]) + Decimal(mu[j]))).sqrt()
            best = t if best is None else min(best, t)
    assert best is not None
    return [(0, best, best)]


def crossing(pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Smallest sqrt(dr.dr / dv.dv) over pairs."""
    best = None
    for i in range(len(pos)):
        for j in range(i + 1, len(pos)):
            dr = sum((x * x for x in _sub(pos[j], pos[i])), Decimal(0))
            dv = sum((x * x for x in _sub(vel[j], vel[i])), Decimal(0))
            t = (dr / dv).sqrt()
            best = t if best is None else min(best, t)
    assert best is not None
    return [(0, best, best)]


def accel(mu: list[float], pos: list[list[float]], soft: float) -> Out:
    """Softened acceleration of each body (index 3 i + c)."""
    out: Out = []
    for i in range(len(mu)):
        terms: list[list[Decimal]] = []
        for j in range(len(mu)):
            if j != i:
                d = _sub(pos[j], pos[i])
                d2 = sum((x * x for x in d), Decimal(0)) + Decimal(soft) ** 2
                w = Decimal(mu[j]) / (d2 * d2.sqrt())
                terms.append([w * x for x in d])
        out.extend(
            (
                3 * i + c,
                sum((t[c] for t in terms), Decimal(0)),
                sum((abs(t[c]) for t in terms), Decimal(0)),
            )
            for c in range(3)
        )
    return out


class Oracle:
    """The independent generator modules of tools/oracle, loaded once."""

    def __init__(self) -> None:
        """Load formulas, fixtures, suzuki, compensated, kepler drift and Wisdom-Holman."""
        try:
            importlib.import_module("scipy.integrate")
            self.have_scipy = True
        except ImportError:
            self.have_scipy = False
            scipy = types.ModuleType("scipy")
            scipy.__version__ = "missing"  # type: ignore[attr-defined]
            integrate = types.ModuleType("scipy.integrate")
            integrate.solve_ivp = None  # type: ignore[attr-defined]
            scipy.integrate = integrate  # type: ignore[attr-defined]
            sys.modules["scipy"] = scipy
            sys.modules["scipy.integrate"] = integrate
        sys.path.insert(0, str(ROOT / "tools/oracle"))
        self.np = importlib.import_module("numpy")
        self.gf = importlib.import_module("gen_fixtures")
        self.fm = self.gf.fm
        self.suz = importlib.import_module("gen_suzuki")
        self.glc = importlib.import_module("gen_leapfrog_compensated")
        wh = runpy.run_path(str(ROOT / "tools/oracle/gen_wisdom_holman.py"))
        self.wh_map = wh["mapping"]
        self.kd = wh["kd"]
        self.mp = wh["mp"]


def regular_system(rng: Lcg, ty: str) -> tuple[list[float], list[list[float]], list[list[float]]]:
    """Build a central body and two or three well separated near-circular bodies."""
    n = 3 + int(rng.random() * 2)
    mu = [1.0] + [1e-4 + 1e-2 * rng.random() for _ in range(n - 1)]
    pos, vel = [[0.01 * rng.random() for _ in range(3)]], [[0.001 * rng.random() for _ in range(3)]]
    for i in range(1, n):
        radius, angle = 1.5 + 1.8 * i + rng.random(), 6.28 * rng.random()
        speed = (1.0 / radius) ** 0.5 * (0.85 + 0.25 * rng.random())
        pos.append([radius * math.cos(angle), radius * math.sin(angle), 0.1 * rng.random()])
        vel.append([-speed * math.sin(angle), speed * math.cos(angle), 0.02 * rng.random()])
    mu = [to_type(x, ty) for x in mu]
    return (
        mu,
        [[to_type(x, ty) for x in p] for p in pos],
        [[to_type(x, ty) for x in v] for v in vel],
    )


def k_for(worst: float) -> float:
    """Smallest power-of-two multiple of 16 that is at least 4 times the model error."""
    k = 16.0
    while k < 4 * worst:
        k *= 2
    return k


def integrator_rows(o: Oracle, ty: str, rng: Lcg) -> list[tuple[str, ...]]:
    """Rows for ten integrators: O at 60 digits, S check (f64), X when scipy exists."""
    gf, fm = o.gf, o.fm
    ar, eps = gf.TYPES[ty]
    mpf = fm.mpf
    wt = {n: [to_type(float(x), ty) for x in fm.weights(k)] for n, k in gf.ORDERS.items()}
    wt["suzuki4"], wt["suzuki6"] = ([float(x) for x in o.suz.weights(k)] for k in (4, 6))
    rows: list[tuple[str, ...]] = []
    names = [*gf.INTEGRATORS, "leapfrog_kdk_compensated", "suzuki4", "suzuki6"]
    for fn in names:
        for case, (dt0, soft0) in enumerate([(0.05, 0.0), (-0.03, 0.0), (0.04, 0.02)]):
            mu, pos, vel = regular_system(rng, ty)
            steps, soft, dt = 6 + case, to_type(soft0, ty), to_type(dt0, ty)
            kind = "leapfrog_kdk" if fn.endswith("compensated") else fn
            body = [gf.conv(fm.MP, a) for a in (mu, pos, vel)]
            fm.run_integrator(fm.MP, kind, wt, fm.Bodies(*body), fm.Run(mpf(soft), mpf(dt), steps))
            exact = gf.flat(body[1], body[2])
            big_r = max(gf.norm_max(gf.conv(fm.MP, pos)), gf.norm_max(body[1]))
            big_v = max(gf.norm_max(gf.conv(fm.MP, vel)), gf.norm_max(body[2]))
            scale = [big_r] * 3 + [big_v] * 3
            if ty == "f64":
                sb = [gf.conv(fm.MP, a) for a in (mu, pos, vel)]
                fm.s_run_integrator(kind, wt, fm.Bodies(*sb), fm.Run(mpf(soft), mpf(dt), steps))
                for a, b in zip(exact, gf.flat(sb[1], sb[2]), strict=True):
                    if abs(a - b) > mpf(10) ** -30 * max(big_r, big_v):
                        sys.exit(f"route S differs: {fn} case {case}")
            fb = [gf.conv(ar, a) for a in (mu, pos, vel)]
            with o.np.errstate(all="ignore"):
                if fn.endswith("compensated"):
                    compensated_model(o, ar, fb, (soft, dt, steps))
                else:
                    fm.run_integrator(
                        ar, kind, wt, fm.Bodies(*fb), fm.Run(ar.c(soft), ar.c(dt), steps)
                    )
            model = gf.flat(fb[1], fb[2])
            worst = 0.0
            for i, (a, m) in enumerate(zip(exact, model, strict=True)):
                worst = max(worst, float(abs(mpf(float(m)) - a) / (scale[i % 6] * eps)))
            xs: list[str] = ["-"] * len(exact)
            if o.have_scipy:
                xf = fm.x_flow(mu, pos, vel, soft, dt * steps)
                if xf is not None:
                    xs = [fmt(x) for x in xf.ravel()]
            text = " ".join(
                fmt(x)
                for x in [
                    len(mu),
                    soft,
                    dt,
                    steps,
                    *mu,
                    *chain.from_iterable(pos),
                    *chain.from_iterable(vel),
                ]
            )
            rows.extend(
                (fn, ty, text, str(i), fmt(a), fmt(scale[i % 6]), "-", fmt(k_for(worst)), xs[i])
                for i, a in enumerate(exact)
            )
    return rows


def compensated_model(o: Oracle, ar: object, fb: list, run: tuple[float, float, int]) -> None:
    """Float model of the compensated leapfrog using the existing update rule."""
    fm = o.fm
    soft, dt, steps = run
    mu, pos, vel = fb
    pc = [[ar.c(0)] * 3 for _ in mu]  # type: ignore[attr-defined]
    vc = [[ar.c(0)] * 3 for _ in mu]  # type: ignore[attr-defined]
    h = ar.c(dt)  # type: ignore[attr-defined]
    half = h * ar.c(0.5)  # type: ignore[attr-defined]
    acc = fm.accelerations(ar, mu, pos, ar.c(soft))  # type: ignore[attr-defined]
    for _ in range(steps):
        o.glc.update(vel, acc, vc, half)
        o.glc.update(pos, vel, pc, h)
        acc = fm.accelerations(ar, mu, pos, ar.c(soft))  # type: ignore[attr-defined]
        o.glc.update(vel, acc, vc, half)


def kepler_rows(o: Oracle, ty: str) -> list[tuple[str, ...]]:
    """Fresh elliptic, parabolic and hyperbolic kepler_drift rows (O, S and float model)."""
    kd, mp, np = o.kd, o.mp, o.np
    typ = np.float32 if ty == "f32" else np.float64
    rows: list[tuple[str, ...]] = []
    eps = mp.mpf(float(np.finfo(typ).eps))
    # (gm, periapsis radius, speed squared factor 1 + e or None for exact parabola, dt list)
    regimes = [
        (0.8, 1.1, 1.35, [0.6, -1.7, 9.0]),
        (2.5, 1.25, None, [0.4, -2.2, 6.0]),
        (0.9, 0.7, 2.8, [0.5, -1.3, 4.0]),
    ]
    for gm, r, factor, dts in regimes:
        speed = 2.0 if factor is None else math.sqrt(gm * factor / r)
        for dt in dts:
            values = [float(typ(x)) for x in (gm, r, 0, 0, 0, speed, 0, dt)]
            oracle, independent = kd.universal(values, mp), kd.classical(values)
            scale = max(mp.mpf(1), *(abs(x) for x in oracle))
            if (
                max(abs(a - b) for a, b in zip(oracle, independent, strict=True))
                > scale * mp.mpf(10) ** -30
            ):
                sys.exit(f"route S differs: kepler_drift {values}")
            with np.errstate(all="ignore"):
                model = kd.universal(values, typ)
            worst = max(
                abs(mp.mpf(float(y)) - a) / (eps * scale)
                for y, a in zip(model, oracle, strict=True)
            )
            text = " ".join(fmt(x) for x in values)
            rows.extend(
                (
                    "kepler_drift",
                    ty,
                    text,
                    str(i),
                    mp.nstr(a, 40),
                    fmt(scale),
                    "-",
                    fmt(k_for(float(worst))),
                    "-",
                )
                for i, a in enumerate(oracle)
            )
    return rows


def wh_rows(o: Oracle, ty: str, rng: Lcg) -> list[tuple[str, ...]]:
    """Fresh Wisdom-Holman rows: O at 60 digits, float model bound."""
    mp, np = o.mp, o.np
    typ = np.float32 if ty == "f32" else np.float64
    eps = mp.mpf(float(np.finfo(typ).eps))
    rows: list[tuple[str, ...]] = []
    for steps in (3, 4, 5):
        mu0, p0, v0 = regular_system(rng, ty)
        mu = [typ(x) for x in mu0]
        p, v = [[typ(x) for x in s] for s in p0], [[typ(x) for x in s] for s in v0]
        dt = typ(0.06 * (1 + rng.random()))
        mpf = mp.mpf
        exact = o.wh_map(
            [mpf(float(x)) for x in mu],
            ([[mpf(float(x)) for x in s] for s in p], [[mpf(float(x)) for x in s] for s in v]),
            mpf(float(dt)),
            steps,
            mp,
        )
        with np.errstate(all="ignore"):
            model = o.wh_map(mu, (p, v), dt, steps, typ)
        scale = max(1.0, *(abs(float(x)) for x in exact), *(abs(x) for s in p0 + v0 for x in s))
        worst = max(
            abs(mpf(float(y)) - a) / (eps * scale) for y, a in zip(model, exact, strict=True)
        )
        text = " ".join(
            fmt(x)
            for x in [
                len(mu0),
                float(dt),
                steps,
                *mu0,
                *chain.from_iterable(p0),
                *chain.from_iterable(v0),
            ]
        )
        rows.extend(
            (
                "wisdom_holman",
                ty,
                text,
                str(i),
                mp.nstr(a, 40),
                fmt(scale),
                "-",
                fmt(k_for(float(worst))),
                "-",
            )
            for i, a in enumerate(exact)
        )
    return rows


def main() -> None:
    """Draw fresh inputs, evaluate the oracle and write the tsv."""
    rng = Lcg(20261206)
    known = fixture_numbers()

    def flat_(xs: list[list[float]]) -> list[float]:
        return list(chain.from_iterable(xs))

    try:
        mp_version = str(importlib.import_module("mpmath").__version__)
    except ImportError:
        mp_version = "SKIPPED(decimal-60 used)"
    rows: list[Row] = []
    for ty in ("f64", "f32"):

        def r(lo: float, hi: float, ty: str = ty) -> float:
            return to_type(lo + (hi - lo) * rng.random(), ty)

        for k in range(5):
            n = 3 + k % 3
            mu = [r(0.1, 3.0) for _ in range(n)]
            pos = [[r(-7.3, 7.3) for _ in range(3)] for _ in range(n)]
            vel = [[r(-1.9, 1.9) for _ in range(3)] for _ in range(n)]
            soft = r(0.0, 0.2) if k else 0.0
            # hill_radius: main range, near e = 0, near e = 1
            e = to_type([0.37, 1e-6, 0.999][k % 3] * (1 + 0.001 * rng.random()), ty)
            a, mb, mc = r(0.5, 30.0), r(1e-6, 1e-3), r(0.5, 2.0)
            cases = [
                ("momentum", [n, *mu, *flat_(vel)], momentum(mu, vel)),
                (
                    "energy",
                    [n, soft, *mu, *flat_(pos), *flat_(vel)],
                    energy(mu, pos, vel, soft),
                ),
                ("hill_radius", [a, e, mb, mc], hill(a, e, mb, mc)),
                (
                    "angular_momentum",
                    [n, *mu, *flat_(pos), *flat_(vel)],
                    angular(mu, pos, vel),
                ),
                (
                    "center_of_mass",
                    [n, *mu, *flat_(pos), *flat_(vel)],
                    com(mu, pos, vel),
                ),
                ("min_free_fall_time", [n, *mu, *flat_(pos)], free_fall(mu, pos)),
                (
                    "min_crossing_time",
                    [n, *flat_(pos), *flat_(vel)],
                    crossing(pos, vel),
                ),
                (
                    "accelerations",
                    [n, soft, *mu, *flat_(pos)],
                    accel(mu, pos, soft),
                ),
            ]
            for name, inputs, outs in cases:
                text = " ".join(fmt(x) for x in inputs)
                rows.extend((name, ty, text, idx, fmt(o), fmt(s)) for idx, o, s in outs)
    clash = [x for x in rows if all(float(t) in known for t in x[2].split()[2:])]
    if clash:
        sys.exit(f"input row equals a fixture row: {clash[0]!r}")
    oracle = Oracle()
    rng2 = Lcg(20261207)
    new_rows: list[tuple[str, ...]] = []
    for ty in ("f64", "f32"):
        new_rows += integrator_rows(oracle, ty, rng2)
        new_rows += kepler_rows(oracle, ty)
        new_rows += wh_rows(oracle, ty, rng2)
    scipy_note = "scipy present" if oracle.have_scipy else "scipy missing: X column is -"
    head = (
        f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp_version} upstream none"
        f"; {scipy_note}\n"
    )
    cols = "function\ttype\tinputs\tindex\toracle\tscale\tupstream\tk\tx\n"
    body = "".join("\t".join(map(str, x)) + "\t-\t-\t-\n" for x in rows)
    body += "".join("\t".join(x) + "\n" for x in new_rows)
    rows = [*rows, *new_rows]  # type: ignore[list-item]
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(head + cols + body)
    sys.stdout.write(f"wrote {len(rows)} rows\n")


if __name__ == "__main__":
    main()
