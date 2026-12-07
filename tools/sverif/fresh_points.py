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
from functools import partial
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
Vs = list[list[float]]


def _dot(a: list[Decimal], b: list[Decimal]) -> Decimal:
    return sum((x * y for x, y in zip(a, b, strict=True)), D0)


def _norm(a: list[Decimal]) -> Decimal:
    return _dot(a, a).sqrt()


def _pi() -> Decimal:
    def atan_inv(n: int) -> Decimal:
        x = Decimal(1) / n
        total, term, k = D0, x, 0
        while abs(term) > Decimal(10) ** -65:
            total, term, k = total + term / (2 * k + 1), -term * x * x, k + 1
        return total

    return 16 * atan_inv(5) - 4 * atan_inv(239)


def _cols(mu: list[float], pos: Vs, vel: Vs, fn: Callable[[int, int, list[Decimal]], Out]) -> Out:
    """Apply fn(offset, axis, column) to each position and velocity axis (index off + 3 i + c)."""
    return [
        row
        for off, arr in ((0, pos), (3 * len(mu), vel))
        for c in range(3)
        for row in fn(off, c, [Decimal(a[c]) for a in arr])
    ]


def com_frame(mu: list[float], pos: Vs, vel: Vs) -> Out:
    """Positions and velocities minus the centre of mass."""
    w = _d(mu)

    def one(off: int, c: int, x: list[Decimal]) -> Out:
        t = [m * v for m, v in zip(w, x, strict=True)]
        cm, sa = sum(t, D0) / sum(w, D0), sum(map(abs, t), D0) / sum(w, D0)
        return [(off + 3 * i + c, v - cm, abs(v) + sa) for i, v in enumerate(x)]

    return _cols(mu, pos, vel, one)


def jacobi_fwd(mu: list[float], pos: Vs, vel: Vs) -> Out:
    """Jacobi coordinates; the barycentre sits at index c."""
    w = _d(mu)

    def one(off: int, c: int, x: list[Decimal]) -> Out:
        m, s, sa, out = w[0], w[0] * x[0], abs(w[0] * x[0]), []
        for k in range(1, len(w)):
            out.append((off + 3 * k + c, x[k] - s / m, abs(x[k]) + sa / m))
            s, sa, m = s + w[k] * x[k], sa + w[k] * abs(x[k]), m + w[k]
        return [*out, (off + c, s / m, sa / m)]

    return _cols(mu, pos, vel, one)


def jacobi_inv(mu: list[float], pos: Vs, vel: Vs) -> Out:
    """Inverse transform; pos and vel hold Jacobi coordinates."""
    w = _d(mu)
    m = [sum(w[: k + 1], D0) for k in range(len(w))]

    def one(off: int, c: int, x: list[Decimal]) -> Out:
        big = x[0] - sum((w[j] / m[j] * x[j] for j in range(1, len(w))), D0)
        sc, out = sum(map(abs, x), D0), [(off + c, big, sum(map(abs, x), D0))]
        for k in range(1, len(w)):
            out.append((off + 3 * k + c, x[k] + big, sc))
            big += w[k] / m[k] * x[k]
        return out

    return _cols(mu, pos, vel, one)


def closest(pos: Vs) -> Out | None:
    """Indices (scale 0) and distance of the closest pair; None when nearly tied."""
    d2s = sorted(
        (_dot(d := _sub(pos[j], pos[i]), d), i, j) for i in range(len(pos)) for j in range(i)
    )
    if d2s[1][0] < d2s[0][0] * Decimal("1.01"):
        return None
    d2, i, j = d2s[0]
    return [(0, Decimal(j), D0), (1, Decimal(i), D0), (2, d2.sqrt(), d2.sqrt())]


def lin_approach(
    r1: list[float], v1: list[float], r2: list[float], v2: list[float], dt: float
) -> Out:
    """Time (0) and distance (1) of closest approach on [0, dt]."""
    dr, dv = _sub(r2, r1), _sub(v2, v1)
    w = _dot(dv, dv)
    t = min(max(-_dot(dr, dv) / w, D0), Decimal(dt)) if w > 0 else D0
    d = _norm([a + t * b for a, b in zip(dr, dv, strict=True)])
    return [(0, t, _norm(dr) * _norm(dv) / w if w > 0 else D0), (1, d, _norm(dr) + t * _norm(dv))]


