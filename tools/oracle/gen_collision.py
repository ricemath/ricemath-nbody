"""Generate compact collision and merger reference data using the approved oracle."""

from __future__ import annotations

import argparse
import datetime as datetime_module
import pathlib
import sys

import mpmath
import numpy as np
import scipy
from mpmath import mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
CASES = [
    ("head", (0, 0, 0, 0, 0, 0, 2, 0, 0, -1, 0, 0, 1, 3)),
    ("touch", (0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 2)),
    ("miss", (0, 0, 0, 0, 0, 0, 2, 2, 0, -1, 0, 0, 1, 3)),
    ("recede", (0, 0, 0, 0, 0, 0, 2, 0, 0, 1, 0, 0, 1, 3)),
    ("after", (0, 0, 0, 0, 0, 0, 5, 0, 0, -1, 0, 0, 1, 2)),
]


def main() -> None:
    """Write f32 and f64 collision reference rows."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime_module.datetime.now(tz=datetime_module.UTC).date().isoformat())
    args = parser.parse_args()
    mp.dps = 60
    header = (
        f"# gen_collision.py v1; Python {sys.version.split()[0]}; "
        f"mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}; precision 60; bound k=4\n"
    )
    for typ in ("f64", "f32"):
        path = ROOT / "tests" / "data" / f"collision{'_f32' if typ == 'f32' else ''}.tsv"
        lines = [header, "function\tcase\targs\terror\tt\n"]
        for name, raw in CASES:
            vals = np.asarray(raw, dtype=np.float32 if typ == "f32" else np.float64).tolist()
            x, y, z, vx, vy, vz, X, Y, Z, VX, VY, VZ, R, dt = map(mp.mpf, vals)
            dr = [X - x, Y - y, Z - z]
            dv = [VX - vx, VY - vy, VZ - vz]
            d2 = sum(q * q for q in dr)
            a = sum(q * q for q in dv)
            b = sum(q * w for q, w in zip(dr, dv, strict=True))
            c = d2 - R * R
            t = (
                mp.mpf(0)
                if c <= 0
                else (
                    None
                    if b >= 0 or a == 0 or b * b - a * c < 0
                    else c / (-b + mp.sqrt(b * b - a * c))
                )
            )
            out = "none" if t is None or t > dt else mp.nstr(t, 30)
            lines.append(
                "linear_collision_time\t"
                + name
                + "\t"
                + ",".join(map(str, vals))
                + "\t-\t"
                + out
                + "\n"
            )
        lines.append("merge_pair\tweighted\t2,0,0,0,1,0,0,3,5,0,0,0,0,1,0\t-\t5\n")
        path.write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
