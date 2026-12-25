"""The oracle of the fixtures: the stated operations, route S and route X.

Route O and the float model: each function of the crate is written here once, generic over an
arithmetic `Ar`: with `MP` (mpmath at 60 digits) it gives route O; with `F64` or `F32` (numpy
scalars, one rounding per operation, the operation order of the stub docs) it is the float
model that measures the rounding error of the stated method (the tolerance factor k).
Route S: an independent mpmath calculation that does not use the stated operations (other
loop orders, the full double sum, matrix forms, velocity Verlet, unmerged sub-steps).
Route X: numpy float64 in vector form, and scipy.integrate.solve_ivp (DOP853) of the
equations of motion for the integrators (a coarse check).

No code of an N-body package was read or used. The formulas are the Newtonian point-mass
relations.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, cast

import mpmath
import numpy as np
from mpmath import mp, mpf
from scipy.integrate import solve_ivp

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

mp.dps = 60


class NoValueError(Exception):
    """The inputs are valid, but the function has no value (Error::NoValue)."""


class InvalidInputError(Exception):
    """An input is not valid (Error::InvalidInput); the argument is the name."""


@dataclass(frozen=True)
class Ar:
    """An arithmetic: a conversion, the square root, the cube root and the finite test."""

    c: Callable
    sqrt: Callable
    cbrt: Callable
    finite: Callable


MP = Ar(mpf, mp.sqrt, mp.cbrt, mpmath.isfinite)
F64 = Ar(np.float64, np.sqrt, np.cbrt, np.isfinite)
F32 = Ar(np.float32, np.sqrt, np.cbrt, np.isfinite)


# ---------------------------------------------------------------- input checks (crate rules)


def finite_all(xs: Sequence) -> bool:
    """Return True when every value is finite (values of any arithmetic)."""
    return all(mpmath.isfinite(mpf(float(x)) if not isinstance(x, mpf) else x) for x in xs)


def check_bodies(mu: Sequence, pos: Sequence, vel: Sequence | None) -> None:
    """Run the shared checks: mu, then pos, then vel (when given)."""
    name = "mu"
    if len(mu) == 0:
        raise InvalidInputError(name)
    if not finite_all(mu) or any(m < 0 for m in mu):
        raise InvalidInputError(name)
    name = "pos"
    if len(pos) != len(mu) or not all(finite_all(p) for p in pos):
        raise InvalidInputError(name)
    name = "vel"
    if vel is not None and (len(vel) != len(mu) or not all(finite_all(v) for v in vel)):
        raise InvalidInputError(name)


def check_scalar(name: str, v: object, *, low: object = None, strict: bool = False) -> None:
    """Check a finite scalar, at least (or above) `low` when given."""
    if not finite_all([v]):
        raise InvalidInputError(name)
    if low is not None and (v < low or (strict and v == low)):
        raise InvalidInputError(name)


# ---------------------------------------------------------------- the stated operations


def dot(a: Sequence, b: Sequence) -> object:
    """(a0 b0 + a1 b1) + a2 b2."""
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a: Sequence, b: Sequence) -> list:
    """Return the cross product, each part as one difference of two products."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def sub(a: Sequence, b: Sequence) -> list:
    """Return a - b."""
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]


def accelerations(ar: Ar, mu: Sequence, pos: Sequence, soft: object) -> list:
    """Direct pair sum, pairs (i, j > i) in order, both bodies of a pair updated."""
    n = len(mu)
    z = ar.c(0.0)
    acc = [[z, z, z] for _ in range(n)]
    e2 = soft * soft
    for i in range(n):
        for j in range(i + 1, n):
            d = sub(pos[j], pos[i])
            d2 = dot(d, d) + e2
            if d2 == 0:
                raise NoValueError
            r = ar.sqrt(d2)
            f = ar.c(1.0) / (d2 * r)
            fi = mu[j] * f
            fj = mu[i] * f
            for c in range(3):
                acc[i][c] = acc[i][c] + fi * d[c]
                acc[j][c] = acc[j][c] - fj * d[c]
    if not all(finite_all(a) for a in acc):
        raise NoValueError
    return acc


