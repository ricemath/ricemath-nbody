#!/usr/bin/env python3
"""Check a vendored copy against its SNAPSHOT file (Python standard library only).

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one file of the folder. A missing, extra,
changed or linked file fails and the output names it.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Returns a list of problem lines; empty when the folder matches SNAPSHOT."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snap) or not os.path.isfile(snap):
        return [f"{snap}: SNAPSHOT is missing or linked"]
    want = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                digest, rel = parts[1].split(" ")[0], parts[2]
                want[rel] = digest
    have = set()
    for base, dirs, files in os.walk(folder, followlinks=False):
        for d in list(dirs):
            if os.path.islink(os.path.join(base, d)):
                problems.append(f"{os.path.relpath(os.path.join(base, d), folder)}: linked")
                dirs.remove(d)
        for f in files:
            rel = os.path.relpath(os.path.join(base, f), folder).replace(os.sep, "/")
            if rel != "SNAPSHOT":
                have.add(rel)
    for rel in sorted(want):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            problems.append(f"{rel}: linked")
        elif rel not in have:
            problems.append(f"{rel}: missing")
        else:
            with open(path, "rb") as fh:
                if hashlib.sha256(fh.read()).hexdigest() != want[rel]:
                    problems.append(f"{rel}: changed")
    for rel in sorted(have - set(want)):
        if not any(p.startswith(rel + ":") for p in problems):
            problems.append(f"{rel}: extra")
    return problems


def self_test():
    target = os.path.join(ROOT, "target", "snapshot-self-test")
    shutil.rmtree(target, ignore_errors=True)
    os.makedirs(target)
    cases = {}
    for name in ("changed", "missing", "extra", "linked"):
        copy = os.path.join(target, name)
        shutil.copytree(DEFAULT, copy)
        cases[name] = copy
    ok = not check(DEFAULT)
    with open(os.path.join(cases["changed"], "src", "rules.rs"), "ab") as fh:
        fh.write(b"x")
    os.remove(os.path.join(cases["missing"], "src", "rules.rs"))
    with open(os.path.join(cases["extra"], "src", "new.rs"), "wb") as fh:
        fh.write(b"")
    link = os.path.join(cases["linked"], "src", "rules.rs")
    os.remove(link)
    os.symlink(os.path.join(DEFAULT, "src", "rules.rs"), link)
    for name, copy in cases.items():
        found = check(copy)
        if not any(p.startswith("src/") and name in p or ("rules.rs" in p) for p in found) and name != "extra":
            ok = False
            print(f"self-test: {name} not found", file=sys.stderr)
        if name == "extra" and not any("src/new.rs: extra" in p for p in found):
            ok = False
            print("self-test: extra not found", file=sys.stderr)
        if name in ("changed", "missing", "linked") and not any(
            f"src/rules.rs: {name}" in p for p in found
        ):
            ok = False
            print(f"self-test: {name} wrong message {found}", file=sys.stderr)
    shutil.rmtree(target, ignore_errors=True)
    return ok


def main(argv):
    if argv[1:] == ["--self-test"]:
        if self_test():
            print("check_core_snapshot: self-test ok")
            return 0
        return 1
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if problems:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
