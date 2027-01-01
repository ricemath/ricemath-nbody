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
from collections.abc import Callable, Iterable
from decimal import Context, Decimal, setcontext
from functools import partial
from itertools import chain, combinations, product
from pathlib import Path

setcontext(Context(prec=60))
ROOT = Path(__file__).resolve().parents[2]
DATE = "2026-12-26"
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
F = list[float]
Vs = list[F]
Dv = list[Decimal]
Rnd = Callable[[float, float], float]


def _s(xs: Iterable[Decimal]) -> Decimal:
    return sum(xs, D0)


def _dot(a: Dv, b: Dv) -> Decimal:
    return _s(x * y for x, y in zip(a, b, strict=True))


def _norm(a: Dv) -> Decimal:
    return _dot(a, a).sqrt()


def _pi() -> Decimal:
    def atan_inv(n: int) -> Decimal:
        x = Decimal(1) / n
        total, term, k = D0, x, 0
        while abs(term) > Decimal(10) ** -65:
            total, term, k = total + term / (2 * k + 1), -term * x * x, k + 1
        return total

    return 16 * atan_inv(5) - 4 * atan_inv(239)


def _cols(mu: F, pos: Vs, vel: Vs, fn: Callable[[int, int, Dv], Out]) -> Out:
    """Apply fn(offset, axis, column) to each position and velocity axis (index off + 3 i + c)."""
    arrs = ((0, pos), (3 * len(mu), vel))
    return [r for off, a in arrs for c in range(3) for r in fn(off, c, [Decimal(p[c]) for p in a])]


def com_frame(mu: F, pos: Vs, vel: Vs) -> Out:
    """Positions and velocities minus the centre of mass."""
    w = _d(mu)

    def one(off: int, c: int, x: Dv) -> Out:
        t = [m * v for m, v in zip(w, x, strict=True)]
        cm, sa = _s(t) / _s(w), _s(map(abs, t)) / _s(w)
        return [(off + 3 * i + c, v - cm, abs(v) + sa) for i, v in enumerate(x)]

    return _cols(mu, pos, vel, one)


def jacobi_fwd(mu: F, pos: Vs, vel: Vs) -> Out:
    """Jacobi coordinates; the barycentre sits at index c."""
    w = _d(mu)

    def one(off: int, c: int, x: Dv) -> Out:
        m, s, sa, out = w[0], w[0] * x[0], abs(w[0] * x[0]), []
        for k in range(1, len(w)):
            out.append((off + 3 * k + c, x[k] - s / m, abs(x[k]) + sa / m))
            s, sa, m = s + w[k] * x[k], sa + w[k] * abs(x[k]), m + w[k]
        return [*out, (off + c, s / m, sa / m)]

    return _cols(mu, pos, vel, one)


def jacobi_inv(mu: F, pos: Vs, vel: Vs) -> Out:
    """Inverse transform; pos and vel hold Jacobi coordinates."""
    w = _d(mu)
    m = [_s(w[: k + 1]) for k in range(len(w))]

    def one(off: int, c: int, x: Dv) -> Out:
        big = x[0] - _s(w[j] / m[j] * x[j] for j in range(1, len(w)))
        sc, out = _s(map(abs, x)), [(off + c, big, _s(map(abs, x)))]
        for k in range(1, len(w)):
            out.append((off + 3 * k + c, x[k] + big, sc))
            big += w[k] / m[k] * x[k]
        return out

    return _cols(mu, pos, vel, one)


def closest(pos: Vs) -> Out | None:
    """Return the indices (scale 0) and distance of the closest pair; None when nearly tied."""
    ds = sorted(
        (_dot(d := _sub(pos[j], pos[i]), d), j, i) for i in range(len(pos)) for j in range(i)
    )
    if ds[1][0] < ds[0][0] * Decimal("1.01"):
        return None
    return [
        (0, Decimal(ds[0][1]), D0),
        (1, Decimal(ds[0][2]), D0),
        (2, ds[0][0].sqrt(), ds[0][0].sqrt()),
    ]


def lin_approach(r1: F, v1: F, r2: F, v2: F, dt: float) -> Out:
    """Time (0) and distance (1) of closest approach on [0, dt]."""
    dr, dv = _sub(r2, r1), _sub(v2, v1)
    w = _dot(dv, dv)
    t = min(max(-_dot(dr, dv) / w, D0), Decimal(dt)) if w > 0 else D0
    d = _norm([a + t * b for a, b in zip(dr, dv, strict=True)])
    return [(0, t, _norm(dr) * _norm(dv) / w if w > 0 else D0), (1, d, _norm(dr) + t * _norm(dv))]


def collision(r1: F, v1: F, r2: F, v2: F, lim: tuple[float, float]) -> tuple[str, Decimal]:
    """Category (overlap, recede, miss, late, hit) and the contact time; lim is (radius, dt)."""
    (rs, dt), dr, dv = lim, _sub(r2, r1), _sub(v2, v1)
    a, b, c = _dot(dv, dv), _dot(dr, dv), _dot(dr, dr) - Decimal(rs) ** 2
    if c <= 0 or b >= 0 or (disc := b * b - a * c) < 0:
        return ("overlap" if c <= 0 else "recede" if b >= 0 else "miss"), D0
    t = c / (-b + disc.sqrt())
    return ("late" if Decimal(dt) < t else "hit"), t


def virial(mu: F, pos: Vs, vel: Vs, soft: float) -> Out:
    """2 K / |W| with softened potential."""
    k2 = _s(Decimal(m) * _dot(_d(v), _d(v)) for m, v in zip(mu, vel, strict=True))
    pairs = [(i, j, _sub(pos[j], pos[i])) for i in range(len(mu)) for j in range(i)]
    soft2 = Decimal(soft) ** 2
    pot = _s(Decimal(mu[i]) * Decimal(mu[j]) / (_dot(d, d) + soft2).sqrt() for i, j, d in pairs)
    return [(0, k2 / pot, abs(k2 / pot))]