def energy(ar: Ar, mu: Sequence, pos: Sequence, vel: Sequence, soft: object) -> object:
    """G times the total energy: kinetic sum, then the pair sum of the potential."""
    kin = ar.c(0.0)
    for m, v in zip(mu, vel, strict=True):
        kin = kin + m * dot(v, v)
    kin = kin * ar.c(0.5)
    pot = ar.c(0.0)
    e2 = soft * soft
    n = len(mu)
    for i in range(n):
        for j in range(i + 1, n):
            d = sub(pos[j], pos[i])
            d2 = dot(d, d) + e2
            if d2 == 0:
                raise NoValueError
            pot = pot + (mu[i] * mu[j]) / ar.sqrt(d2)
    out = kin - pot
    if not finite_all([out]):
        raise NoValueError
    return out


def kick(vel: list, acc: list, h: object) -> None:
    """V = v + h a, each part."""
    for v, a in zip(vel, acc, strict=True):
        for c in range(3):
            v[c] = v[c] + h * a[c]


def drift(pos: list, vel: list, h: object) -> None:
    """X = x + h v, each part."""
    for p, v in zip(pos, vel, strict=True):
        for c in range(3):
            p[c] = p[c] + h * v[c]


@dataclass
class Bodies:
    """The masses and the mutable positions and velocities of a system."""

    mu: Sequence
    pos: list
    vel: list


@dataclass(frozen=True)
class Run:
    """The softening, the step and the number of steps of an integration."""

    soft: object
    dt: object
    steps: int


def leapfrog_kdk(ar: Ar, bodies: Bodies, run: Run) -> None:
    """Kick-drift-kick: one force evaluation at the start, then one per step."""
    mu, pos, vel = bodies.mu, bodies.pos, bodies.vel
    soft, dt = run.soft, run.dt
    half = dt * ar.c(0.5)
    acc = accelerations(ar, mu, pos, soft)
    for _ in range(run.steps):
        kick(vel, acc, half)
        drift(pos, vel, dt)
        acc = accelerations(ar, mu, pos, soft)
        kick(vel, acc, half)


def leapfrog_dkd(ar: Ar, bodies: Bodies, run: Run) -> None:
    """Drift-kick-drift: one force evaluation per step."""
    mu, pos, vel = bodies.mu, bodies.pos, bodies.vel
    soft, dt = run.soft, run.dt
    half = dt * ar.c(0.5)
    for _ in range(run.steps):
        drift(pos, vel, half)
        acc = accelerations(ar, mu, pos, soft)
        kick(vel, acc, dt)
        drift(pos, vel, half)


def compose(ar: Ar, weights: Sequence[float], bodies: Bodies, run: Run) -> None:
    """Compose DKD leapfrog sub-steps with the given weights, inner drifts merged."""
    mu, pos, vel = bodies.mu, bodies.pos, bodies.vel
    soft, dt, steps = run.soft, run.dt, run.steps
    w = [ar.c(x) for x in weights]
    half = ar.c(0.5)
    m = len(w)
    for _ in range(steps):
        drift(pos, vel, (w[0] * half) * dt)
        for k in range(m):
            acc = accelerations(ar, mu, pos, soft)
            kick(vel, acc, w[k] * dt)
            if k + 1 < m:
                drift(pos, vel, ((w[k] + w[k + 1]) * half) * dt)
            else:
                drift(pos, vel, (w[k] * half) * dt)


def momentum(ar: Ar, mu: Sequence, vel: Sequence) -> list:
    """Sum of mu_i v_i in body order."""
    z = ar.c(0.0)
    p = [z, z, z]
    for m, v in zip(mu, vel, strict=True):
        for c in range(3):
            p[c] = p[c] + m * v[c]
    return p


def angular_momentum(ar: Ar, mu: Sequence, pos: Sequence, vel: Sequence) -> list:
    """Sum of mu_i (r_i x v_i) in body order."""
    z = ar.c(0.0)
    h = [z, z, z]
    for m, r, v in zip(mu, pos, vel, strict=True):
        x = cross(r, v)
        for c in range(3):
            h[c] = h[c] + m * x[c]
    return h