def collision(
    r1: list[float], v1: list[float], r2: list[float], v2: list[float], lim: tuple[float, float]
) -> tuple[str, Decimal]:
    """Category (overlap, recede, miss, late, hit) and the contact time; lim is [[radius, dt]]."""
    (rs, dt), dr, dv = lim, _sub(r2, r1), _sub(v2, v1)
    a, b, c = _dot(dv, dv), _dot(dr, dv), _dot(dr, dr) - Decimal(rs) ** 2
    if c <= 0 or b >= 0 or (disc := b * b - a * c) < 0:
        return ("overlap" if c <= 0 else "recede" if b >= 0 else "miss"), D0
    t = c / (-b + disc.sqrt())
    return ("late" if Decimal(dt) < t else "hit"), t


def virial(mu: list[float], pos: Vs, vel: Vs, soft: float) -> Out:
    """2 K / |W| with softened potential."""
    k2 = sum((Decimal(m) * _dot(_d(v), _d(v)) for m, v in zip(mu, vel, strict=True)), D0)
    pairs = ((i, j, _sub(pos[j], pos[i])) for i in range(len(mu)) for j in range(i))
    pot = sum(
        (
            Decimal(mu[i]) * Decimal(mu[j]) / (_dot(d, d) + Decimal(soft) ** 2).sqrt()
            for i, j, d in pairs
        ),
        D0,
    )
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


def merge(
    m1: float, r1: list[float], v1: list[float], m2: float, r2: list[float], v2: list[float]
) -> Out:
    """Return the combined mu (0), position (1 to 3) and velocity (4 to 6) weighted by mu2 / mu."""
    mu = Decimal(m1) + Decimal(m2)
    w = Decimal(m2) / mu
    out: Out = [(0, mu, mu)]
    for off, p, q in ((1, r1, r2), (4, v1, v2)):
        dx = _sub(q, p)
        out += [
            (off + c, Decimal(p[c]) + w * dx[c], abs(Decimal(p[c])) + w * abs(dx[c]))
            for c in range(3)
        ]
    return out


def _cen(mu: list[float], pos: Vs) -> tuple[list[Decimal], list[Decimal], list[list[Decimal]]]:
    w = _d(mu)
    cm = [
        sum((m * Decimal(p[c]) for m, p in zip(w, pos, strict=True)), D0) / sum(w, D0)
        for c in range(3)
    ]
    return w, cm, [[Decimal(p[c]) - cm[c] for c in range(3)] for p in pos]


def inertia(mu: list[float], pos: Vs, vel: Vs) -> tuple[Out, Out, Out]:
    """Moment of inertia, its rate (2 sum mu (r - R) . (v - V)) and the tensor (index 3 a + b)."""
    w, cm, dd = _cen(mu, pos)
    _, vm, uu = _cen(mu, vel)
    n = _norm
    s = sum((m * n(d) * (n(d) + n(_d(p)) + n(cm)) for m, d, p in zip(w, dd, pos, strict=True)), D0)
    rate = 2 * sum((m * _dot(d, u) for m, d, u in zip(w, dd, uu, strict=True)), D0)
    terms = zip(w, dd, uu, pos, vel, strict=True)
    rs = 2 * sum(
        (
            m * (n(d) * (n(u) + n(_d(q)) + n(vm)) + n(u) * (n(_d(p)) + n(cm)))
            for m, d, u, p, q in terms
        ),
        D0,
    )
    tens = [
        (
            3 * a + b,
            sum(
                (
                    m * ((_dot(d, d) if a == b else D0) - d[a] * d[b])
                    for m, d in zip(w, dd, strict=True)
                ),
                D0,
            ),
            s,
        )
        for a in range(3)
        for b in range(3)
    ]
    return (
        [(0, sum((m * _dot(d, d) for m, d in zip(w, dd, strict=True)), D0), s)],
        [(0, rate, rs)],
        tens,
    )