def changeover(r: float, rc: float) -> tuple[Out, Out]:
    """Fifth degree weight and its derivative; both are clamped outside the ramp."""
    width = Decimal(rc) * Decimal(9) / 10
    y = (Decimal(r) - Decimal(rc) / 10) / width
    if not 0 < y < 1:
        return [(0, Decimal(int(y >= 1)), Decimal(1))], [(0, D0, D0)]
    dy = (abs(Decimal(r)) + Decimal(rc) / 10 + width) / width  # size of the terms of y
    ds = (30 * y**2 + 60 * y**3 + 30 * y**4 + (60 * y + 180 * y**2 + 120 * y**3) * dy) / width
    dw = (30 * y**2 - 60 * y**3 + 30 * y**4) / width
    return [(0, y**3 * (10 + y * (6 * y - 15)), Decimal(1))], [(0, dw, ds)]


def mutual_hill(a1: float, a2: float, m1: float, m2: float, mc: float) -> Out:
    """Return cbrt((m1 + m2) / (3 mc)) (a1 + a2) / 2."""
    ratio = (Decimal(m1) + Decimal(m2)) / (3 * Decimal(mc))
    v = (ratio.ln() / 3).exp() * (Decimal(a1) + Decimal(a2)) / 2 if ratio else D0
    return [(0, v, abs(v))]


def merge(a: tuple[float, F, F], b: tuple[float, F, F]) -> Out:
    """Return the combined mu (0), position (1 to 3) and velocity (4 to 6) weighted by mu2 / mu."""
    (m1, r1, v1), (m2, r2, v2) = a, b
    mu = Decimal(m1) + Decimal(m2)
    w, out = Decimal(m2) / mu, [(0, mu, mu)]
    for off, p, q in ((1, r1, r2), (4, v1, v2)):
        dx = _sub(q, p)
        out += [
            (off + c, Decimal(p[c]) + w * dx[c], abs(Decimal(p[c])) + w * abs(dx[c]))
            for c in range(3)
        ]
    return out


def _cen(mu: F, pos: Vs) -> tuple[Dv, Dv, list[Dv]]:
    w = _d(mu)
    cm = [_s(m * Decimal(p[c]) for m, p in zip(w, pos, strict=True)) / _s(w) for c in range(3)]
    return w, cm, [[Decimal(p[c]) - cm[c] for c in range(3)] for p in pos]


def inertia(mu: F, pos: Vs, vel: Vs) -> tuple[Out, Out, Out]:
    """Moment of inertia, its rate (2 sum mu (r - R) . (v - V)) and the tensor (index 3 a + b)."""
    w, cm, dd = _cen(mu, pos)
    _, vm, uu = _cen(mu, vel)
    n = _norm
    s = _s(m * n(d) * (n(d) + n(_d(p)) + n(cm)) for m, d, p in zip(w, dd, pos, strict=True))
    rate = 2 * _s(m * _dot(d, u) for m, d, u in zip(w, dd, uu, strict=True))
    terms = zip(w, dd, uu, pos, vel, strict=True)
    rs = 2 * _s(
        m * (n(d) * (n(u) + n(_d(q)) + n(vm)) + n(u) * (n(_d(p)) + n(cm)))
        for m, d, u, p, q in terms
    )
    tens = [
        (
            3 * a + b,
            _s(
                m * ((_dot(d, d) if a == b else D0) - d[a] * d[b])
                for m, d in zip(w, dd, strict=True)
            ),
            s,
        )
        for a, b in product(range(3), range(3))
    ]
    return [(0, _s(m * _dot(d, d) for m, d in zip(w, dd, strict=True)), s)], [(0, rate, rs)], tens


def pair_elements(mu: float, dr: F, dv: F) -> tuple[Out, Out]:
    """Semi-major axis 1 / (2 / r - v^2 / mu) with its condition number, and the eccentricity."""
    d, v, m = _d(dr), _d(dv), Decimal(mu)
    r, v2, p = _norm(d), _dot(v, v), _dot(d, v)
    a, q = 1 / (2 / r - v2 / m), v2 / m
    vec = [(v2 - m / r) * x - p * y for x, y in zip(d, v, strict=True)]
    return [(0, a, abs(a) * (2 / r + q) / abs(2 / r - q))], [
        (0, _norm(vec) / m, (2 * v2 * r + m) / m)
    ]


def min_period(mu: F, pos: Vs, vel: Vs) -> Out | None:
    """Smallest 2 pi a sqrt(a / m) over bound pairs; None when none or ill-conditioned."""
    best: tuple[Decimal, Decimal] | None = None
    for i, j in combinations(range(len(mu)), 2):
        m, r = Decimal(mu[i]) + Decimal(mu[j]), _norm(_sub(pos[j], pos[i]))
        q = _dot(dv := _sub(vel[j], vel[i]), dv) / m if m > 0 else D0
        if m > 0 and (w := 2 / r - q) > 0:
            p = 2 * _pi() * (a := 1 / w) * (a / m).sqrt()
            best = (p, (2 / r + q) / w) if best is None or p < best[0] else best
    if best is None or best[1] > 20:
        return None
    return [(0, best[0], best[0] * (1 + Decimal("1.5") * best[1]))]


def _fl(xs: Vs) -> F:
    return list(chain.from_iterable(xs))


def _vec(r: Rnd, lo: float, hi: float) -> F:
    return [r(lo, hi) for _ in range(3)]


