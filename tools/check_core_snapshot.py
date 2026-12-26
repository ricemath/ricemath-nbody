"""Check a vendored copy against its SNAPSHOT file (Python standard library only).

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one file of the folder. A missing, extra,
changed or linked file fails and the output names it.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_want(snap: Path) -> dict[str, str]:
    """Read the `file <sha256> <path>` lines of SNAPSHOT."""
    want: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            want[parts[2]] = parts[1]
    return want


def list_files(folder: Path, problems: list[str]) -> set[str]:
    """List the files below `folder`, except SNAPSHOT; a link is a problem."""
    have: set[str] = set()
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            problems.append(f"{rel}: linked")
        elif path.is_file() and rel != "SNAPSHOT":
            have.add(rel)
    return have


def check(folder: Path) -> list[str]:
    """Return the problem lines; the list is empty when the folder matches SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return [f"{snap}: SNAPSHOT is missing or linked"]
    want = read_want(snap)
    problems: list[str] = []
    have = list_files(folder, problems)
    linked = {p.split(":")[0] for p in problems}
    for rel in sorted(want):
        if rel in linked:
            continue
        if rel not in have:
            problems.append(f"{rel}: missing")
        elif hashlib.sha256((folder / rel).read_bytes()).hexdigest() != want[rel]:
            problems.append(f"{rel}: changed")
    problems.extend(f"{rel}: extra" for rel in sorted(have - set(want)))
    return problems


def self_test() -> bool:
    """Make four damaged copies below target/ and checks that each one fails by name."""
    target = ROOT / "target" / "snapshot-self-test"
    shutil.rmtree(target, ignore_errors=True)
    target.mkdir(parents=True)
    ok = not check(DEFAULT)
    for name in ("changed", "missing", "extra", "linked"):
        copy = target / name
        shutil.copytree(DEFAULT, copy)
        rules = copy / "src" / "rules.rs"
        if name == "changed":
            rules.write_bytes(rules.read_bytes() + b"x")
        elif name == "missing":
            rules.unlink()
        elif name == "extra":
            rules = copy / "src" / "new.rs"
            rules.write_bytes(b"")
        else:
            rules.unlink()
            rules.symlink_to(DEFAULT / "src" / "rules.rs")
        expected = f"src/{rules.name}: {name}"
        if expected not in check(copy):
            ok = False
            sys.stderr.write(f"self-test: {name} not found\n")
    shutil.rmtree(target, ignore_errors=True)
    return ok


def main(argv: list[str]) -> int:
    """Run the check or the self-test and returns the exit code."""
    if argv[1:] == ["--self-test"]:
        if self_test():
            sys.stdout.write("check_core_snapshot: self-test ok\n")
            return 0
        return 1
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        sys.stderr.write(f"check_core_snapshot: {problem}\n")
    if problems:
        return 1
    sys.stdout.write("check_core_snapshot: ok\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
