"""Turns the reference files of tests/data into the binary file that the COBOL data replay reads.

Usage: python3 -I cobol/tools/make_data_replay.py <repository root> <output folder>

It writes data64.dat. The record has the layout of make_replay.py (see there), with one record per
output component, so the COBOL program checks one number per record. No value is typed here: every
number comes from the files of tests/data and tests/fixtures/systems.tsv. Rows whose system is too
large for the record stop the run.
"""

import struct
import sys
from pathlib import Path
from typing import NamedTuple

FUNCS = [
    "suzuki4",
    "suzuki6",
    "kepler_drift",
    "leapfrog_kdk_compensated",
    "pair_semi_major_axis",
    "pair_eccentricity",
    "min_pair_period",
    "moment_of_inertia",
    "moment_of_inertia_rate",
    "inertia_tensor",
    "linear_collision_time",
    "merge_pair",
    "wisdom_holman",
]
MAXN = 64
NARGS = 16
HEAD = struct.Struct("<8i")
NUM = 3 + NARGS + MAXN * 7
RECORD = HEAD.size + 8 * NUM
KIND = {"-": 0, "InvalidInput": 1, "NoValue": 2}
SHORT_LEN = {"short_pos": (0,), "short_vel": (1,), "short_acc": (2,)}
SHORT_CODE = {"short_pos_c": 4, "short_vel_c": 5}
# Files with one row per output component
# (columns: function case args system index error o scale k).
PER_COMPONENT = ["suzuki.tsv", "kepler_drift.tsv", "leapfrog_compensated.tsv"]
# Files with a list in o (columns: function case mu pos vel [dt steps] error o scale k).
LISTED = ["pair_elements.tsv", "inertia.tsv", "wisdom_holman.tsv"]


def numbers(text: str) -> list[float]:
    """Return the comma or semicolon separated numbers of a field; a dash is none."""
    return [] if text in ("-", "") else [float(x) for x in text.replace(";", ",").split(",")]


def pad(values: list[float], size: int) -> list[float]:
    """Fill a list with zeros up to size."""
    return values + [0.0] * (size - len(values))


def systems(path: Path) -> dict[str, tuple[int, list[float]]]:
    """Map system name to (n, values)."""
    out = {}
    for line in path.read_text().splitlines():
        if line.startswith(("#", "system")):
            continue
        name, n, vals = line.split("\t")
        out[name] = (int(n), numbers(vals))
    # The header of tests/data/leapfrog_compensated.tsv defines "circular" as the system "kepler"
    # with mu[1] = 0, vy[1] = 1 and vz[1] = 0 (body 1 starts at offset 7 of the values).
    n, vals = out["kepler"]
    vals = list(vals)
    vals[7], vals[7 + 5], vals[7 + 6] = 0.0, 1.0, 0.0
    out["circular"] = (n, vals)
    return out


class Row(NamedTuple):
    """The fields of one record. sizes are the lengths of pos, vel, acc and a short code."""

    fn: str
    n: int
    idx: int
    kind: int
    args: list[float]
    out: tuple[float, float, float]
    mu: list[float]
    pos: list[float]
    vel: list[float]
    sizes: tuple[int, int, int, int] | None = None


def record(row: Row) -> bytes:
    """Pack one record."""
    fn, n, idx, kind, args, out, mu, pos, vel, sizes = row
    if n > MAXN or len(args) > NARGS:
        sys.exit("make_data_replay: row too large: " + fn)
    np_, nv, nw, short = sizes or (n, n, n, 0)
    rec = HEAD.pack(FUNCS.index(fn), short, n, np_, nv, nw, idx, kind)
    rec += struct.pack(f"<{NUM}d", *[*pad(args, NARGS), *out, *pad(mu, MAXN),
                                      *pad(pos, 3 * MAXN), *pad(vel, 3 * MAXN)])
    assert len(rec) == RECORD
    return rec


def kind_of(want: str) -> int:
    """Error kind of the error column."""
    return KIND[want.split(":", maxsplit=1)[0]]


def component_sizes(
    label: str, n: int, args: list[float]
) -> tuple[tuple[int, int, int, int], list[float]]:
    """Return the sizes (pos, vel, acc, short code) and the args that a case label asks for."""
    sizes = [n, n, n, 0]
    if n and label in SHORT_LEN:
        sizes[SHORT_LEN[label][0]] = n - 1
    elif n and label in SHORT_CODE:
        sizes[3] = SHORT_CODE[label]
    elif label[:3] in ("nan", "inf") and label.endswith(("pos_c", "vel_c")):
        sizes[3] = 6 if label.endswith("pos_c") else 7
        args = [*args, *[0.0] * (NARGS - 1 - len(args)), float(label[:3])]
    return (sizes[0], sizes[1], sizes[2], sizes[3]), args