def _emit(rows: list[Row], ty: str, name: str, inputs: F, outs: Out) -> None:
    text = " ".join(fmt(x) for x in inputs)
    rows.extend((name, ty, text, idx, fmt(o), fmt(s)) for idx, o, s in outs)


def _collide(emit: Callable[[str, F, Out], None], ty: str, r: Rnd, want: str) -> None:
    """Collision time for one outcome, stable under 5 % radius and 20 % interval changes."""
    while True:
        r1, v1, v2, r2 = _vec(r, -5, 5), _vec(r, -1, 1), _vec(r, -1, 1), _vec(r, -5, 5)
        if want == "overlap":
            r2 = [to_type(a + 0.2 * b, ty) for a, b in zip(r1, _vec(r, 0, 1), strict=True)]
        rs = r(0.3, 1.0)
        t = collision(r1, v1, r2, v2, (rs, 1e9))[1]
        dt = (
            to_type(float(t) * (0.5 if want == "late" else 1.6), ty)
            if want in ("hit", "late")
            else r(1.0, 40.0)
        )
        cats = {
            collision(r1, v1, r2, v2, (rs * f, dt * g))[0]
            for f in (0.95, 1.05)
            for g in (0.8, 1, 1.2)
        }
        if cats == {want}:
            break
    val = t if want == "hit" else Decimal("0" if want == "overlap" else "nan")
    emit(
        "linear_collision_time",
        [*r1, *v1, *r2, *v2, rs, dt],
        [(0, val, t if want == "hit" else D0)],
    )


def _paths(rows: list[Row], ty: str, r: Rnd, k: int) -> None:
    """Closest approach, collision time and the pair elements for scenario k."""
    emit = partial(_emit, rows, ty)
    # linear_closest_approach: interior, dt clamp, receding clamp, equal velocity, dt = 0
    r1, v1, r2, v2 = _vec(r, -5, 5), _vec(r, -1, 1), _vec(r, -5, 5), _vec(r, -1, 1)
    if k < 3:
        v2 = [
            to_type(a + (0.3 if k == 2 else -0.3) * (b - c), ty)
            for a, b, c in zip(v1, r2, r1, strict=True)
        ]
    v2 = v1 if k == 3 else v2
    dt = 0.0 if k == 4 else r(0.01, 0.2) if k == 1 else r(20.0, 50.0)
    emit("linear_closest_approach", [*r1, *v1, *r2, *v2, dt], lin_approach(r1, v1, r2, v2, dt))
    _collide(emit, ty, r, ("hit", "late", "recede", "miss", "overlap")[k])
    # pair elements: f = v^2 r / mu from bound to unbound; k = 0 is circular
    mp, dr, u = r(0.5, 3.0), _vec(r, -3, 3), _d(_vec(r, -1, 1))
    u = _cross(_d(dr), u) if k == 0 else u
    sp = (Decimal((1.0, 0.3, 0.8, 2.6, 3.5)[k]) * Decimal(mp) / _norm(_d(dr))).sqrt()
    dv = [to_type(float(x / _norm(u) * sp), ty) for x in u]
    for name, out in zip(
        ("pair_semi_major_axis", "pair_eccentricity"), pair_elements(mp, dr, dv), strict=True
    ):
        emit(name, [mp, *dr, *dv], out)


def _smooth(rows: list[Row], ty: str, r: Rnd, k: int) -> None:
    """Changeover, mutual Hill radius and merge for scenario k."""
    emit = partial(_emit, rows, ty)
    rc = r(0.5, 4.0)  # below, inside the ramp (three places), above
    rr = to_type((0.05, 0.1, 0.4, 1.0, 1.7)[k] * rc + (0.03 * rc * r(0, 1) if k == 2 else 0.0), ty)
    for name, outs in zip(
        ("changeover_weight", "changeover_weight_derivative"), changeover(rr, rc), strict=True
    ):
        emit(name, [rr, rc], outs)
    a1, a2, m1, m2, mc = r(0.5, 20.0), r(0.5, 20.0), r(1e-6, 1e-3), r(1e-6, 1e-3), r(0.5, 2.0)
    m1, mc = (0.0 if k == 2 else m1), (r(1e3, 1e5) if k == 3 else mc)  # test particle, heavy centre
    emit("mutual_hill_radius", [a1, a2, m1, m2, mc], mutual_hill(a1, a2, m1, m2, mc))
    ma, mb = (0.0 if k == 2 else r(0.1, 3.0)), (0.0 if k == 3 else r(0.1, 3.0))  # a test particle
    ra, va, rb, vb = _vec(r, -6, 6), _vec(r, -2, 2), _vec(r, -6, 6), _vec(r, -2, 2)
    emit("merge_pair", [ma, *ra, *va, mb, *rb, *vb], merge((ma, ra, va), (mb, rb, vb)))


