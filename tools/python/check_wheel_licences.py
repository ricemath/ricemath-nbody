"""Checks the wheels in a folder: each carries LICENSE-MIT, LICENSE-APACHE and NOTICE in *.dist-info/licenses/.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
Each copy must equal the root file; line ends are compared as LF, because Windows can change them.
Exits 1 when the folder holds no wheel, when a wheel has no copy of a file, or when a copy differs.
"""

import re
import sys
import zipfile
from pathlib import Path

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def lf(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n")


def problems(wheel: Path, root: Path = ROOT) -> list[str]:
    found = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in LICENCES:
            pattern = re.compile(r"\.dist-info/licenses/(?:.*/)?" + re.escape(name) + r"$")
            hits = [n for n in names if pattern.search(n)]
            if not hits:
                found.append(f"{wheel.name}: no {name} in *.dist-info/licenses/")
                continue
            expected = lf((root / name).read_bytes())
            for hit in hits:
                if lf(archive.read(hit)) != expected:
                    found.append(f"{wheel.name}: {hit} differs from the root {name}")
    return found


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"no wheel in {argv[1]}", file=sys.stderr)
        return 1
    bad = [p for wheel in wheels for p in problems(wheel)]
    for line in bad:
        print(line, file=sys.stderr)
    if bad:
        return 1
    print(f"{len(wheels)} wheel(s) carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
