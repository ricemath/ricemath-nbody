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


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(tz=dt.UTC).date().isoformat())
    args = parser.parse_args()
    mp.dps = 60
    header = (f"# gen_changeover.py v1; Python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}; date {args.date}; precision 60; bound k=8\n")
    for typ, dtype, suffix in (("f64", np.float64, ""), ("f32", np.float32, "_f32")):
        rows = [header, "function\tcase\targs\terror\to\tscale\tk\tx\n"]
        for i in range(41):
            y0 = mp.mpf(i) / 40 - mp.mpf("0.5")
            for crit in (mp.mpf("1e-3"), mp.mpf(1), mp.mpf(1000)):
                r0 = crit * (mp.mpf("0.1") + mp.mpf("0.9") * y0)
                r, c = dtype(float(r0)), dtype(float(crit))
                yr = (mp.mpf(float(r)) - mp.mpf(float(c)) / 10) / (mp.mpf(float(c)) * mp.mpf(9) / 10)
                kref = mp.mpf(0) if yr <= 0 else mp.mpf(1) if yr >= 1 else yr**3 * (10 + yr * (-15 + 6*yr))
                dref = mp.mpf(0) if yr <= 0 or yr >= 1 else (30*yr**2 - 60*yr**3 + 30*yr**4)/(mp.mpf("0.9")*mp.mpf(float(c)))
                for fn, val, scale in (("changeover_weight", kref, 1), ("changeover_weight_derivative", dref, max(mp.mpf(1), abs(dref)))):
                    error, oracle = ("InvalidInput:r", "-") if r < 0 else ("-", mp.nstr(val, 35))
                    rows.append(f"{fn}\ty{i}_{crit}\t{float(r)},{float(c)}\t{error}\t{oracle}\t{float(scale):.17g}\t8\t-\n")
        for j, (a1, a2, m1, m2, mc) in enumerate(((1,1,1e-9,0,1),(1,1,1e-3,0,1),(1e-2,1e2,1e-6,2e-6,1),(1e2,1e2,1e-9,1e-9,1),(0.1,10,1e-5,3e-5,2),(10,0.1,1e-8,1e-7,1e3))):
            vals = [dtype(v) for v in (a1,a2,m1,m2,mc)]
            exact = ((mp.mpf(float(vals[2]))+mp.mpf(float(vals[3])))/(3*mp.mpf(float(vals[4]))))**(mp.mpf(1)/3)*(mp.mpf(float(vals[0]))+mp.mpf(float(vals[1])))/2
            rows.append(f"mutual_hill_radius\thill{j}\t{','.join(str(float(v)) for v in vals)}\t-\t{mp.nstr(exact,35)}\t{float(abs(exact)):.17g}\t8\t-\n")
        rows.append("changeover_weight\terror_r\t-1,1\tInvalidInput:r\t-\t-\t-\t-\n")
        rows.append("mutual_hill_radius\terror_central\t1,1,1,0,0\tInvalidInput:mu_central\t-\t-\t-\t-\n")
        (ROOT / "tests" / "data" / f"changeover{suffix}.tsv").write_text("".join(rows), encoding="utf-8")

if __name__ == "__main__":
    main()