def closed_rows(ty: str, rng: Lcg) -> list[Row]:
    """Fresh rows of the closed forms and coordinate transforms for one float type."""
    rows: list[Row] = []
    emit = partial(_emit, rows, ty)

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    def bodies(n: int, a: float) -> Vs:
        return [_vec(r, -a, a) for _ in range(n)]

    for k in range(5):
        n = 3 + k % 3
        mu = [r(0.1, 3.0) for _ in range(n)]
        mu[-1] = 0.0 if k == 2 else mu[-1]  # a test particle in the last place
        pos, vel, soft = bodies(n, 7.3), bodies(n, 1.9), r(0.0, 0.2) if k else 0.0
        pv, head = [*_fl(pos), *_fl(vel)], [n, *mu]
        emit("to_center_of_mass_frame", [*head, *pv], com_frame(mu, pos, vel))
        emit("to_jacobi", [*head, *pv], jacobi_fwd(mu, pos, vel))
        emit("from_jacobi", [*head, *pv], jacobi_inv(mu, pos, vel))
        emit("virial_ratio", [n, soft, *mu, *pv], virial(mu, pos, vel, soft))
        names = ("moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor")
        for name, out, args in zip(
            names, inertia(mu, pos, vel), (_fl(pos), pv, _fl(pos)), strict=True
        ):
            emit(name, [*head, *args], out)
        while (cl := closest(pos)) is None:  # draw again while the closest pair is tied
            pos = bodies(n, 7.3)
        emit("closest_pair", [n, *_fl(pos)], cl)
        mp = None
        while mp is None:  # bound pairs needed: slow bodies close together
            pos, vel = bodies(n, 3.0), bodies(n, 0.6)
            mp = min_period(mu, pos, vel)
        emit("min_pair_period", [*head, *_fl(pos), *_fl(vel)], mp)
        _paths(rows, ty, r, k)
        _smooth(rows, ty, r, k)
    return rows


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
    if fn == "wisdom_holman":
        n, dt, steps = int(xs[0]), mpf(xs[1]), int(xs[2])
        mu = _mpv(o, xs[3 : 3 + n])
        pos = [_mpv(o, p) for p in _grp(xs[3 + n : 3 + 4 * n])]
        vel = [_mpv(o, v) for v in _grp(xs[3 + 4 * n :])]
        route = runpy.run_path(str(ROOT / "tools/sverif/split_routes.py"))
        return (o.wh_map(mu, (pos, vel), dt, steps, o.mp),
                route["wisdom_holman"](mu, pos, vel, dt, steps))
    wt = {n: [to_type(float(x), ty) for x in fm.weights(k)] for n, k in gf.ORDERS.items()}
    wt["suzuki4"], wt["suzuki6"] = ([float(x) for x in o.suz.weights(k)] for k in (4, 6))
    wt["yoshida6"] = [to_type(float(x), ty) for x in fm.seven_stage_weights()]
    rows: list[tuple[str, ...]] = []
    # yoshida6 is replayed from its own fixture file, not from this table (capi/ does not read it).
    names = [n for n in gf.INTEGRATORS if n != "yoshida6"]
    names += ["leapfrog_kdk_compensated", "suzuki4", "suzuki6"]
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


def _mpm() -> types.ModuleType:
    """Return the mpmath module, imported when first needed."""
    return importlib.import_module("mpmath")


def _mp_weight(r: float, rc: float) -> float:
    """Fifth degree changeover weight with mpmath numbers (independent of the crate)."""
    y = (r - rc / 10) / (rc * 9 / 10)
    return 0 * y if y <= 0 else (1 + 0 * y if y >= 1 else y**3 * (10 + y * (6 * y - 15)))


def _mp_weight_d(r: float, rc: float) -> float:
    """Differentiate the weight with respect to r, by mpmath differentiation."""
    mp = _mpm().mp
    return mp.diff(lambda t: _mp_weight(t, rc), r)


def _uq(
    fn: Callable[..., float], xs: list[float], sig: list[float], nat: list | None = None
) -> Out:
    """Value, the gradient from mpmath derivatives, and sqrt(sum (g s)^2) (uncorrelated).

    nat: optional natural scale of each output (value, gradient, std_dev); the scale of an output
    is then max(|output|, natural scale), so a clamped or near-zero output has a fair bound.
    """
    mpm = _mpm()
    mp, mpf, sqrt = mpm.mp, mpm.mpf, mpm.sqrt
    m = [mpf(x) for x in xs]
    out = [fn(*m)]
    grads = [mp.diff(lambda t, i=i: fn(*m[:i], t, *m[i + 1 :]), m[i]) for i in range(len(m))]
    out += grads
    out.append(sqrt(sum((g * mpf(s)) ** 2 for g, s in zip(grads, sig, strict=True))))
    nat = nat or [0] * len(out)
    return [(i, Decimal(str(v)), Decimal(str(max(abs(v), mpf(nat[i]))))) for i, v in enumerate(out)]


def _mp_dkd(mu: list[float], pos: Vs, vel: Vs, run: tuple[float, int, list[float]]) -> Out:
    """Yoshida solution A: seven DKD leapfrog sub-steps with weights w, at 50 digits."""
    mpf = _mpm().mpf
    dt, steps, w = run
    p = [[mpf(c) for c in b] for b in pos]
    v = [[mpf(c) for c in b] for b in vel]
    m = [mpf(c) for c in mu]
    for _ in range(steps):
        for wi in w:
            h = mpf(wi) * mpf(dt)
            p = [
                [c + h / 2 * d for c, d in zip(b, u, strict=True)]
                for b, u in zip(p, v, strict=True)
            ]
            for i in range(len(p)):
                a = [mpf(0)] * 3
                for j in range(len(p)):
                    if j != i:
                        d = [p[j][k] - p[i][k] for k in range(3)]
                        r3 = sum(c * c for c in d) ** mpf(1.5)
                        a = [a[k] + m[j] * d[k] / r3 for k in range(3)]
                v[i] = [v[i][k] + h * a[k] for k in range(3)]
            p = [
                [c + h / 2 * d for c, d in zip(b, u, strict=True)]
                for b, u in zip(p, v, strict=True)
            ]
    flat = [*chain.from_iterable(p), *chain.from_iterable(v)]
    scale = max(abs(c) for c in flat)
    return [(i, Decimal(str(c)), Decimal(str(scale))) for i, c in enumerate(flat)]


