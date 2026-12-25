"""Check that the text a user reads has no internal words (standard library only).

Reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note)
and the doc comments of src/. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: NBODY- and at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with NBODY-.
Fenced code blocks are skipped. cobol/, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/ are not read. Keys "row:" in spec/ are not read.

Usage: tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry needs a reason.
WORK_NOTES = {}  # no docs/*.md work note has an internal word; add entries with a reason

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"NBODY-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
ROW_TASK = re.compile(r"\b(?:[Rr]ow|[Tt]ask) NBODY-[A-Z0-9-]*")
SPEC_FIELD = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(///|//!)")


def problems(name: str, lines: list[str]) -> list[str]:
    """Return one finding per line that matches a rule."""
    out = []
    for no, text in enumerate(lines, 1):
        for rx, what in (
            (PLAN_ROW, "plan row"),
            (TASK_NAME, "task name"),
            (ROW_TASK, "row or task name"),
        ):
            if rx.search(text):
                out.append(f"{name}:{no}: {what}: {text.strip()}")
    return out


def text_lines(path: Path) -> list[str]:
    """Return the lines of a page, with fenced code blocks blanked."""
    lines, fence = [], False
    for raw in path.read_text(encoding="utf-8").splitlines():
        if raw.lstrip().startswith("```"):
            fence = not fence
            lines.append("")
            continue
        lines.append("" if fence else raw)
    return lines


def spec_lines(path: Path) -> list[str]:
    """Return only the citation field lines of a spec file."""
    return [
        line if SPEC_FIELD.match(line) else ""
        for line in path.read_text(encoding="utf-8").splitlines()
    ]


def src_lines(path: Path) -> list[str]:
    """Return only the doc comment lines of a source file."""
    return [
        line if DOC_COMMENT.match(line) else ""
        for line in path.read_text(encoding="utf-8").splitlines()
    ]


def targets() -> list[Path]:
    """Return the user-facing files that are checked."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    files += sorted(
        p
        for d in ("docs/pages", "docs/guide", "docs/validation")
        for p in (ROOT / d).rglob("*")
        if p.is_file()
    )
    return [
        f
        for f in files
        if f.exists()
        and f.relative_to(ROOT).as_posix() not in WORK_NOTES
        and not f.relative_to(ROOT).as_posix().startswith("cobol/")
        and f.relative_to(ROOT).parts[0] not in ("target", ".git")
    ]


def check_repo() -> list[str]:
    """Return every finding in the user-facing files."""
    found = []
    for f in targets():
        rel = f.relative_to(ROOT).as_posix()
        if f.suffix not in (".md", ".txt", ".html", ".json", ".yaml", ".yml", ".rst", ""):
            continue
        found += problems(rel, text_lines(f))
    for f in sorted((ROOT / "spec").rglob("*.yaml")):
        rel = f.relative_to(ROOT).as_posix()
        found += problems(rel, spec_lines(f))
    for f in sorted((ROOT / "src").rglob("*.rs")):
        rel = f.relative_to(ROOT).as_posix()
        found += problems(rel, src_lines(f))
    return found


def self_test() -> int:
    """Run the built-in cases; return 0 when they all pass."""
    cases = [
        ("plan row", ["see the plan row here"], 1),
        ("plan rows", ["two plan rows"], 1),
        ("task name", ["see NBODY-SUZUKI-FRACTAL-COMPOSITIONS"], 1),
        ("task name short", ["see NBODY-ONE-TWO"], 0),
        ("Row prefix", ["Row NBODY-SUZUKI-FRACTAL-COMPOSITIONS"], 1),
        ("task prefix", ["task NBODY-X"], 1),
        ("COBOL name passes", ["RM-LEAP-OK and RM-ADD-OK are COBOL names"], 0),
        ("clean text passes", ["The leapfrog method is second order."], 0),
    ]
    failed = []
    for label, lines, want in cases:
        got = len(problems("case", lines))
        if (got > 0) != (want > 0):
            failed.append(f"{label}: expected {want} finding(s), got {got}")
    if failed:
        print("self-test FAILED:\n  " + "\n  ".join(failed))
        return 1
    print(f"self-test passed: {len(cases)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test and then the repository check."""
    if "--self-test" in argv:
        return self_test()
    if self_test():
        return 1
    found = check_repo()
    for line in found:
        print(line)
    if found:
        print(f"check_user_text: {len(found)} problem(s)")
        return 1
    print("check_user_text: clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
