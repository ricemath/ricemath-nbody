"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Uses the standard library decimal module at 60 digits; the header names the mpmath
version when mpmath is installed. Never types a reference value.
Usage: python3 -I tools/sverif/fresh_points.py
"""

import contextlib
import importlib
import struct
import sys
from collections.abc import Callable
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


D0 = Decimal(0)


def _dot(a: list[Decimal], b: list[Decimal]) -> Decimal:
    return sum((x * y for x, y in zip(a, b, strict=True)), D0)


def _norm(a: list[Decimal]) -> Decimal:
    return _dot(a, a).sqrt()


def _cbrt(x: Decimal) -> Decimal:
    return D0 if x == 0 else (x.ln() / 3).exp()


def _atan_inv(n: int) -> Decimal:
    """Return atan(1/n) by its series."""
    x = Decimal(1) / n
    total, term, k = D0, x, 0
    while abs(term) > Decimal(10) ** -65:
        total += term / (2 * k + 1)
        term = -term * x * x
        k += 1
    return total


def _pi() -> Decimal:
    return 16 * _atan_inv(5) - 4 * _atan_inv(239)


def com_frame(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Positions then velocities minus the centre of mass (index 3 i + c, then 3 n + 3 i + c)."""
    total = sum(_d(mu), D0)
    out: Out = []
    for off, arr in ((0, pos), (3 * len(mu), vel)):
        for c in range(3):
            terms = [Decimal(m) * Decimal(a[c]) for m, a in zip(mu, arr, strict=True)]
            cm = sum(terms, D0) / total
            sa = sum((abs(t) for t in terms), D0) / total
            out.extend(
                (off + 3 * i + c, Decimal(a[c]) - cm, abs(Decimal(a[c])) + sa)
                for i, a in enumerate(arr)
            )
    return out