def center_of_mass(ar: Ar, mu: Sequence, pos: Sequence, vel: Sequence) -> list:
    """[R, V]: the weighted sums in body order, each divided by the total mu at the end."""
    total = ar.c(0.0)
    for m in mu:
        total = total + m
    if total == 0:
        raise NoValueError
    s = momentum(ar, mu, pos)
    p = momentum(ar, mu, vel)
    return [x / total for x in s] + [x / total for x in p]


def to_center_of_mass_frame(ar: Ar, mu: Sequence, pos: list, vel: list) -> None:
    """Subtract R and V of center_of_mass from each body."""
    cm = center_of_mass(ar, mu, pos, vel)
    for p, v in zip(pos, vel, strict=True):
        for c in range(3):
            p[c] = p[c] - cm[c]
            v[c] = v[c] - cm[3 + c]


def closest_pair(ar: Ar, pos: Sequence) -> list:
    """Return the first pair (in pair order) with the least squared distance, and its distance."""
    best = None
    n = len(pos)
    for i in range(n):
        for j in range(i + 1, n):
            d = sub(pos[j], pos[i])
            d2 = dot(d, d)
            if best is None or d2 < best[2]:
                best = (i, j, d2)
    if best is None:
        name = "pos"
        raise InvalidInputError(name)
    return [ar.c(best[0]), ar.c(best[1]), ar.sqrt(best[2])]


def linear_closest_approach(ar: Ar, path1: tuple, path2: tuple, dt: object) -> list:
    """Return [t, d] of the closest approach of two straight paths (r, v) over [0, dt]."""
    (r1, v1), (r2, v2) = path1, path2
    z = ar.c(0.0)
    dr = sub(r2, r1)
    dv = sub(v2, v1)
    w = dot(dv, dv)
    t = z
    if w > 0:
        t = -dot(dr, dv) / w
        t = max(t, z)
        t = min(t, dt)
    if z < t < dt:
        x = cross(dr, dv)
        d = ar.sqrt(dot(x, x)) / ar.sqrt(w)
    else:
        p = [dr[c] + t * dv[c] for c in range(3)]
        d = ar.sqrt(dot(p, p))
    if not finite_all([t, d]):
        raise NoValueError
    return [t, d]


def to_jacobi(_ar: Ar, mu: Sequence, pos: Sequence, vel: Sequence) -> list:
    """Return Jacobi coordinates: rho_k = r_k - (center of bodies 0..k-1); rho_0 = center of all."""
    if not mu[0] > 0:
        name = "mu"
        raise InvalidInputError(name)
    out = []
    for x in (pos, vel):
        s = [mu[0] * x[0][c] for c in range(3)]
        m = mu[0]
        rho = [None] * len(mu)
        for k in range(1, len(mu)):
            rho[k] = [x[k][c] - s[c] / m for c in range(3)]
            s = [s[c] + mu[k] * x[k][c] for c in range(3)]
            m = m + mu[k]
        rho[0] = [s[c] / m for c in range(3)]
        out.append(rho)
    return [out[0][b] + out[1][b] for b in range(len(mu))]


def from_jacobi(ar: Ar, mu: Sequence, jpos: Sequence, jvel: Sequence) -> list:
    """Invert to_jacobi, forward with the mass fractions mu_k / M_k."""
    if not mu[0] > 0:
        name = "mu"
        raise InvalidInputError(name)
    out = []
    z = ar.c(0.0)
    for rho in (jpos, jvel):
        m = mu[0]
        t = [z, z, z]
        for j in range(1, len(mu)):
            m = m + mu[j]
            q = mu[j] / m
            t = [t[c] + q * rho[j][c] for c in range(3)]
        big_r = [rho[0][c] - t[c] for c in range(3)]
        x = [None] * len(mu)
        x[0] = list(big_r)
        m = mu[0]
        for k in range(1, len(mu)):
            x[k] = [rho[k][c] + big_r[c] for c in range(3)]
            m = m + mu[k]
            q = mu[k] / m
            big_r = [big_r[c] + q * rho[k][c] for c in range(3)]
        out.append(x)
    return [out[0][b] + out[1][b] for b in range(len(mu))]