def per_component(path: Path, syst: dict[str, tuple[int, list[float]]]) -> list[bytes]:
    """Rows with one component each."""
    recs = []
    for line in path.read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        f = line.split("\t")
        fn, args, sysid, idx, want = f[0], numbers(f[2]), f[3], int(f[4]), f[5]
        out = (0.0, 0.0, 0.0)
        if want == "-":
            out = (float(f[6]), float(f[7]), float(f[8]))
        n, vals = syst[sysid] if sysid != "-" else (0, [])
        mu = [vals[7 * i] for i in range(n)]
        pos = [vals[7 * i + 1 + c] for i in range(n) for c in range(3)]
        vel = [vals[7 * i + 4 + c] for i in range(n) for c in range(3)]
        sizes, args = component_sizes(f[1], n, args)
        recs.append(record(Row(fn, n, idx, kind_of(want), args, out, mu, pos, vel, sizes)))
    return recs


def listed(path: Path) -> list[bytes]:
    """Rows with lists of values: one record for each component of o."""
    recs = []
    for line in path.read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        f = line.split("\t")
        fn = f[0]
        if fn == "wisdom_holman" and f[2] == "-":
            # The error rows of this file state a mutation of the baseline, not the inputs.
            # The hand-written program invalid.cob tests invalid inputs instead.
            continue
        mu, pos, vel = numbers(f[2]), numbers(f[3]), numbers(f[4])
        extra = [float(x) for x in f[5:7]] if fn == "wisdom_holman" else []
        rest = f[7:] if fn == "wisdom_holman" else f[5:]
        want = rest[0]
        args = extra.copy()
        n = len(mu)
        if fn in ("pair_semi_major_axis", "pair_eccentricity"):
            args = [*mu, *pos, *vel]
            n, mu, pos, vel = 0, [], [], []
        elif fn == "min_pair_period":
            n = len(mu)
        sizes = (len(pos) // 3, len(vel) // 3, n, 0)
        if f[1] == "short_pos" and n:
            sizes = (n - 1, sizes[1], n, 0)
        elif f[1] == "short_vel" and n:
            sizes = (sizes[0], n - 1, n, 0)
        if want != "-":
            recs.append(record(Row(fn, n, 0, kind_of(want), args, (0.0, 0.0, 0.0), mu, pos, vel,
                                   sizes)))
            continue
        o, scale, k = numbers(rest[1]), numbers(rest[2]), float(rest[3])
        for i, value in enumerate(o):
            s = scale[i] if len(scale) == len(o) else scale[0]
            recs.append(record(Row(fn, n, i, 0, args, (value, s, k), mu, pos, vel, sizes)))
    return recs


def collision(path: Path) -> list[bytes]:
    """linear_collision_time and merge_pair rows. Result 0 is the present flag, 1 the time."""
    recs = []
    for line in path.read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        cols = line.split("\t")
        fn, args_text, want, t = cols[0], cols[2], cols[3], cols[4]
        args = numbers(args_text)
        if want != "-":
            recs.append(record(Row(fn, 0, 0, kind_of(want), args, (0.0, 0.0, 0.0), [], [], [])))
        elif fn == "merge_pair" or t != "none":
            if fn == "linear_collision_time":
                recs.append(record(Row(fn, 0, 0, 0, args, (1.0, 0.0, 0.0), [], [], [])))
                idx = 1
            else:
                idx = 0
            value = float(t)
            out = (value, max(1.0, abs(value)), 4.0)
            recs.append(record(Row(fn, 0, idx, 0, args, out, [], [], [])))
        else:
            recs.append(record(Row(fn, 0, 0, 0, args, (0.0, 0.0, 0.0), [], [], [])))
    return recs


def main() -> None:
    """Entry point."""
    root, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    data = root / "tests" / "data"
    syst = systems(root / "tests" / "fixtures" / "systems.tsv")
    recs: list[bytes] = []
    for name in PER_COMPONENT:
        recs += per_component(data / name, syst)
    for name in LISTED:
        recs += listed(data / name)
    recs += collision(data / "collision.tsv")
    with (out / "data64.dat").open("wb") as fh:
        fh.writelines(recs)
    print("data64.dat", len(recs), "rows; record", RECORD)


if __name__ == "__main__":
    main()