def _yoshida_case(r: Callable[[float, float], float], ty: str, k: int) -> tuple[list[float], Out]:
    """Draw one yoshida6 state and evaluate its mpmath solution."""
    mpf = _mpm().mpf
    w1, w2, w3 = (mpf(s) for s in ("-1.17767998417887", "0.235573213359357", "0.784513610477560"))
    w = [to_type(float(c), ty) for c in (w3, w2, w1, 1 - 2 * (w1 + w2 + w3), w1, w2, w3)]
    n = 2 + k % 2
    mu = [r(0.5, 1.5)] + [r(1e-3, 0.2) for _ in range(n - 1)]
    pos = [_vec(r, -1.0, 1.0) for _ in range(n)]
    pos[0] = [0.0, 0.0, 0.0]
    pos[1] = [r(0.8, 1.6), r(-0.3, 0.3), r(-0.1, 0.1)]
    vel = [[0.0, 0.0, 0.0]] + [_vec(r, -0.8, 0.8) for _ in range(n - 1)]
    vel[1] = [r(-0.1, 0.1), r(0.7, 1.0), r(-0.05, 0.05)]
    dt, steps = r(0.01, 0.05), 1 + k
    flat = [*chain.from_iterable(pos), *chain.from_iterable(vel)]
    return [n, dt, steps, *mu, *flat], _mp_dkd(mu, pos, vel, (dt, steps, w))


def _changeover_cases(
    r: Callable[[float, float], float], rng: Lcg, ty: str
) -> list[tuple[str, list[float], Out]]:
    """Draw changeover points in the ramp, near each end and in both clamped regimes."""
    cases: list[tuple[str, list[float], Out]] = []
    for k, f in enumerate((0.31, 0.0999, 0.1001, 0.9999, 1.0001, 0.05)):
        rc = r(0.5, 20.0)
        x = to_type(rc * f * (1 + 1e-3 * rng.random()), ty)
        sg = [to_type(1e-3 * x, ty), to_type(1e-3 * rc, ty)]
        if k > 2:
            sg = [to_type(1e-4 * x, ty), 0.0]
        wd = rc * 0.9
        nat_w = [1, 1 / wd, 1 / rc, sg[0] / wd + sg[1] / rc]
        nat_d = [1 / wd, 1 / wd**2, 1 / (wd * rc), sg[0] / wd**2 + sg[1] / (wd * rc)]
        cases.extend(
            (
                ("changeover_weight_u", [x, rc, *sg], _uq(_mp_weight, [x, rc], sg, nat_w)),
                (
                    "changeover_weight_derivative_u",
                    [x, rc, *sg],
                    _uq(_mp_weight_d, [x, rc], sg, nat_d),
                ),
            )
        )
    return cases


def family_rows(ty: str, rng: Lcg) -> list[Row]:
    """Fresh rows for the functions added since 2026-12-08, evaluated with mpmath at 50 digits."""
    mpm = _mpm()
    mp, cbrt, sqrt = mpm.mp, mpm.cbrt, mpm.sqrt
    mp.dps = 50
    rows: list[Row] = []

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    def emit(name: str, xs: list[float], outs: Out) -> None:
        text = " ".join(fmt(x) for x in xs)
        rows.extend((name, ty, text, i, fmt(o), fmt(s)) for i, o, s in outs)

    # changeover forms: inside the ramp, near each end of the ramp, in both clamped regimes
    for name, xs, outs in _changeover_cases(r, rng, ty):
        emit(name, xs, outs)
    # hill radius, mutual Hill radius
    for k in range(4):
        a, e = r(0.5, 30.0), to_type([0.37, 1e-6, 0.999, 0.05][k], ty)
        mb, mc = r(1e-6, 1e-3), r(0.5, 2.0)
        xs = [a, e, mb, mc]
        sg = [to_type(0.01 * a, ty), to_type(1e-4, ty), to_type(1e-2 * mb, ty), 0.0]
        emit(
            "hill_radius_u",
            [*xs, *sg],
            _uq(lambda a, e, b, c: a * (1 - e) * cbrt(b / (3 * c)), xs, sg),
        )
    for _ in range(3):
        xs = [r(1.0, 5.0), r(5.0, 30.0), r(1e-6, 1e-3), r(1e-6, 1e-3), r(0.5, 2.0)]
        sg = [to_type(0.01 * xs[0], ty), 0.0, to_type(1e-2 * xs[2], ty), 0.0, 0.0]
        emit(
            "mutual_hill_radius_u",
            [*xs, *sg],
            _uq(lambda a1, a2, m1, m2, mc: cbrt((m1 + m2) / (3 * mc)) * (a1 + a2) / 2, xs, sg),
        )
    # Henon time unit sqrt(L^3 / (g M)): main range and both extremes of the valid range
    for k in range(4):
        xs = [r(0.2, 50.0), r(0.1, 20.0), to_type([1.0, 4.30091e-3, 2.5e-4, 39.47][k], ty)]
        xs[2] = to_type(xs[2] * (1 + 1e-3 * rng.random()), ty)
        sg = [to_type(0.01 * xs[0], ty), to_type(0.02 * xs[1], ty), 0.0]
        emit(
            "henon_units_hm86_u",
            [*xs, *sg],
            _uq(lambda m, rv, g: sqrt(rv**3 / (g * m)), xs, sg),
        )
    # yoshida6: two-body and three-body states, a short run; weights rounded to the type
    for k in range(3):
        emit("yoshida6", *_yoshida_case(r, ty, k))
    # tiled and tree accelerations, and the batch semi-major axis, from new draws
    for k in range(3):
        n = 3 + k
        mu = [r(0.1, 3.0) for _ in range(n)]
        pos = [_vec(r, -7.3, 7.3) for _ in range(n)]
        soft = r(0.01, 0.2)
        emit(
            "accelerations_new",
            [n, soft, *mu, *chain.from_iterable(pos)],
            accel(mu, pos, soft),
        )
    for _ in range(5):
        mu = r(0.5, 3.0)
        dr, dv = _vec(r, -3.0, 3.0), _vec(r, -0.9, 0.9)
        emit("pair_semi_major_axis_new", [mu, *dr, *dv], pair_elements(mu, dr, dv)[0])
    return rows