def min_free_fall_time(ar: Ar, mu: Sequence, pos: Sequence) -> object:
    """Min over pairs with mu_i + mu_j > 0 of r sqrt(r / (mu_i + mu_j))."""
    best = None
    n = len(mu)
    for i in range(n):
        for j in range(i + 1, n):
            m = mu[i] + mu[j]
            if m > 0:
                d = sub(pos[j], pos[i])
                r = ar.sqrt(dot(d, d))
                t = r * ar.sqrt(r / m)
                if best is None or t < best:
                    best = t
    if best is None:
        raise NoValueError
    return best


def min_crossing_time(ar: Ar, pos: Sequence, vel: Sequence) -> object:
    """Min over pairs with a relative speed of sqrt(|dr|^2 / |dv|^2)."""
    best = None
    n = len(pos)
    for i in range(n):
        for j in range(i + 1, n):
            dv = sub(vel[j], vel[i])
            w = dot(dv, dv)
            if w > 0:
                dr = sub(pos[j], pos[i])
                t = ar.sqrt(dot(dr, dr) / w)
                if best is None or t < best:
                    best = t
    if best is None:
        raise NoValueError
    return best


def hill_radius(ar: Ar, a: object, e: object, mu_body: object, mu_central: object) -> object:
    """Return (a (1 - e)) cbrt(mu_body / (3 mu_central))."""
    q = mu_body / (ar.c(3.0) * mu_central)
    return (a * (ar.c(1.0) - e)) * ar.cbrt(q)


def virial_ratio(ar: Ar, mu: Sequence, pos: Sequence, vel: Sequence, soft: object) -> object:
    """2 K / |W| = (sum mu v^2) / (sum mu_i mu_j / r)."""
    kin2 = ar.c(0.0)
    for m, v in zip(mu, vel, strict=True):
        kin2 = kin2 + m * dot(v, v)
    pot = ar.c(0.0)
    e2 = soft * soft
    n = len(mu)
    for i in range(n):
        for j in range(i + 1, n):
            d = sub(pos[j], pos[i])
            d2 = dot(d, d) + e2
            if d2 == 0:
                raise NoValueError
            pot = pot + (mu[i] * mu[j]) / ar.sqrt(d2)
    if pot == 0:
        raise NoValueError
    return kin2 / pot


# ---------------------------------------------------------------- route S (mpmath, independent)


def s_accelerations(mu: Sequence, pos: Sequence, soft: mpf) -> list:
    """Full double sum over j != i, j from the last body down, with (d2)^(3/2)."""
    n = len(mu)
    out = []
    for i in range(n):
        a = [mpf(0)] * 3
        for j in reversed(range(n)):
            if j == i:
                continue
            d = [pos[j][c] - pos[i][c] for c in range(3)]
            d2 = mpmath.fsum(x**2 for x in d) + soft**2
            g = mu[j] / mpmath.power(d2, mpf(3) / 2)
            a = [a[c] + g * d[c] for c in range(3)]
        out.append(a)
    return out


def s_energy(mu: Sequence, pos: Sequence, vel: Sequence, soft: mpf) -> mpf:
    """Kinetic by fsum; the potential as half of the full double sum."""
    n = len(mu)
    kin = mpmath.fsum(mu[i] * mpmath.fsum(x**2 for x in vel[i]) / 2 for i in range(n))
    pot = mpf(0)
    for i in range(n):
        for j in range(n):
            if i != j:
                d2 = mpmath.fsum((pos[j][c] - pos[i][c]) ** 2 for c in range(3)) + soft**2
                pot += mu[i] * mu[j] / mpmath.sqrt(d2) / 2
    return kin - pot


