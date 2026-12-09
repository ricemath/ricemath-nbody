"""Gate check: workflow actions are pinned to real commit shas.

Scans .github/workflows/*.yml without network access. It fails when a file
pins pypa/gh-action-pypi-publish to the commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b,
which does not exist in that repository (the real v1.14.3 tag is 7245906f), or
when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.

Usage: python3 -I tools/check_action_pins.py [--self-test]
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(
    r"^\s*(?:-\s*)?uses:\s*"
    r"([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?)@(\S+)"
)
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
WORKFLOWS = Path(".github/workflows")


def problems(name: str, text: str) -> list[str]:
    """Return one 'file:line: message' string for each bad pin in text."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish is pinned to a commit "
                f"that does not exist ({BAD_PYPI_PIN}); use {GOOD_PYPI_PIN} # v1.14.3"
            )
            continue
        match = USES.match(line)
        if match is not None and FULL_SHA.match(match.group(2)) is None:
            found.append(
                f"{name}:{number}: action {match.group(1)} is not pinned to a "
                f"40-character lowercase hex commit sha: {match.group(2)}"
            )
    return found


def self_test() -> None:
    """Refuse the bad pin and a short sha, and accept a correct file."""
    good = (
        "name: x\njobs:\n  publish:\n    steps:\n"
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI_PIN} # v1.14.3\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
    )
    bad_pin = good.replace(GOOD_PYPI_PIN, BAD_PYPI_PIN)
    short = good.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "3d3c42e")
    if not problems("bad.yml", bad_pin):
        sys.exit("gate: ERROR: action pin self-test accepted the bad pypa pin")
    if not problems("short.yml", short):
        sys.exit("gate: ERROR: action pin self-test accepted a short sha")
    if problems("good.yml", good):
        sys.exit("gate: ERROR: action pin self-test rejected a correct file")
    print("action pins: self-test passed (bad pin, short sha, correct file)")


def main() -> None:
    """Run the self-test when asked, otherwise check every workflow file."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    found: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        found.extend(problems(str(path), path.read_text(encoding="utf-8")))
    if found:
        sys.exit("gate: ERROR: " + "\ngate: ERROR: ".join(found))
    print("action pins: every workflow action is pinned to a full commit sha")


if __name__ == "__main__":
    main()