def pair_elements(mu: float, dr: list[float], dv: list[float]) -> tuple[Out, Out]:
    """Semi-major axis 1 / (2 / r - v^2 / mu) with its condition number, and the eccentricity."""
    d, v, m = _d(dr), _d(dv), Decimal(mu)
    r, v2, p = _norm(d), _dot(v, v), _dot(d, v)
    q = v2 / m
    a = 1 / (2 / r - q)
    vec = [(v2 - m / r) * x - p * y for x, y in zip(d, v, strict=True)]
    return [(0, a, abs(a) * (2 / r + q) / abs(2 / r - q))], [
        (0, _norm(vec) / m, (2 * v2 * r + m) / m)
    ]


def min_period(mu: list[float], pos: Vs, vel: Vs) -> Out | None:
    """Smallest 2 pi a sqrt(a / m) over bound pairs; None when none or ill-conditioned."""
    best: tuple[Decimal, Decimal] | None = None
    for i, j in ((i, j) for i in range(len(mu)) for j in range(i)):
        m, r = Decimal(mu[i]) + Decimal(mu[j]), _norm(_sub(pos[j], pos[i]))
        q = _dot(dv := _sub(vel[j], vel[i]), dv) / m if m > 0 else D0
        if m > 0 and (w := 2 / r - q) > 0:
            p = 2 * _pi() * (a := 1 / w) * (a / m).sqrt()
            best = (p, (2 / r + q) / w) if best is None or p < best[0] else best
    if best is None or best[1] > 20:
        return None
    return [(0, best[0], best[0] * (1 + Decimal("1.5") * best[1]))]


def _fl(xs: Vs) -> list[float]:
    return list(chain.from_iterable(xs))


def _vec(r: Callable[[float, float], float], lo: float, hi: float) -> list[float]:
    return [r(lo, hi) for _ in range(3)]


def _emit(rows: list[Row], ty: str, name: str, inputs: list[float], outs: Out) -> None:
    text = " ".join(fmt(x) for x in inputs)
    rows.extend((name, ty, text, idx, fmt(o), fmt(s)) for idx, o, s in outs)


def _paths(rows: list[Row], ty: str, r: Callable[[float, float], float], k: int) -> None:
    """Closest approach, collision time and the pair elements for scenario k."""
    emit = partial(_emit, rows, ty)
    # linear_closest_approach: interior, dt clamp, receding clamp, equal velocity, dt = 0
    r1, v1, r2, v2 = _vec(r, -5, 5), _vec(r, -1, 1), _vec(r, -5, 5), _vec(r, -1, 1)
    if k < 3:
        v2 = [
            to_type(a + (0.3 if k == 2 else -0.3) * (b - c), ty)
            for a, b, c in zip(v1, r2, r1, strict=True)
        ]
    dt = 0.0 if k == 4 else r(0.01, 0.2) if k == 1 else r(20.0, 50.0)
    emit(
        "linear_closest_approach",
        [*r1, *v1, *r2, *(v1 if k == 3 else v2), dt],
        lin_approach(r1, v1, r2, v1 if k == 3 else v2, dt),
    )
    # linear_collision_time: hit, late, receding, miss, overlap (stable under 5 % radius and 20 % dt)
    want = ("hit", "late", "recede", "miss", "overlap")[k]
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
            for g in (0.8, 1.0, 1.2)
        }
        if cats == {want}:
            break
    res = fmt(t) if want == "hit" else "0" if want == "overlap" else "nan"
    rows.append(
        (
            "linear_collision_time",
            ty,
            " ".join(fmt(x) for x in (*r1, *v1, *r2, *v2, rs, dt)),
            0,
            res,
            fmt(t) if want == "hit" else "0",
        )
    )
    # pair elements: f = v^2 r / mu from bound to unbound; k = 0 is circular
    mp, dr, u = r(0.5, 3.0), _vec(r, -3, 3), _d(_vec(r, -1, 1))
    u = _cross(_d(dr), u) if k == 0 else u
    sp = (Decimal((1.0, 0.3, 0.8, 2.6, 3.5)[k]) * Decimal(mp) / _norm(_d(dr))).sqrt()
    dv = [to_type(float(x / _norm(u) * sp), ty) for x in u]
    sma, ecc = pair_elements(mp, dr, dv)
    emit("pair_semi_major_axis", [mp, *dr, *dv], sma)
    emit("pair_eccentricity", [mp, *dr, *dv], ecc)