def _mpmath_version() -> str:
    """Return the mpmath version, or a note when mpmath is not installed."""
    try:
        return str(_mpm().__version__)
    except ImportError:
        return "SKIPPED(decimal-60 used)"


def _family_all(known: set[float]) -> list[Row]:
    """Rows of every added family for both types; stop when one equals a fixture row."""
    rng3 = Lcg(20261226)
    family: list[Row] = []
    for ty in ("f64", "f32"):
        family += family_rows(ty, rng3)
    if any(all(float(t) in known for t in x[2].split()) for x in family):
        sys.exit("a new input row equals a fixture row")
    return family


def main() -> None:
    """Draw fresh inputs, evaluate the oracle and write the tsv."""
    rng = Lcg(20261206)
    known = fixture_numbers()

    def flat_(xs: list[list[float]]) -> list[float]:
        return list(chain.from_iterable(xs))

    mp_version = _mpmath_version()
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
    oracle = Oracle()
    rng2 = Lcg(20261207)
    new_rows: list[tuple[str, ...]] = []
    for ty in ("f64", "f32"):
        new_rows += integrator_rows(oracle, ty, rng2)
        new_rows += kepler_rows(oracle, ty)
        new_rows += wh_rows(oracle, ty, rng2)
    family = _family_all(known)
    scipy_note = "scipy present" if oracle.have_scipy else "scipy missing: X column is -"
    head = (
        f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp_version} upstream none"
        f"; {scipy_note}\n"
    )
    cols = "function\ttype\tinputs\tindex\toracle\tscale\tupstream\tk\tx\n"
    body = "".join("\t".join(map(str, x)) + "\t-\t-\t-\n" for x in rows)
    body += "".join("\t".join(x) + "\n" for x in new_rows)
    rows = [*rows, *new_rows]  # type: ignore[list-item]
    # The families added since 2026-12-08 go in a second file: the binding replays (capi, python,
    # wasm) require the main table to hold exactly their list of families.
    added = "".join("\t".join(map(str, x)) + "\t-\t-\t-\n" for x in family)
    (ROOT / "tests/sverif/generated/fresh_points_added.tsv").write_text(head + cols + added)
    sys.stdout.write(f"wrote {len(family)} added rows\n")
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(head + cols + body)
    sys.stdout.write(f"wrote {len(rows)} rows\n")


def _flat(v: object) -> list:
    if isinstance(v, (list, tuple)):
        return list(chain.from_iterable(_flat(x) for x in v))
    return [v]


def _grp(xs: F) -> Vs:
    return [xs[i : i + 3] for i in range(0, len(xs), 3)]


def _mpv(o: Oracle, xs: F) -> list:
    return [o.mp.mpf(x) for x in xs]


def _o_extra(o: Oracle, name: str, xs: F) -> list:
    """Route O in mpmath for the five closed forms with no function in tools/oracle."""
    mp = o.mp
    m = _mpv(o, xs)
    if name.startswith("changeover"):
        r, rc = m
        width = rc * 9 / 10
        y = (r - rc / 10) / width
        inside = 0 < y < 1
        if name == "changeover_weight":
            return [10 * y**3 - 15 * y**4 + 6 * y**5 if inside else mp.mpf(int(y >= 1))]
        return [30 * y**2 * (1 - y) ** 2 / width if inside else mp.mpf(0)]
    if name == "mutual_hill_radius":
        a1, a2, m1, m2, mc = m
        return [mp.cbrt((m1 + m2) / (3 * mc)) * (a1 + a2) / 2]
    ma, rb, mb = m[0], m[1:7], m[7]
    mu = ma + mb
    return [mu, *((ma * p + mb * q) / mu for p, q in zip(rb, m[8:14], strict=True))]


def _o_collision(o: Oracle, xs: F) -> list:
    """Route O in mpmath of linear_collision_time: the smaller root of |dr + t dv| = radius."""
    mp = o.mp
    m = _mpv(o, xs)
    r1, v1, r2, v2, rs = m[0:3], m[3:6], m[6:9], m[9:12], m[12]
    dr = [b - a for a, b in zip(r1, r2, strict=True)]
    dv = [b - a for a, b in zip(v1, v2, strict=True)]
    a, b = mp.fsum(x * x for x in dv), mp.fsum(x * y for x, y in zip(dr, dv, strict=True))
    c = mp.fsum(x * x for x in dr) - rs**2
    if c <= 0:
        return [mp.mpf(0)]
    if b >= 0 or b * b - a * c < 0:
        return [mp.nan]
    t = (-b - mp.sqrt(b * b - a * c)) / a
    return [t if t <= m[13] else mp.nan]


def _closed_extra(o: Oracle, name: str, xs: F) -> tuple[list, Out]:
    """Route O and route S of the five closed forms with an mpmath route O written here."""
    if name.startswith("changeover"):
        return _o_extra(o, name, xs), changeover(*xs)[name.endswith("derivative")]
    if name == "mutual_hill_radius":
        return _o_extra(o, name, xs), mutual_hill(*xs)
    if name == "merge_pair":
        return _o_extra(o, name, xs), merge((xs[0], xs[1:4], xs[4:7]), (xs[7], xs[8:11], xs[11:]))
    cat, t = collision(xs[0:3], xs[3:6], xs[6:9], xs[9:12], (xs[12], xs[13]))
    val = t if cat == "hit" else Decimal("0" if cat == "overlap" else "nan")
    return _o_collision(o, xs), [(0, val, t if cat == "hit" else D0)]


