"""Generate changeover and mutual Hill reference data using the approved oracle."""
from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import sys

import mpmath
import numpy as np
import scipy
from mpmath import mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
HILL_CASES = (
    (1, 1, 1e-9, 0, 1),
    (1, 1, 1e-3, 0, 1),
    (1e-2, 1e2, 1e-6, 2e-6, 1),
    (1e2, 1e2, 1e-9, 1e-9, 1),
    (0.1, 10, 1e-5, 3e-5, 2),
    (10, 0.1, 1e-8, 1e-7, 1e3),
)


def main() -> None:
    """Write f32 and f64 oracle rows."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(tz=dt.UTC).date().isoformat())
    args = parser.parse_args()
    mp.dps = 60
    header = (
        f"# gen_changeover.py v1; Python {sys.version.split()[0]}; "
        f"mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"date {args.date}; precision 60; bound k=8\n"
    )
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = [header, "function\tcase\targs\terror\to\tscale\tk\tx\n"]
        _changeover_rows(rows, dtype)
        _hill_rows(rows, dtype)
        rows.extend(
            (
                "changeover_weight\terror_r\t-1,1\tInvalidInput:r\t-\t-\t-\t-\n",
                "mutual_hill_radius\terror_central\t1,1,1,0,0\tInvalidInput:mu_central\t-\t-\t-\t-\n",
            )
        )
        path = ROOT / "tests" / "data" / f"changeover{suffix}.tsv"
        path.write_text("".join(rows), encoding="utf-8")


def _changeover_rows(rows: list[str], dtype: type) -> None:
    """Append 41 normalized radii at three critical radii, for both functions."""
    for i in range(41):
        y0 = mp.mpf(i) / 40 - mp.mpf("0.5")
        for crit in (mp.mpf("1e-3"), mp.mpf(1), mp.mpf(1000)):
            r0 = crit * (mp.mpf("0.1") + mp.mpf("0.9") * y0)
            r, c = dtype(float(r0)), dtype(float(crit))
            rm, cm = mp.mpf(float(r)), mp.mpf(float(c))
            y = (rm - cm / 10) / (cm * 9 / 10)
            weight = (
                mp.mpf(0) if y <= 0 else mp.mpf(1) if y >= 1
                else y**3 * (10 + y * (-15 + 6 * y))
            )
            derivative = (
                mp.mpf(0)
                if y <= 0 or y >= 1
                else (30 * y**2 - 60 * y**3 + 30 * y**4) / (mp.mpf("0.9") * cm)
            )
            values = (
                ("changeover_weight", weight, mp.mpf(1)),
                ("changeover_weight_derivative", derivative, max(mp.mpf(1), abs(derivative))),
            )
            for function, value, scale in values:
                error, oracle = ("InvalidInput:r", "-") if r < 0 else ("-", mp.nstr(value, 35))
                rows.append(
                    f"{function}\ty{i}_{crit}\t{float(r)},{float(c)}\t{error}\t{oracle}\t"
                    f"{float(scale):.17g}\t8\t-\n"
                )


def _hill_rows(rows: list[str], dtype: type) -> None:
    """Append mutual Hill oracle rows across the specified scales and ratios."""
    for i, raw in enumerate(HILL_CASES):
        vals = [dtype(v) for v in raw]
        m1, m2, central = (mp.mpf(float(v)) for v in vals[2:])
        a1, a2 = (mp.mpf(float(v)) for v in vals[:2])
        value = ((m1 + m2) / (3 * central)) ** (mp.mpf(1) / 3) * (a1 + a2) / 2
        args = ",".join(str(float(v)) for v in vals)
        rows.append(
            f"mutual_hill_radius\thill{i}\t{args}\t-\t{mp.nstr(value, 35)}\t"
            f"{float(abs(value)):.17g}\t8\t-\n"
        )


if __name__ == "__main__":
    main()
