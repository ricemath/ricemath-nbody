"""Turns the fixture cases of tests/fixtures into the binary file that the COBOL replay reads.

Usage: python3 -I cobol/tools/make_replay.py <fixtures folder> <output folder>

It writes replay64.dat (cases.tsv) and replay32.dat (cases_f32.tsv). Each record has a fixed
length and holds little-endian numbers, so the COBOL program reads the exact doubles without
parsing text. No value is typed here: every number comes from the fixture files.
"""

import struct
import sys
from pathlib import Path

FUNCS = [
    "accelerations",
    "energy",
    "momentum",
    "angular_momentum",
    "center_of_mass",
    "to_center_of_mass_frame",
    "leapfrog_kdk",
    "leapfrog_dkd",
    "yoshida4",
    "triple_jump6",
    "triple_jump8",
    "to_jacobi",
    "from_jacobi",
    "closest_pair",
    "linear_closest_approach",
    "hill_radius",
    "min_free_fall_time",
    "min_crossing_time",
    "virial_ratio",
    "split",
    "yoshida6",
]
MAXN = 64
NARGS = 16
# Record: 8 int32 (function, short code, n, np, nv, nw, index, error kind),
# then NARGS args, o, scale, k, then mu, pos (3 per body), vel (3 per body).
HEAD = struct.Struct("<8i")
NUM = 3 + NARGS + MAXN * 7
RECORD = HEAD.size + 8 * NUM
SHORT = {"short_pos": 1, "short_vel": 2, "short_acc": 3, "short_out": 3}
KIND = {"-": 0, "InvalidInput": 1, "NoValue": 2}


def systems(path: Path) -> dict[str, tuple[int, list[float]]]:
    """Map system name to (n, values)."""
    out = {}
    for line in path.read_text().splitlines():
        if line.startswith(("#", "system")):
            continue
        name, n, vals = line.split("\t")
        out[name] = (int(n), numbers(vals))
    return out


def pad(values: list[float], size: int) -> list[float]:
    """Fill a list with zeros up to size."""
    return values + [0.0] * (size - len(values))


def numbers(text: str) -> list[float]:
    """Return the comma separated numbers of a field; a dash is none."""
    return [] if text in ("-", "") else [float(x) for x in text.split(",")]


def convert(cases_list: list[Path], syst: dict[str, tuple[int, list[float]]], out: Path) -> int:
    """Write one data file; return the row count."""
    count = 0
    with out.open("wb") as fh:
        for line in [ln for cases in cases_list for ln in cases.read_text().splitlines()]:
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            fn, label, args, sysid, idx, want = f[0], f[1], numbers(f[2]), f[3], int(f[4]), f[5]
            o = scale = k = 0.0
            if want == "-":
                o, scale, k = float(f[6]), float(f[7]), float(f[8])
            n, vals = (0, [])
            if sysid != "-":
                n, vals = syst[sysid]
            sc = SHORT.get(label, 0)
            np_, nv, nw = n, n, n
            if sc == 1 and n > 0:
                np_ = n - 1
            if sc == 2 and n > 0:
                nv = n - 1
            if sc == 3 and n > 0:
                nw = n - 1
            if n > MAXN or len(args) > NARGS:
                sys.exit("make_replay: row too large: " + fn + " " + label)
            mu = [vals[7 * i] for i in range(n)]
            pos = [vals[7 * i + 1 + c] for i in range(n) for c in range(3)]
            vel = [vals[7 * i + 4 + c] for i in range(n) for c in range(3)]
            rec = HEAD.pack(FUNCS.index(fn), sc, n, np_, nv, nw, idx, KIND[want.split(":")[0]])
            rec += struct.pack(f"<{NUM}d", *(
                [*pad(args, NARGS), o, scale, k, *pad(mu, MAXN),
                 *pad(pos, 3 * MAXN), *pad(vel, 3 * MAXN)]))
            assert len(rec) == RECORD
            fh.write(rec)
            count += 1
    return count


def main() -> None:
    """Entry point."""
    fixtures, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    syst = systems(fixtures / "systems.tsv")
    # yoshida6.tsv has the rows of the seven-stage method in the format of cases.tsv.
    jobs = ((["cases.tsv", "yoshida6.tsv"], "replay64.dat"), (["cases_f32.tsv"], "replay32.dat"))
    for cases, name in jobs:
        rows = convert([fixtures / c for c in cases], syst, out / name)
        print(name, rows, "rows")
    print("record", RECORD)


if __name__ == "__main__":
    main()