EXTRA = (
    "changeover_weight",
    "changeover_weight_derivative",
    "mutual_hill_radius",
    "merge_pair",
    "linear_collision_time",
)


def _closed(o: Oracle, name: str, xs: F) -> tuple[list, Out]:
    """Route O (tools/oracle) and route S (Decimal above) for one closed-form row."""
    if name in EXTRA:
        return _closed_extra(o, name, xs)
    if name in ("hill_radius", "linear_closest_approach") or name.startswith("pair_"):
        return _closed_flat(o, name, xs)
    n = int(xs[0])
    if name in ("energy", "virial_ratio", "accelerations", "min_crossing_time", "closest_pair"):
        return _closed_soft(o, name, xs, n)
    return _closed_bodies(o, name, xs, n)


def _closed_flat(o: Oracle, name: str, xs: F) -> tuple[list, Out]:
    """Hill radius, closest approach and pair elements: inputs with no body count."""
    fm, mpf = o.fm, o.mp.mpf
    if name == "hill_radius":
        return [fm.hill_radius(fm.MP, *_mpv(o, xs))], hill(*xs)
    if name == "linear_closest_approach":
        r1, v1, r2, v2 = (_mpv(o, xs[i : i + 3]) for i in (0, 3, 6, 9))
        oo = fm.linear_closest_approach(fm.MP, (r1, v1), (r2, v2), mpf(xs[12]))
        return oo, lin_approach(xs[0:3], xs[3:6], xs[6:9], xs[9:12], xs[12])
    if name.startswith("pair_"):
        a, e, _ = o.pe.elements(o.pe.fm.MP, mpf(xs[0]), _mpv(o, xs[1:4]), _mpv(o, xs[4:7]))
        s = pair_elements(xs[0], xs[1:4], xs[4:7])
        return ([a], s[0]) if name.endswith("axis") else ([e], s[1])
    return [], []


def _closed_soft(o: Oracle, name: str, xs: F, n: int) -> tuple[list, Out]:
    """Rows with a softening length, and the two rows with no masses."""
    fm, mpf = o.fm, o.mp.mpf
    if name in ("energy", "virial_ratio", "accelerations"):
        soft, mu, rest = xs[1], xs[2 : 2 + n], xs[2 + n :]
        pos, vel = _grp(rest[: 3 * n]), _grp(rest[3 * n :])
        mm, pm, vm = _mpv(o, mu), [_mpv(o, p) for p in pos], [_mpv(o, v) for v in vel]
        if name == "energy":
            return [fm.energy(fm.MP, mm, pm, vm, mpf(soft))], energy(mu, pos, vel, soft)
        if name == "virial_ratio":
            return [fm.virial_ratio(fm.MP, mm, pm, vm, mpf(soft))], virial(mu, pos, vel, soft)
        return fm.accelerations(fm.MP, mm, pm, mpf(soft)), accel(mu, pos, soft)
    if name in ("min_crossing_time", "closest_pair"):
        pos, vel = _grp(xs[1 : 1 + 3 * n]), _grp(xs[1 + 3 * n :])
        pm, vm = [_mpv(o, p) for p in pos], [_mpv(o, v) for v in vel]
        if name == "closest_pair":
            return fm.closest_pair(fm.MP, pm), closest(pos) or []
        return [fm.min_crossing_time(fm.MP, pm, vm)], crossing(pos, vel)
    return [], []


def _closed_bodies(o: Oracle, name: str, xs: F, n: int) -> tuple[list, Out]:
    """Rows with the layout [n, mu, pos, vel] (vel absent for some)."""
    fm = o.fm
    mu, rest = xs[1 : 1 + n], xs[1 + n :]
    pos = _grp(rest[: 3 * n]) if name != "momentum" else []
    vel = _grp(rest[3 * n :] if name != "momentum" else rest) or [[0.0] * 3 for _ in mu]
    mm, pm, vm = _mpv(o, mu), [_mpv(o, p) for p in pos], [_mpv(o, v) for v in vel]
    simple = {
        "momentum": (lambda: fm.momentum(fm.MP, mm, vm), lambda: momentum(mu, vel)),
        "angular_momentum": (
            lambda: fm.angular_momentum(fm.MP, mm, pm, vm),
            lambda: angular(mu, pos, vel),
        ),
        "center_of_mass": (
            lambda: fm.center_of_mass(fm.MP, mm, pm, vm),
            lambda: com(mu, pos, vel),
        ),
        "min_free_fall_time": (
            lambda: [fm.min_free_fall_time(fm.MP, mm, pm)],
            lambda: free_fall(mu, pos),
        ),
        "to_jacobi": (lambda: fm.to_jacobi(fm.MP, mm, pm, vm), lambda: jacobi_fwd(mu, pos, vel)),
        "from_jacobi": (
            lambda: fm.from_jacobi(fm.MP, mm, pm, vm),
            lambda: jacobi_inv(mu, pos, vel),
        ),
        "min_pair_period": (lambda: _o_period(o, mm, pm, vm), lambda: min_period(mu, pos, vel)),
    }
    if name in simple:
        of, sf = simple[name]
        ov = of()
        if name.endswith("jacobi"):  # O gives one [pos, vel] row per body; S indexes all pos first
            ov = [b[:3] for b in ov] + [b[3:] for b in ov]
        return ov, sf() or []
    if name == "to_center_of_mass_frame":
        fm.to_center_of_mass_frame(fm.MP, mm, pm, vm)
        return [*pm, *vm], com_frame(mu, pos, vel)
    k = ("moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor").index(name)
    bodies = list(zip(mu, pos, vel, strict=True))
    return o.gi.stated(fm.MP, bodies, name)[0], inertia(mu, pos, vel)[k]