def s_leapfrog(kind: str, bodies: Bodies, run: Run) -> None:
    """Step by velocity Verlet (KDK) or the form x1 = x0 + h v0 + h^2/2 a(mid) (DKD)."""
    mu, pos, vel = bodies.mu, bodies.pos, bodies.vel
    soft = cast("mpf", run.soft)
    dt = cast("mpf", run.dt)
    n = len(mu)
    for _ in range(run.steps):
        if kind == "kdk":
            a0 = s_accelerations(mu, pos, soft)
            for b in range(n):
                pos[b] = [pos[b][c] + dt * vel[b][c] + dt**2 / 2 * a0[b][c] for c in range(3)]
            a1 = s_accelerations(mu, pos, soft)
            for b in range(n):
                vel[b] = [vel[b][c] + dt / 2 * (a0[b][c] + a1[b][c]) for c in range(3)]
        else:
            mid = [[pos[b][c] + dt / 2 * vel[b][c] for c in range(3)] for b in range(n)]
            am = s_accelerations(mu, mid, soft)
            for b in range(n):
                pos[b] = [pos[b][c] + dt * vel[b][c] + dt**2 / 2 * am[b][c] for c in range(3)]
                vel[b] = [vel[b][c] + dt * am[b][c] for c in range(3)]


def s_compose(weights: Sequence[mpf], bodies: Bodies, run: Run) -> None:
    """Compose separate DKD leapfrog sub-steps (drifts not merged)."""
    for _ in range(run.steps):
        for w in weights:
            s_leapfrog("dkd", bodies, Run(run.soft, w * run.dt, 1))


def s_momentum(mu: Sequence, vel: Sequence) -> list:
    """Fsum over the bodies, last body first."""
    return [mpmath.fsum(mu[i] * vel[i][c] for i in reversed(range(len(mu)))) for c in range(3)]


def s_angular_momentum(mu: Sequence, pos: Sequence, vel: Sequence) -> list:
    """Return the determinant form of each part."""
    out = []
    for c in range(3):
        a, b = (c + 1) % 3, (c + 2) % 3
        out.append(mpmath.fsum(
            # 2 x 2 determinant, written out
            mu[i] * (pos[i][a] * vel[i][b] - pos[i][b] * vel[i][a])
            for i in range(len(mu))))
    return out


def s_center_of_mass(mu: Sequence, pos: Sequence, vel: Sequence) -> list:
    """Return the weighted mean with the weights mu_i / M."""
    total = mpmath.fsum(mu)
    if total == 0:
        raise NoValueError
    w = [m / total for m in mu]
    return ([mpmath.fdot(w, [p[c] for p in pos]) for c in range(3)]
            + [mpmath.fdot(w, [v[c] for v in vel]) for c in range(3)])


def s_closest_pair(pos: Sequence) -> list:
    """All pair distances sorted; ties keep the pair order."""
    pairs = [(mpmath.norm(mpmath.matrix(sub(pos[j], pos[i]))), i, j)
             for i in range(len(pos)) for j in range(i + 1, len(pos))]
    if not pairs:
        name = "pos"
        raise InvalidInputError(name)
    d, i, j = min(pairs, key=lambda p: (p[0], p[1], p[2]))
    return [mpf(i), mpf(j), d]


def s_linear_closest_approach(r1: Sequence, v1: Sequence, r2: Sequence, v2: Sequence,
                              dt: mpf) -> list:
    """Return the minimum of |dr + t dv|^2 by its derivative, compared with both ends."""
    dr = sub(r2, r1)
    dv = sub(v2, v1)
    def dist(t: mpf) -> mpf:
        return mpmath.sqrt(mpmath.fsum((dr[c] + t * dv[c]) ** 2 for c in range(3)))
    w = mpmath.fsum(x**2 for x in dv)
    cands = [mpf(0), dt]
    if w > 0:
        t = -mpmath.fsum(dr[c] * dv[c] for c in range(3)) / w
        if 0 < t < dt:
            cands.append(t)
    t = min(cands, key=lambda s: (dist(s), s))
    return [t, dist(t)]


def jacobi_matrix(mu: Sequence) -> mpmath.matrix:
    """Return the matrix A with rho = A r (row 0: the center of mass)."""
    n = len(mu)
    a = mpmath.matrix(n, n)
    total = mpmath.fsum(mu)
    for i in range(n):
        a[0, i] = mu[i] / total
    for k in range(1, n):
        mk = mpmath.fsum(mu[:k])
        for i in range(k):
            a[k, i] = -mu[i] / mk
        a[k, k] = mpf(1)
    return a