def jacobi_fwd(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Jacobi coordinates (index 3 k + c, velocities from 3 n)."""
    out: Out = []
    for off, arr in ((0, pos), (3 * len(mu), vel)):
        for c in range(3):
            mass = Decimal(mu[0])
            s = mass * Decimal(arr[0][c])
            sa = abs(s)
            for k in range(1, len(mu)):
                x = Decimal(arr[k][c])
                out.append((off + 3 * k + c, x - s / mass, abs(x) + sa / mass))
                s += Decimal(mu[k]) * x
                sa += Decimal(mu[k]) * abs(x)
                mass += Decimal(mu[k])
            out.append((off + c, s / mass, sa / mass))
    return out


def jacobi_inv(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Inverse transform; pos and vel hold Jacobi coordinates (same index as to_jacobi)."""
    out: Out = []
    for off, arr in ((0, pos), (3 * len(mu), vel)):
        for c in range(3):
            rho = [Decimal(a[c]) for a in arr]
            scale = sum((abs(x) for x in rho), D0)
            m = Decimal(mu[0])
            t = D0
            for j in range(1, len(mu)):
                m += Decimal(mu[j])
                t += Decimal(mu[j]) / m * rho[j]
            big = rho[0] - t
            out.append((off + c, big, scale))
            m = Decimal(mu[0])
            for k in range(1, len(mu)):
                out.append((off + 3 * k + c, rho[k] + big, scale))
                m += Decimal(mu[k])
                big += Decimal(mu[k]) / m * rho[k]
    return out


def closest(pos: list[list[float]]) -> Out | None:
    """Return indices i, j (scale 0) and distance of the closest pair; None when nearly tied."""
    d2s = sorted(
        (_dot(_sub(pos[j], pos[i]), _sub(pos[j], pos[i])), i, j)
        for i in range(len(pos))
        for j in range(i + 1, len(pos))
    )
    if d2s[1][0] < d2s[0][0] * Decimal("1.01"):
        return None
    d2, i, j = d2s[0]
    return [(0, Decimal(i), D0), (1, Decimal(j), D0), (2, d2.sqrt(), d2.sqrt())]


def lin_approach(
    r1: list[float], v1: list[float], r2: list[float], v2: list[float], dt: float
) -> Out:
    """Time (0) and distance (1) of closest approach on [0, dt]."""
    dr, dv = _sub(r2, r1), _sub(v2, v1)
    w = _dot(dv, dv)
    t = D0
    if w > 0:
        t = min(max(-_dot(dr, dv) / w, D0), Decimal(dt))
    d = _norm([a + t * b for a, b in zip(dr, dv, strict=True)])
    ts = _norm(dr) * _norm(dv) / w if w > 0 else D0
    return [(0, t, ts), (1, d, _norm(dr) + t * _norm(dv))]


def collision(
    r1: list[float], v1: list[float], r2: list[float], v2: list[float], lim: tuple[float, float]
) -> tuple[str, Decimal]:
    """Category (overlap, recede, miss, late, hit, edge) and the contact time."""
    rs, dt = lim
    dr, dv = _sub(r2, r1), _sub(v2, v1)
    a, b = _dot(dv, dv), _dot(dr, dv)
    c = _dot(dr, dr) - Decimal(rs) ** 2
    if c <= 0:
        return ("overlap" if c < -(Decimal(rs) ** 2) / 10 else "edge"), D0
    if b >= 0:
        return ("recede" if b > _norm(dr) * _norm(dv) / 10 else "edge"), D0
    disc = b * b - a * c
    if disc < 0:
        return ("miss" if -disc > b * b / 10 else "edge"), D0
    if disc < b * b / 10:
        return "edge", D0
    t = c / (-b + disc.sqrt())
    if Decimal(dt) < t:
        return ("late" if Decimal(dt) < t * Decimal("0.8") else "edge"), t
    return ("hit" if Decimal(dt) > t * Decimal("1.2") else "edge"), t


def virial(mu: list[float], pos: list[list[float]], vel: list[list[float]], soft: float) -> Out:
    """2 K / |W| with softened potential."""
    k2 = sum((Decimal(m) * _dot(_d(v), _d(v)) for m, v in zip(mu, vel, strict=True)), D0)
    pot = D0
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            d = _sub(pos[j], pos[i])
            pot += Decimal(mu[i]) * Decimal(mu[j]) / (_dot(d, d) + Decimal(soft) ** 2).sqrt()
    v = k2 / pot
    return [(0, v, abs(v))]


def changeover(r: float, rc: float) -> tuple[Out, Out]:
    """Fifth degree weight and its derivative; both are clamped outside the ramp."""
    width = Decimal(rc) * Decimal(9) / 10
    y = (Decimal(r) - Decimal(rc) / 10) / width
    if y <= 0:
        return [(0, D0, Decimal(1))], [(0, D0, D0)]
    if y >= 1:
        return [(0, Decimal(1), Decimal(1))], [(0, D0, D0)]
    w = y**3 * (10 + y * (6 * y - 15))
    dw = (30 * y**2 - 60 * y**3 + 30 * y**4) / width
    dy = (abs(Decimal(r)) + Decimal(rc) / 10 + width) / width  # size of the terms of y
    ds = (30 * y**2 + 60 * y**3 + 30 * y**4 + (60 * y + 180 * y**2 + 120 * y**3) * dy) / width
    return [(0, w, Decimal(1))], [(0, dw, ds)]


def mutual_hill(a1: float, a2: float, m1: float, m2: float, mc: float) -> Out:
    """Return cbrt((m1 + m2) / (3 mc)) (a1 + a2) / 2."""
    ratio = (Decimal(m1) + Decimal(m2)) / (3 * Decimal(mc))
    v = _cbrt(ratio) * (Decimal(a1) + Decimal(a2)) / 2
    return [(0, v, abs(v))]


def merge(
    a: tuple[float, list[float], list[float]], b: tuple[float, list[float], list[float]]
) -> Out:
    """Return the combined mu (0), position (1 to 3) and velocity (4 to 6) weighted by mu2 / mu."""
    (m1, r1, v1), (m2, r2, v2) = a, b
    mu = Decimal(m1) + Decimal(m2)
    w = Decimal(m2) / mu
    out: Out = [(0, mu, mu)]
    for off, p, q in ((1, r1, r2), (4, v1, v2)):
        for c in range(3):
            dx = Decimal(q[c]) - Decimal(p[c])
            out.append((off + c, Decimal(p[c]) + w * dx, abs(Decimal(p[c])) + w * abs(dx)))
    return out


def _centred(mu: list[float], pos: list[list[float]]) -> tuple[list[Decimal], list[list[Decimal]]]:
    total = sum(_d(mu), D0)
    cm = [
        sum((Decimal(m) * Decimal(p[c]) for m, p in zip(mu, pos, strict=True)), D0) / total
        for c in range(3)
    ]
    return cm, [[Decimal(p[c]) - cm[c] for c in range(3)] for p in pos]


def _inertia_scale(mu: list[float], pos: list[list[float]]) -> Decimal:
    cm, dd = _centred(mu, pos)
    return sum(
        (
            Decimal(m) * _norm(d) * (_norm(d) + _norm(_d(p)) + _norm(cm))
            for m, d, p in zip(mu, dd, pos, strict=True)
        ),
        D0,
    )


def inertia(mu: list[float], pos: list[list[float]]) -> Out:
    """Scalar moment of inertia."""
    _, dd = _centred(mu, pos)
    v = sum((Decimal(m) * _dot(d, d) for m, d in zip(mu, dd, strict=True)), D0)
    return [(0, v, _inertia_scale(mu, pos))]


def inertia_rate(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out:
    """Return 2 sum mu (r - R) . (v - V)."""
    cm, dd = _centred(mu, pos)
    vm, uu = _centred(mu, vel)
    v = 2 * sum((Decimal(m) * _dot(d, u) for m, d, u in zip(mu, dd, uu, strict=True)), D0)
    s = 2 * sum(
        (
            Decimal(m)
            * (
                _norm(d) * (_norm(u) + _norm(_d(w)) + _norm(vm))
                + _norm(u) * (_norm(_d(p)) + _norm(cm))
            )
            for m, d, u, p, w in zip(mu, dd, uu, pos, vel, strict=True)
        ),
        D0,
    )
    return [(0, v, s)]


def inertia_tens(mu: list[float], pos: list[list[float]]) -> Out:
    """Inertia tensor entries (index 3 a + b)."""
    _, dd = _centred(mu, pos)
    s = _inertia_scale(mu, pos)
    out: Out = []
    for a in range(3):
        for b in range(3):
            v = D0
            for m, d in zip(mu, dd, strict=True):
                v += Decimal(m) * ((_dot(d, d) if a == b else D0) - d[a] * d[b])
            out.append((3 * a + b, v, s))
    return out


def pair_a(mu: float, dr: list[float], dv: list[float]) -> Out:
    """Semi-major axis 1 / (2 / r - v^2 / mu), scaled by its condition number."""
    r = _norm(_d(dr))
    q = _dot(_d(dv), _d(dv)) / Decimal(mu)
    a = 1 / (2 / r - q)
    return [(0, a, abs(a) * (2 / r + q) / abs(2 / r - q))]


def pair_e(mu: float, dr: list[float], dv: list[float]) -> Out:
    """Return |(v^2 - mu / r) dr - (dr . dv) dv| / mu."""
    d, v = _d(dr), _d(dv)
    r, v2, m = _norm(d), _dot(v, v), Decimal(mu)
    p = _dot(d, v)
    vec = [(v2 - m / r) * x - p * y for x, y in zip(d, v, strict=True)]
    return [(0, _norm(vec) / m, (2 * v2 * r + m) / m)]


def min_period(mu: list[float], pos: list[list[float]], vel: list[list[float]]) -> Out | None:
    """Smallest 2 pi a sqrt(a / m) over bound pairs; None when none or ill-conditioned."""
    best = None
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            m = Decimal(mu[i]) + Decimal(mu[j])
            if m <= 0:
                continue
            dr, dv = _sub(pos[j], pos[i]), _sub(vel[j], vel[i])
            r = _norm(dr)
            q = _dot(dv, dv) / m
            w = 2 / r - q
            if w <= 0:
                continue
            a = 1 / w
            p = 2 * _pi() * a * (a / m).sqrt()
            if best is None or p < best[0]:
                best = (p, (2 / r + q) / w)
    if best is None or best[1] > 20:
        return None
    return [(0, best[0], best[0] * (1 + Decimal("1.5") * best[1]))]


def _fl(xs: list[list[float]]) -> list[float]:
    return list(chain.from_iterable(xs))


def _emit(rows: list[Row], ty: str, name: str, inputs: list[float], outs: Out) -> None:
    text = " ".join(fmt(x) for x in inputs)
    rows.extend((name, ty, text, idx, fmt(o), fmt(s)) for idx, o, s in outs)


def _vec(r: Callable[[float, float], float], lo: float, hi: float) -> list[float]:
    return [r(lo, hi) for _ in range(3)]


def _geometry(rows: list[Row], ty: str, rng: Lcg, k: int, st: tuple[int, list[float]]) -> None:
    """Closest pair and minimum pair period."""
    n, mu = st
    nmu = [n, *mu]
    pos = [_vec(r, -7.3, 7.3) for _ in range(n)]

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    # closest_pair: draw until the closest pair is clear of a tie
    while (cl := closest(pos)) is None:
        pos = [_vec(r, -7.3, 7.3) for _ in range(n)]
    _emit(rows, ty, "closest_pair", [n, *_fl(pos)], cl)
    # min_pair_period: bound pairs needed; slow bodies close together
    while True:
        pos2 = [_vec(r, -3.0, 3.0) for _ in range(n)]
        vel2 = [_vec(r, -0.6, 0.6) for _ in range(n)]
        mp = min_period(mu, pos2, vel2)
        if mp is not None:
            break
    _emit(rows, ty, "min_pair_period", [*nmu, *_fl(pos2), *_fl(vel2)], mp)


def _approach(rows: list[Row], ty: str, rng: Lcg, k: int) -> None:
    """Closest approach on straight paths."""

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    # linear_closest_approach: interior, dt clamp, receding clamp, equal velocity, dt = 0
    r1, v1, r2 = _vec(r, -5, 5), _vec(r, -1, 1), _vec(r, -5, 5)
    v2 = _vec(r, -1, 1)
    dt = r(20.0, 50.0)
    if k == 0:
        v2 = [to_type(a - 0.3 * (b - c), ty) for a, b, c in zip(v1, r2, r1, strict=True)]
    elif k == 1:
        dt = r(0.01, 0.2)
        v2 = [to_type(a - 0.3 * (b - c), ty) for a, b, c in zip(v1, r2, r1, strict=True)]
    elif k == 2:
        v2 = [to_type(a + 0.3 * (b - c), ty) for a, b, c in zip(v1, r2, r1, strict=True)]
    elif k == 3:
        v2 = list(v1)
    else:
        dt = 0.0
    _emit(
        rows,
        ty,
        "linear_closest_approach",
        [*r1, *v1, *r2, *v2, dt],
        lin_approach(r1, v1, r2, v2, dt),
    )


def _collide(rows: list[Row], ty: str, rng: Lcg, k: int) -> None:
    """Collision time of two spheres."""

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    # linear_collision_time: hit, late, receding, miss, overlap
    want = ["hit", "late", "recede", "miss", "overlap"][k]
    while True:
        r1, v1, v2, r2 = _vec(r, -5, 5), _vec(r, -1, 1), _vec(r, -1, 1), _vec(r, -5, 5)
        if want == "overlap":
            r2 = [to_type(a + 0.2 * (b - 0.5), ty) for a, b in zip(r1, _vec(r, 0, 1), strict=True)]
        rs = r(0.3, 1.0)
        cat, t = collision(r1, v1, r2, v2, (rs, 1e9))
        dt = r(1.0, 40.0)
        if want in ("late", "hit") and cat == "hit":
            dt = to_type(float(t) * (0.5 if want == "late" else 1.6), ty)
        elif cat != want:
            continue
        if collision(r1, v1, r2, v2, (rs, dt))[0] == want:
            break
    res = fmt(t) if want == "hit" else ("0" if want == "overlap" else "nan")
    text = " ".join(fmt(x) for x in [*r1, *v1, *r2, *v2, rs, dt])
    rows.append(("linear_collision_time", ty, text, 0, res, fmt(t) if want == "hit" else "0"))


def _smooth(rows: list[Row], ty: str, rng: Lcg, k: int) -> None:
    """Changeover, mutual Hill radius and merge."""

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    # changeover: below, inside the ramp (three places), above
    rc = r(0.5, 4.0)
    rr = [0.05 * rc, 0.1 * rc, 0.4 * rc, rc, 1.7 * rc][k]
    rr = to_type(rr + (0.03 * rc * rng.random() if k == 2 else 0.0), ty)
    for name, outs in zip(
        ("changeover_weight", "changeover_weight_derivative"), changeover(rr, rc), strict=True
    ):
        _emit(rows, ty, name, [rr, rc], outs)
    # mutual Hill radius: bodies, a test particle, a heavy central mass
    a1, a2 = r(0.5, 20.0), r(0.5, 20.0)
    m1, m2 = r(1e-6, 1e-3), r(1e-6, 1e-3)
    m1 = 0.0 if k == 2 else m1
    mc = r(0.5, 2.0) if k != 3 else r(1e3, 1e5)
    _emit(rows, ty, "mutual_hill_radius", [a1, a2, m1, m2, mc], mutual_hill(a1, a2, m1, m2, mc))
    # merge_pair: bodies, a test particle first, a test particle second
    ma, mb = r(0.1, 3.0), r(0.1, 3.0)
    ma = 0.0 if k == 2 else ma
    mb = 0.0 if k == 3 else mb
    ra, va, rb, vb = _vec(r, -6, 6), _vec(r, -2, 2), _vec(r, -6, 6), _vec(r, -2, 2)
    _emit(rows, ty, "merge_pair", [ma, *ra, *va, mb, *rb, *vb], merge((ma, ra, va), (mb, rb, vb)))


def _pairs(rows: list[Row], ty: str, rng: Lcg, k: int) -> None:
    """Pair semi-major axis and eccentricity."""

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    # pair elements: fraction f = v^2 r / mu from bound to unbound; k = 0 is circular
    f = [1.0, 0.3, 0.8, 2.6, 3.5][k]
    mp_ = r(0.5, 3.0)
    dr = _vec(r, -3, 3)
    rad = _norm(_d(dr))
    if k == 0:
        helper = _vec(r, -1, 1)
        raw = _cross(_d(dr), _d(helper))
        nr = _norm(raw)
        sp = (Decimal(f) * Decimal(mp_) / rad).sqrt()
        dv = [to_type(float(x / nr * sp), ty) for x in raw]
    else:
        u = _vec(r, -1, 1)
        nu = _norm(_d(u))
        sp = (Decimal(f) * Decimal(mp_) / rad).sqrt()
        dv = [to_type(float(Decimal(x) / nu * sp), ty) for x in u]
    _emit(rows, ty, "pair_semi_major_axis", [mp_, *dr, *dv], pair_a(mp_, dr, dv))
    _emit(rows, ty, "pair_eccentricity", [mp_, *dr, *dv], pair_e(mp_, dr, dv))


def closed_rows(ty: str, rng: Lcg) -> list[Row]:
    """Fresh rows of the closed forms and coordinate transforms for one float type."""
    rows: list[Row] = []

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    for k in range(5):
        n = 3 + k % 3
        mu = [r(0.1, 3.0) for _ in range(n)]
        if k == 2:
            mu[-1] = 0.0  # a test particle in the last place
        pos = [_vec(r, -7.3, 7.3) for _ in range(n)]
        vel = [_vec(r, -1.9, 1.9) for _ in range(n)]
        nmu = [n, *mu]
        _emit(
            rows,
            ty,
            "to_center_of_mass_frame",
            [*nmu, *_fl(pos), *_fl(vel)],
            com_frame(mu, pos, vel),
        )
        _emit(rows, ty, "to_jacobi", [*nmu, *_fl(pos), *_fl(vel)], jacobi_fwd(mu, pos, vel))
        _emit(rows, ty, "from_jacobi", [*nmu, *_fl(pos), *_fl(vel)], jacobi_inv(mu, pos, vel))
        soft = r(0.0, 0.2) if k else 0.0
        _emit(
            rows,
            ty,
            "virial_ratio",
            [n, soft, *mu, *_fl(pos), *_fl(vel)],
            virial(mu, pos, vel, soft),
        )
        _emit(rows, ty, "moment_of_inertia", [*nmu, *_fl(pos)], inertia(mu, pos))
        _emit(
            rows,
            ty,
            "moment_of_inertia_rate",
            [*nmu, *_fl(pos), *_fl(vel)],
            inertia_rate(mu, pos, vel),
        )
        _emit(rows, ty, "inertia_tensor", [*nmu, *_fl(pos)], inertia_tens(mu, pos))
        st = (n, mu)
        _geometry(rows, ty, rng, k, st)
        _approach(rows, ty, rng, k)
        _collide(rows, ty, rng, k)
        _smooth(rows, ty, rng, k)
        _pairs(rows, ty, rng, k)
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
    rng2 = Lcg(20261207)
    for ty in ("f64", "f32"):
        rows.extend(closed_rows(ty, rng2))
    clash = [x for x in rows if all(float(t) in known for t in (x[2].split()[2:] or x[2].split()))]
    if clash:
        sys.exit(f"input row equals a fixture row: {clash[0]!r}")
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp_version} upstream none\n"
    cols = "function\ttype\tinputs\tindex\toracle\tscale\tupstream\n"
    body = "".join("\t".join(map(str, x)) + "\t-\n" for x in rows)
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(head + cols + body)
    sys.stdout.write(f"wrote {len(rows)} rows\n")


if __name__ == "__main__":
    main()