def _smooth(rows: list[Row], ty: str, r: Callable[[float, float], float], k: int) -> None:
    """Changeover, mutual Hill radius and merge for scenario k."""
    emit = partial(_emit, rows, ty)
    rc = r(0.5, 4.0)  # below, inside the ramp (three places), above
    rr = to_type((0.05, 0.1, 0.4, 1.0, 1.7)[k] * rc + (0.03 * rc * r(0, 1) if k == 2 else 0.0), ty)
    for name, outs in zip(
        ("changeover_weight", "changeover_weight_derivative"), changeover(rr, rc), strict=True
    ):
        emit(name, [rr, rc], outs)
    a1, a2, m1, m2 = r(0.5, 20.0), r(0.5, 20.0), r(1e-6, 1e-3), r(1e-6, 1e-3)
    m1, mc = (
        (0.0 if k == 2 else m1),
        (r(1e3, 1e5) if k == 3 else r(0.5, 2.0)),
    )  # test particle, heavy centre
    emit("mutual_hill_radius", [a1, a2, m1, m2, mc], mutual_hill(a1, a2, m1, m2, mc))
    ma, mb = (
        (0.0 if k == 2 else r(0.1, 3.0)),
        (0.0 if k == 3 else r(0.1, 3.0)),
    )  # test particle first, second
    ra, va, rb, vb = _vec(r, -6, 6), _vec(r, -2, 2), _vec(r, -6, 6), _vec(r, -2, 2)
    emit("merge_pair", [ma, *ra, *va, mb, *rb, *vb], merge(ma, ra, va, mb, rb, vb))


def closed_rows(ty: str, rng: Lcg) -> list[Row]:
    """Fresh rows of the closed forms and coordinate transforms for one float type."""
    rows: list[Row] = []
    emit = partial(_emit, rows, ty)

    def r(lo: float, hi: float) -> float:
        return to_type(lo + (hi - lo) * rng.random(), ty)

    for k in range(5):
        n = 3 + k % 3
        mu = [r(0.1, 3.0) for _ in range(n)]
        mu[-1] = 0.0 if k == 2 else mu[-1]  # a test particle in the last place
        pos, vel = [_vec(r, -7.3, 7.3) for _ in range(n)], [_vec(r, -1.9, 1.9) for _ in range(n)]
        head, soft = [n, *mu], r(0.0, 0.2) if k else 0.0
        emit("to_center_of_mass_frame", [*head, *_fl(pos), *_fl(vel)], com_frame(mu, pos, vel))
        emit("to_jacobi", [*head, *_fl(pos), *_fl(vel)], jacobi_fwd(mu, pos, vel))
        emit("from_jacobi", [*head, *_fl(pos), *_fl(vel)], jacobi_inv(mu, pos, vel))
        emit("virial_ratio", [n, soft, *mu, *_fl(pos), *_fl(vel)], virial(mu, pos, vel, soft))
        for name, out, args in zip(
            ("moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor"),
            inertia(mu, pos, vel),
            (_fl(pos), [*_fl(pos), *_fl(vel)], _fl(pos)),
            strict=True,
        ):
            emit(name, [*head, *args], out)
        while (cl := closest(pos)) is None:  # draw again while the closest pair is tied
            pos = [_vec(r, -7.3, 7.3) for _ in range(n)]
        emit("closest_pair", [n, *_fl(pos)], cl)
        while (
            mp := min_period(
                mu,
                p2 := [_vec(r, -3.0, 3.0) for _ in range(n)],
                v2 := [_vec(r, -0.6, 0.6) for _ in range(n)],
            )
        ) is None:
            continue  # bound pairs needed: slow bodies close together
        emit("min_pair_period", [*head, *_fl(p2), *_fl(v2)], mp)
        _paths(rows, ty, r, k)
        _smooth(rows, ty, r, k)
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