def s_jacobi(mu: Sequence, x: Sequence, y: Sequence, *, inverse: bool) -> list:
    """Apply the matrix product (to_jacobi) or the LU solve (from_jacobi) to each coordinate."""
    if not mu[0] > 0:
        name = "mu"
        raise InvalidInputError(name)
    a = jacobi_matrix(mu)
    n = len(mu)
    cols = []
    for src in (x, y):
        for c in range(3):
            v = mpmath.matrix([src[b][c] for b in range(n)])
            cols.append(mpmath.lu_solve(a, v) if inverse else a * v)
    return [[cols[c][b] for c in range(3)] + [cols[3 + c][b] for c in range(3)]
            for b in range(n)]


def s_min_free_fall_time(mu: Sequence, pos: Sequence) -> mpf:
    """(r^3 / m)^(1/2) by powers."""
    vals = [mpmath.power(mpmath.fsum((pos[j][c] - pos[i][c]) ** 2 for c in range(3)),
                         mpf(3) / 4) / mpmath.sqrt(mu[i] + mu[j])
            for i in range(len(mu)) for j in range(i + 1, len(mu)) if mu[i] + mu[j] > 0]
    if not vals:
        raise NoValueError
    return min(vals)


def s_min_crossing_time(pos: Sequence, vel: Sequence) -> mpf:
    """|dr| / |dv| by norms."""
    vals = []
    for i in range(len(pos)):
        for j in range(i + 1, len(pos)):
            dv = mpmath.norm(mpmath.matrix(sub(vel[j], vel[i])))
            if dv > 0:
                vals.append(mpmath.norm(mpmath.matrix(sub(pos[j], pos[i]))) / dv)
    if not vals:
        raise NoValueError
    return min(vals)


def s_hill_radius(a: mpf, e: mpf, mu_body: mpf, mu_central: mpf) -> mpf:
    """By exp and log (0 for mu_body = 0)."""
    if mu_body == 0:
        return mpf(0)
    return (a - a * e) * mpmath.exp(mpmath.log(mu_body / mu_central / 3) / 3)


def s_virial_ratio(mu: Sequence, pos: Sequence, vel: Sequence, soft: mpf) -> mpf:
    """From the route S energy parts."""
    kin = mpmath.fsum(mu[i] * mpmath.fsum(x**2 for x in vel[i]) / 2 for i in range(len(mu)))
    pot = kin - s_energy(mu, pos, vel, soft)
    if pot == 0:
        raise NoValueError
    return 2 * kin / pot


# ---------------------------------------------------------------- route X (numpy, scipy)


def x_accelerations(mu: Sequence[float], pos: Sequence, soft: float) -> np.ndarray:
    """Numpy broadcast of all pairs (float64)."""
    m = np.array(mu, dtype=np.float64)
    r = np.array(pos, dtype=np.float64)
    d = r[None, :, :] - r[:, None, :]
    d2 = np.sum(d * d, axis=2) + soft * soft
    np.fill_diagonal(d2, 1.0)
    g = m[None, :] / d2**1.5
    np.fill_diagonal(g, 0.0)
    return np.sum(g[:, :, None] * d, axis=1)


def x_energy(mu: Sequence[float], pos: Sequence, vel: Sequence, soft: float) -> float:
    """Numpy float64 of the energy."""
    m = np.array(mu, dtype=np.float64)
    r = np.array(pos, dtype=np.float64)
    v = np.array(vel, dtype=np.float64)
    kin = 0.5 * float(np.sum(m * np.sum(v * v, axis=1)))
    iu = np.triu_indices(len(m), 1)
    d = r[None, :, :] - r[:, None, :]
    dist = np.sqrt(np.sum(d * d, axis=2) + soft * soft)
    pot = float(np.sum((m[:, None] * m[None, :])[iu] / dist[iu]))
    return kin - pot