def _o_period(o: Oracle, mm: list, pm: list, vm: list) -> list:
    """Smallest bound-pair period from the pair elements of tools/oracle/gen_pair_elements.py."""
    fm, best = o.fm, None
    for i, j in combinations(range(len(mm)), 2):
        dr, dv = fm.sub(pm[j], pm[i]), fm.sub(vm[j], vm[i])
        if mm[i] + mm[j] > 0:
            m = mm[i] + mm[j]
            w = 2 / o.mp.sqrt(fm.dot(dr, dr)) - fm.dot(dv, dv) / m
            p = 2 * o.mp.pi * o.mp.power(w, -1.5) / o.mp.sqrt(m) if w > 0 else None
            best = p if p is not None and (best is None or p < best) else best
    return [best]


def _stepped(o: Oracle, fn: str, ty: str, xs: F) -> tuple[list, list]:
    """Route O and route S of one integrator or kepler_drift row."""
    fm, gf, mpf = o.fm, o.gf, o.mp.mpf
    if fn == "kepler_drift":
        return o.kd.universal(xs, o.mp), o.kd.classical(xs)
    if fn == "wisdom_holman":
        n, dt, steps = int(xs[0]), mpf(xs[1]), int(xs[2])
        mu = _mpv(o, xs[3 : 3 + n])
        pos = [_mpv(o, p) for p in _grp(xs[3 + n : 3 + 4 * n])]
        vel = [_mpv(o, v) for v in _grp(xs[3 + 4 * n :])]
        route = runpy.run_path(str(ROOT / "tools/sverif/split_routes.py"))
        return (o.wh_map(mu, (pos, vel), dt, steps, o.mp),
                route["wisdom_holman"](mu, pos, vel, dt, steps))
    wt = {n: [to_type(float(x), ty) for x in fm.weights(k)] for n, k in gf.ORDERS.items()}
    wt["suzuki4"], wt["suzuki6"] = ([float(x) for x in o.suz.weights(k)] for k in (4, 6))
    wt["yoshida6"] = [to_type(float(x), ty) for x in fm.seven_stage_weights()]
    n, soft, dt, steps = int(xs[0]), xs[1], xs[2], int(xs[3])
    mu, pos, vel = xs[4 : 4 + n], _grp(xs[4 + n : 4 + 4 * n]), _grp(xs[4 + 4 * n :])
    kind = "leapfrog_kdk" if fn.endswith("compensated") else fn
    run = fm.Run(mpf(soft), mpf(dt), steps)
    ob, sb = ([gf.conv(fm.MP, a) for a in (mu, pos, vel)] for _ in range(2))
    fm.run_integrator(fm.MP, kind, wt, fm.Bodies(*ob), run)
    fm.s_run_integrator(kind, wt, fm.Bodies(*sb), run)
    return gf.flat(ob[1], ob[2]), gf.flat(sb[1], sb[2])


def _row_pairs(o: Oracle, key: tuple[str, str, str], cells: list[list[str]]) -> list[tuple]:
    """(O value, S value, scale) for each output of one input row."""
    fn, ty, text = key
    mpf = o.mp.mpf
    xs = [float(t) for t in text.split()]
    if cells[0][7] == "-":
        ov, outs = _closed(o, fn, xs)
        flat = _flat(ov)
        return [(flat[i], mpf(str(v)), mpf(str(s))) for i, v, s in outs]
    ov, sv = (_flat(x) for x in _stepped(o, fn, ty, xs))
    scales = [mpf(c[5]) for c in cells]
    return list(zip(ov, sv, scales, strict=True))


def _ratio(o: Oracle, a: object, b: object, s: object) -> float:
    """|O - S| / (1e-30 scale); both NaN is 0; scale zero requires exact equality."""
    mp = o.mp
    if mp.isnan(b) and mp.isnan(a):
        return 0.0
    if s == 0:
        return 0.0 if a == b else math.inf
    return float(abs(mp.mpf(a) - b) / (mp.mpf("1e-30") * s))


def compare_os() -> None:
    """Compare route O with route S on every fresh row; print the maximum per family."""
    o = Oracle()
    o.gi = importlib.import_module("gen_inertia")  # type: ignore[attr-defined]
    o.pe = importlib.import_module("gen_pair_elements")  # type: ignore[attr-defined]
    o.mp.mp.dps = 60
    lines = (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[2:]
    groups: dict[tuple[str, str, str], list[list[str]]] = {}
    for line in lines:
        cells = line.split("\t")
        groups.setdefault((cells[0], cells[1], cells[2]), []).append(cells)
    worst: dict[str, float] = {}
    no_s: dict[str, str] = {}
    for (fn, ty, text), cells in groups.items():
        if fn in no_s:
            continue
        for a, b, s in _row_pairs(o, (fn, ty, text), cells):
            worst[fn] = max(worst.get(fn, 0.0), _ratio(o, a, b, s))
    for fn in sorted(worst):
        sys.stdout.write(f"{fn}\tmax |O-S|/(1e-30 scale) = {worst[fn]:.3e}\n")
    for fn, why in no_s.items():
        sys.stdout.write(f"{fn}\tnot compared: {why}\n")
    top = max(worst.values())
    sys.stdout.write(f"families {len(worst)} compared; overall max {top:.3e}\n")
    if top > 1:
        sys.exit("route O and route S differ by more than 1e-30 scale")


if __name__ == "__main__":
    if sys.argv[1:] == ["--compare-os"]:
        compare_os()
    else:
        main()
