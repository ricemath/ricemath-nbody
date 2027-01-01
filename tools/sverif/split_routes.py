"""Independent split-map checks from the module definitions, never Rust calls.

Jacobi coordinates are a dense linear transformation, inverted by mpmath.
Kepler motion uses an eccentric-anomaly orbital basis rather than universal variables.
These verification routes cover bound, noncircular elliptic suborbits only.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Protocol

import mpmath as mp

if TYPE_CHECKING:
    from mpmath.matrices.matrices import _matrix


class Scalar(Protocol):
    """Arithmetic needed from mpmath scalars, whose operators are made at runtime."""

    def __truediv__(self, other: object) -> Scalar:
        """Divide by a scalar."""
        ...

    def __rtruediv__(self, other: object) -> Scalar:
        """Divide a scalar by this value."""
        ...

    def __mul__(self, other: object) -> Scalar:
        """Multiply by a scalar."""
        ...

    def __radd__(self, other: object) -> Scalar:
        """Add this value to a scalar."""
        ...

    def __sub__(self, other: object) -> Scalar:
        """Subtract a scalar from this value."""
        ...


def ellipse(gm: Scalar, p: list, v: list, dt: Scalar) -> tuple[list, list]:
    """Propagate a general elliptic state by its eccentric anomaly at 60 digits."""
    p, v = mp.matrix(p), mp.matrix(v)
    radius = mp.norm(p)
    alpha = 2 / radius - mp.fdot(v, v) / gm
    # The eccentricity vector follows from v cross (p cross v) / gm - p/r.
    ev = ((mp.fdot(v, v) / gm - 1 / radius) * p - mp.fdot(p, v) / gm * v)
    e, a = mp.norm(ev), 1 / alpha
    assert alpha > 0, "route S requires bound suborbits"
    assert 0 < e < 1, "route S requires noncircular elliptic suborbits"
    ex = ev / e
    cos0 = mp.fdot(p, ex) / a + e
    sin0 = mp.fdot(p, v) / (e * mp.sqrt(gm * a))
    initial = mp.atan2(sin0, cos0)
    mean = initial - e * mp.sin(initial) + mp.sqrt(gm / a**3) * dt
    u = mp.findroot(lambda x: x - e * mp.sin(x) - mean, (mean, mean + mp.mpf("0.1")))
    root, rate = mp.sqrt(1 - e * e), mp.sqrt(gm / a**3)
    normal = _cross(p, v)
    ey = _cross(normal / mp.norm(normal), ex)
    q = a * ((mp.cos(u) - e) * ex + root * mp.sin(u) * ey)
    w = a * rate / (1 - e * mp.cos(u)) * (-mp.sin(u) * ex + root * mp.cos(u) * ey)
    return list(q), list(w)


def wisdom_holman(mu: list, pos: list, vel: list, dt: Scalar, steps: int) -> list:
    """Route S: matrix Jacobi transforms, full force sums, eccentric-anomaly drifts."""
    n = len(mu)
    matrix = mp.matrix(n)
    total = sum(mu)
    for j in range(n):
        matrix[0, j] = mu[j] / total
    gm = [mp.mpf(0)]
    for i in range(1, n):
        previous = sum(mu[:i])
        matrix[i, i] = 1
        for j in range(i):
            matrix[i, j] = -mu[j] / previous
        gm.append(mu[0] * (previous + mu[i]) / previous)
    inverse = matrix**-1
    q, w = matrix * mp.matrix(pos), matrix * mp.matrix(vel)
    for _ in range(steps):
        _kick((mu, matrix, inverse, gm), q, w, dt / 2)
        for c in range(3):
            q[0, c] += dt * w[0, c]
        for i in range(1, n):
            pp, vv = ellipse(gm[i], [q[i, c] for c in range(3)],
                             [w[i, c] for c in range(3)], dt)
            for c in range(3):
                q[i, c], w[i, c] = pp[c], vv[c]
        _kick((mu, matrix, inverse, gm), q, w, dt / 2)
    p, v = inverse * q, inverse * w
    return [x for i in range(n) for x in
            (*[p[i, c] for c in range(3)], *[v[i, c] for c in range(3)])]


def _kick(transform: tuple, q: _matrix, w: _matrix, half: Scalar) -> None:
    """Use a full directed force sum followed by the Jacobi matrix."""
    mu, matrix, inverse, gm = transform
    n = len(mu)
    p, force = inverse * q, mp.matrix(n, 3)
    for i in range(n):
        for j in range(n):
            if i != j:
                d = [p[j, c] - p[i, c] for c in range(3)]
                r = mp.norm(d)
                for c in range(3):
                    force[i, c] += mu[j] * d[c] / r**3
    ja = matrix * force
    for i in range(1, n):
        r = mp.norm([q[i, c] for c in range(3)])
        for c in range(3):
            w[i, c] += half * (ja[i, c] + gm[i] * q[i, c] / r**3)


def _cross(a: _matrix | list, b: _matrix | list) -> _matrix:
    """Oriented orbital basis without division by sin or cos of the initial anomaly."""
    return mp.matrix([a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2],
                      a[0]*b[1]-a[1]*b[0]])