def x_flow(mu: Sequence[float], pos: Sequence, vel: Sequence, soft: float,
           t: float) -> np.ndarray | None:
    """Scipy solve_ivp (DOP853) of the equations of motion over t: rows [x, v] per body."""
    n = len(mu)
    if t == 0:
        return np.hstack([np.array(pos, dtype=float), np.array(vel, dtype=float)])

    def rhs(_t: float, y: np.ndarray) -> np.ndarray:
        r = y[: 3 * n].reshape(n, 3)
        return np.concatenate([y[3 * n:], x_accelerations(mu, r, soft).ravel()])

    y0 = np.concatenate([np.array(pos, dtype=float).ravel(), np.array(vel, dtype=float).ravel()])
    sol = solve_ivp(rhs, (0.0, t), y0, method="DOP853", rtol=1e-12, atol=1e-12)
    if not sol.success:
        return None
    y = sol.y[:, -1]
    return np.hstack([y[: 3 * n].reshape(n, 3), y[3 * n:].reshape(n, 3)])


def x_vector(name: str, args: Sequence) -> list | None:
    """Numpy float64 of the small closed forms (route X of the other functions)."""
    a = [np.array(x, dtype=np.float64) if isinstance(x, list) else x for x in args]
    if name == "momentum":
        return list(np.sum(np.array(a[0])[:, None] * np.array(a[1]), axis=0))
    if name == "angular_momentum":
        return list(np.sum(np.array(a[0])[:, None] * np.cross(a[1], a[2]), axis=0))
    if name == "center_of_mass":
        m = np.array(a[0])
        if m.sum() == 0:
            return None
        return list(m @ np.array(a[1]) / m.sum()) + list(m @ np.array(a[2]) / m.sum())
    return None


def order_check(weights: Sequence[mpf], order: int) -> float:
    """Return the error ratio of a circular orbit at steps h and h/2 (route P of the generator)."""
    errs = []
    for h in (mpf(1) / 4, mpf(1) / 8):
        pos = [[mpf(0)] * 3, [mpf(1), mpf(0), mpf(0)]]
        vel = [[mpf(0)] * 3, [mpf(0), mpf(1), mpf(0)]]
        steps = int(2 / h)
        s_compose(weights, Bodies([mpf(1), mpf(0)], pos, vel), Run(mpf(0), h, steps))
        errs.append(mpmath.hypot(pos[1][0] - mpmath.cos(2), pos[1][1] - mpmath.sin(2)))
    return float(errs[0] / errs[1] / 2**order)


def weights(order: int) -> list:
    """Return the triple-jump weights of order 4, 6, 8 at 60 digits (sum 1)."""
    w = [mpf(1)]
    for k in range(2, order, 2):
        s = mpmath.root(2, k + 1)
        w1 = 1 / (2 - s)
        w0 = -s / (2 - s)
        w = [w1 * x for x in w] + [w0 * x for x in w] + [w1 * x for x in w]
    return w


def seven_stage_weights() -> list:
    """Return the seven weights w3, w2, w1, w0, w1, w2, w3 of the 7-stage sixth-order method.

    Source: H. Yoshida, Physics Letters A 150 (1990) 262, solution A, as printed in the task
    NBODY-YOSHIDA6-SEVEN-STAGE-RS (the printed digits are used as given; they are exact decimals
    at 60 digits here, and the order check of the generator measures their order).
    """
    w1 = mpf("-1.17767998417887")
    w2 = mpf("0.235573213359357")
    w3 = mpf("0.784513610477560")
    w0 = 1 - 2 * (w1 + w2 + w3)
    return [w3, w2, w1, w0, w1, w2, w3]


def run_integrator(ar: Ar, name: str, w: dict, bodies: Bodies, run: Run) -> None:
    """Dispatch to the stated operations of one integrator."""
    if name == "leapfrog_kdk":
        leapfrog_kdk(ar, bodies, run)
    elif name == "leapfrog_dkd":
        leapfrog_dkd(ar, bodies, run)
    else:
        compose(ar, w[name], bodies, run)


def s_run_integrator(name: str, w: dict, bodies: Bodies, run: Run) -> None:
    """Run route S of one integrator."""
    if name == "leapfrog_kdk":
        s_leapfrog("kdk", bodies, run)
    elif name == "leapfrog_dkd":
        s_leapfrog("dkd", bodies, run)
    else:
        s_compose([mpf(x) for x in w[name]], bodies, run)
