"""Generate compensated KDK data independently of the Rust implementation.

Run with an oracle Python: python -I tools/oracle/gen_leapfrog_compensated.py --date YYYY-MM-DD.
Only the two tests/data/leapfrog_compensated*.tsv files are written.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
import sys

import mpmath
import numpy as np
import scipy
from mpmath import mp, mpf

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
gf = importlib.import_module("gen_fixtures")
fm = importlib.import_module("formulas")
FUNCTION = "leapfrog_kdk_compensated"


def update(values: list, rates: list, corrections: list, h: object) -> None:
    """Apply the specified compensated component updates with one rounding per operation."""
    for value, rate, correction in zip(values, rates, corrections, strict=True):
        for j in range(3):
            y = h * rate[j] - correction[j]
            s = value[j] + y
            correction[j] = (s - value[j]) - y
            value[j] = s


def model(typ: str, name: str, soft: float, dt: float, steps: int) -> list:
    """Run the float model with gravity operations from formulas.py."""
    ar = gf.TYPES[typ][0]
    mu, pos, vel = (gf.conv(ar, v) for v in gf.system_in(name, typ))
    pc = [[ar.c(0)] * 3 for _ in mu]
    vc = [[ar.c(0)] * 3 for _ in mu]
    h = ar.c(dt)
    half = h * ar.c(0.5)
    acc = fm.accelerations(ar, mu, pos, ar.c(soft))
    for _ in range(steps):
        update(vel, acc, vc, half)
        update(pos, vel, pc, h)
        acc = fm.accelerations(ar, mu, pos, ar.c(soft))
        update(vel, acc, vc, half)
    return gf.flat(pos, vel)


def add_case(g: gf.Gen, name: str, soft: float, dt: float, steps: int) -> None:
    """Measure model error against exact-sum KDK in mpmath at 60 digits."""
    soft, dt = gf.rnd(soft, g.typ), gf.rnd(dt, g.typ)
    mu, pos, vel = gf.system_in(name, g.typ)
    mmu, p, v = (gf.conv(fm.MP, a) for a in (mu, pos, vel))
    fm.leapfrog_kdk(fm.MP, fm.Bodies(mmu, p, v), fm.Run(mpf(soft), mpf(dt), steps))
    oracle = gf.flat(p, v)
    rscale = max(abs(x) for body in pos + p for x in body)
    vscale = max(abs(x) for body in vel + v for x in body)
    scale = [mpf(x) for _ in mu for x in [rscale] * 3 + [vscale] * 3]
    x = fm.x_flow(mu, pos, vel, soft, dt * steps)
    assert x is not None, f"DOP853 failed for {name}"
    args = f"{soft!r},{dt!r},{steps}"
    g.values(FUNCTION, f"{name}_s{soft}_h{dt}_n{steps}", args, name, oracle, scale,
             lambda: model(g.typ, name, soft, dt, steps), None, list(x.ravel()), 0.05)


def generate(typ: str, date: str) -> None:
    """Write values, input errors and provenance for one precision."""
    g = gf.Gen(typ)
    far = "far6" if typ == "f64" else "far3"
    for name, dt in [("circular", 0.001), ("chain5", 0.0001),
                     ("close", 1e-7), (far, 0.001)]:
        for steps in (1, 10, 100):
            add_case(g, name, 0.0, dt, steps)
    for name, soft, dt, steps in [
        ("close", 0.001, 1e-7, 100), ("circular", 0.0, -0.001, 100),
        ("circular", 0.0, 0.0, 10), ("circular", 0.0, 0.001, 0),
        ("single", 0.0, 0.1, 100), ("coincident", 0.1, 0.001, 10),
    ]:
        add_case(g, name, soft, dt, steps)
    for case, name, args, error in [
        ("empty", "empty", "0.0,0.001,1", "mu"),
        ("negmu", "negmu", "0.0,0.001,1", "mu"),
        ("nanpos", "nanpos", "0.0,0.001,1", "pos"),
        ("infvel", "infvel", "0.0,0.001,1", "vel"),
        ("short_pos", "kepler", "0.0,0.001,1", "pos"),
        ("short_vel", "kepler", "0.0,0.001,1", "vel"),
        ("short_acc", "kepler", "0.0,0.001,1", "acc"),
        ("short_pos_c", "kepler", "0.0,0.001,1", "pos_c"),
        ("short_vel_c", "kepler", "0.0,0.001,1", "vel_c"),
        ("nan_pos_c", "kepler", "0.0,0.001,1", "pos_c"),
        ("nan_vel_c", "kepler", "0.0,0.001,1", "vel_c"),
        ("inf_pos_c", "kepler", "0.0,0.001,1", "pos_c"),
        ("inf_vel_c", "kepler", "0.0,0.001,1", "vel_c"),
        ("bad_soft", "kepler", "-1.0,0.001,1", "softening"),
        ("nan_soft", "kepler", "nan,0.001,1", "softening"),
        ("nan_dt", "kepler", "0.0,nan,1", "dt"),
    ]:
        g.error(FUNCTION, case, args, name, f"InvalidInput:{error}")
    for steps in (0, 1):
        g.error(FUNCTION, f"coincident_{steps}", f"0.0,0.001,{steps}",
                "coincident", "NoValue")
    header = [
        f"# generator: tools/oracle/gen_leapfrog_compensated.py 1.0; date {date}",
        (f"# python {platform.python_version()}, mpmath {mpmath.__version__}, "
         f"numpy {np.__version__}, scipy {scipy.__version__}"),
        f"# type: {typ}; route O: mpmath {mp.dps} digits; exact-sum KDK from rounded inputs",
        ("# systems: tests/fixtures/systems.tsv rounded to type; circular = unit-radius "
         "test particle around unit mass (kepler with mu[1]=0, vy[1]=1, vz[1]=0)"),
        "# per body: x,y,z,vx,vy,vz; args: softening,dt,steps",
        "# bound: |y-o| <= k eps scale; eps=2^-52 (f64), 2^-23 (f32)",
        "# scale: largest absolute position or velocity part at start and end, respectively",
        ("# k: smallest power of two >= four times worst float-model error/(eps scale); "
         "at least 16; model uses the stated compensated operations and formulas.py gravity"),
        ("# X: scipy solve_ivp DOP853; |y-x| <= k eps scale + |x-o|; "
         "x omitted if |x-o| > 0.05 scale"),
        f"# X values omitted: {g.x_dropped}; errors: InvalidInput:<name> or NoValue",
        "\t".join(gf.COLUMNS),
    ]
    out = ROOT / "tests" / "data"
    out.mkdir(exist_ok=True)
    suffix = "_f32" if typ == "f32" else ""
    path = out / f"leapfrog_compensated{suffix}.tsv"
    path.write_text("\n".join(header + ["\t".join(row) for row in g.rows]) + "\n",
                    encoding="utf-8")
    print(f"{path.relative_to(ROOT)}: {len(g.rows)} rows")


def main() -> None:
    """Read the existing systems and generate both data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    # Read the canonical systems rather than maintaining a second list of input values.
    for line in (ROOT / "tests" / "fixtures" / "systems.tsv").read_text().splitlines():
        if line.startswith(("#", "system")):
            continue
        name, _n, values = line.split("\t")
        numbers = [float(x) for x in values.split(",")] if values != "-" else []
        gf.SYSTEMS[name] = [(b[0], b[1:4], b[4:7])
                            for b in [numbers[i:i + 7] for i in range(0, len(numbers), 7)]]
    gf.SYSTEMS["circular"] = [(1.0, [0.0] * 3, [0.0] * 3),
                              (0.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])]
    for typ in ("f64", "f32"):
        generate(typ, args.date)


if __name__ == "__main__":
    main()
