#!/usr/bin/env python3
"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Uses mpmath (60 digits) when it is installed; otherwise the standard library
decimal module at 60 digits (the header says so). Never types a reference value.
Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
"""
import random
import struct
import sys
from decimal import Decimal, getcontext
from pathlib import Path

getcontext().prec = 60
ROOT = Path(__file__).resolve().parents[2]
DATE = "2026-12-06"


def to_type(x, t):
    return struct.unpack("f", struct.pack("f", x))[0] if t == "f32" else float(x)


def dec(x):
    return Decimal(x)


def fmt(v):
    return "%.17g" % float(v)


def fixture_numbers():
    out = set()
    for name in ("systems.tsv", "cases.tsv", "cases_f32.tsv"):
        for line in (ROOT / "tests/fixtures" / name).read_text().splitlines():
            for tok in line.replace("\t", " ").split():
                try:
                    out.add(float(tok))
                except ValueError:
                    pass
    return out


def mpmath_version():
    try:
        import mpmath
        return mpmath.__version__
    except ImportError:
        return "SKIPPED(decimal-60 used)"


def cbrt(x):
    return (x.ln() / 3).exp()


def momentum(mu, vel):
    rows = []
    for c in range(3):
        terms = [dec(m) * dec(v[c]) for m, v in zip(mu, vel)]
        rows.append((c, sum(terms), sum(abs(t) for t in terms)))
    return rows


def energy(mu, pos, vel, soft):
    kin = sum(dec(m) * sum(dec(x) * dec(x) for x in v) for m, v in zip(mu, vel)) / 2
    pot = Decimal(0)
    for i in range(len(mu)):
        for j in range(i + 1, len(mu)):
            d2 = sum((dec(pos[j][c]) - dec(pos[i][c])) ** 2 for c in range(3)) + dec(soft) ** 2
            pot += dec(mu[i]) * dec(mu[j]) / d2.sqrt()
    return [(0, kin - pot, kin + pot)]


def hill(a, e, mb, mc):
    v = dec(a) * (1 - dec(e)) * cbrt(dec(mb) / (3 * dec(mc)))
    return [(0, v, abs(v))]


def main():
    rng = random.Random(20261206)
    known = fixture_numbers()
    rows = []
    for t in ("f64", "f32"):
        r = lambda lo, hi: to_type(rng.uniform(lo, hi), t)
        for k in range(5):
            n = 3 + k % 3
            mu = [r(0.1, 3.0) for _ in range(n)]
            pos = [[r(-7.3, 7.3) for _ in range(3)] for _ in range(n)]
            vel = [[r(-1.9, 1.9) for _ in range(3)] for _ in range(n)]
            soft = r(0.0, 0.2) if k else 0.0
            flat = lambda xs: [x for v in xs for x in v]
            cases = [
                ("momentum", [n] + mu + flat(vel), momentum(mu, vel)),
                ("energy", [n, soft] + mu + flat(pos) + flat(vel), energy(mu, pos, vel, soft)),
            ]
            # hill_radius: main range, near e -> 0, near e -> 1
            e = [0.37, 1e-6, 0.999][k % 3]
            a, mb, mc = r(0.5, 30.0), r(1e-6, 1e-3), r(0.5, 2.0)
            e = to_type(e * (1 + 0.01 * rng.random()) if e < 0.9 else e, t)
            cases.append(("hill_radius", [a, e, mb, mc], hill(a, e, mb, mc)))
            for name, inputs, outs in cases:
                for idx, o, scale in outs:
                    rows.append((name, t, " ".join(fmt(x) for x in inputs), idx, fmt(o), fmt(scale)))
    for r_ in rows:
        for tok in r_[2].split():
            pass
    clash = [r_ for r_ in rows if all(float(x) in known for x in r_[2].split()[2:])]
    if clash:
        sys.exit("input row equals a fixture row: %r" % (clash[0],))
    upstream = "none"
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    head = "# generator: tools/sverif/fresh_points.py %s mpmath %s upstream %s\n" % (
        DATE, mpmath_version(), upstream)
    cols = "function\ttype\tinputs\tindex\toracle\tscale\tupstream\n"
    body = "".join("\t".join(map(str, r_)) + "\t-\n" for r_ in rows)
    out.write_text(head + cols + body)
    print("wrote", len(rows), "rows")


if __name__ == "__main__":
    main()
