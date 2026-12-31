"""Check that user pages do not say a package is absent from a registry."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

USER_PAGE_GLOBS = (
    "README.md",
    "docs/*.md",
    "csharp/*.md",
    "vb/*.md",
    "java/*.md",
    "kotlin/*.md",
    "perl/*.md",
    "wasm/*.md",
    "wasm/js/*.md",
    "python/*.md",
    "excel/*.md",
)

ABSENCE_RE = re.compile(
    r"\b(not on|not yet on|not in)\b.*\b(nuget|maven central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)


def check_text(text: str) -> list[tuple[int, str]]:
    """Return (line_number, line) pairs that match the forbidden phrasing."""
    hits: list[tuple[int, str]] = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        if line.lstrip().startswith("|"):
            continue
        if ABSENCE_RE.search(line):
            hits.append((lineno, line.strip()))
    return hits


def iter_user_pages(root: Path) -> list[Path]:
    """Return sorted list of user-facing markdown pages under root."""
    pages: set[Path] = set()
    for pattern in USER_PAGE_GLOBS:
        pages.update(root.glob(pattern))
    return sorted(p for p in pages if p.is_file())


def main(argv: list[str]) -> int:
    """Check user pages under argv[1] (or repo root) and report any hits."""
    root = Path(argv[1]) if len(argv) > 1 else ROOT
    failed = False
    for page in iter_user_pages(root):
        text = page.read_text(encoding="utf-8")
        hits = check_text(text)
        if hits:
            failed = True
            rel = page.relative_to(root)
            for lineno, line in hits:
                print(f"{rel}:{lineno}: forbidden registry absence text: {line}")
    if failed:
        return 1
    print("check_install_texts: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
