"""Require rustdoc sections on public functions in src/**/*.rs (stdlib only).

Run from anywhere with python3 -I tools/lint/check_fn_docs.py.
Restricted visibility, comments and string literals are not public function items.
Only headings outside fenced examples in the attached /// block satisfy the rule.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'(?P<block>/\*)|(?P<line>//[^\n]*)|'
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes))|'
    r'(?P<string>"(?:\\[\s\S]|[^"\\])*")|'
    r"(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')|"
    r'(?P<word>[A-Za-z_][A-Za-z_0-9]*)|(?P<symbol>->|[^\s])'
)
Token = tuple[str, int]


def tokenize(source: str) -> list[Token]:
    """Return code tokens and outer line docs, retaining their source offsets."""
    tokens: list[Token] = []
    offset = 0
    while match := TOKEN.search(source, offset):
        offset = match.end()
        kind = match.lastgroup
        value = match.group()
        if kind == "block":
            depth = 1
            while depth and offset < len(source):
                pair = source[offset : offset + 2]
                if pair == "/*":
                    depth += 1
                    offset += 2
                elif pair == "*/":
                    depth -= 1
                    offset += 2
                else:
                    offset += 1
        elif kind == "line":
            if value.startswith("///") and not value.startswith("////"):
                tokens.append((value, match.start()))
        elif kind in {"raw", "string", "char"}:
            tokens.append(('""', match.start()))
        else:
            tokens.append((value, match.start()))
    return tokens


def attached_docs(tokens: list[Token], index: int) -> list[str]:
    """Collect the preceding doc block, stepping over item attributes."""
    docs: list[str] = []
    index -= 1
    while index >= 0:
        value = tokens[index][0]
        if value.startswith("///"):
            docs.append(value[3:].strip())
            index -= 1
        elif value == "]":
            depth = 1
            index -= 1
            while index >= 0 and depth:
                value = tokens[index][0]
                depth += (value == "]") - (value == "[")
                index -= 1
            if index < 0 or tokens[index][0] != "#":
                break
            index -= 1
        else:
            break
    return list(reversed(docs))


def headings(docs: list[str]) -> set[str]:
    """Return level-one headings outside Markdown fences."""
    found: set[str] = set()
    fence = ""
    for line in docs:
        if line.startswith(("```", "~~~")):
            marker = line[0]
            if not fence:
                fence = marker
            elif marker == fence:
                fence = ""
        elif not fence and line.startswith("# "):
            found.add(line.rstrip("# "))
    return found


def returns_result(tokens: list[Token], index: int) -> bool:
    """Inspect the return type after the function's parameter list."""
    angle = 0
    while index < len(tokens):
        value = tokens[index][0]
        angle += (value == "<") - (value == ">")
        index += 1
        if value == "(" and angle == 0:
            break
    depth = 1
    while index < len(tokens) and depth:
        value = tokens[index][0]
        depth += (value == "(") - (value == ")")
        index += 1
    if index >= len(tokens) or tokens[index][0] != "->":
        return False
    for value, _ in tokens[index + 1 :]:
        if value in {"{", ";", "where"}:
            break
        if value == "Result":
            return True
    return False


def check_source(path: str, source: str) -> list[str]:
    """Return file:line diagnostics for public functions missing required sections."""
    faults: list[str] = []
    tokens = tokenize(source)
    for index, (value, offset) in enumerate(tokens):
        if value != "pub":
            continue
        following = index + 1
        while following < len(tokens) and tokens[following][0] in {
            "const", "async", "unsafe", "extern", '""',
        }:
            following += 1
        if following >= len(tokens) or tokens[following][0] != "fn":
            continue
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(tokens, following + 2):
            required.append("# Errors")
        present = headings(attached_docs(tokens, index))
        missing = [section for section in required if section not in present]
        if missing:
            line = source.count("\n", 0, offset) + 1
            faults.append(f"{path}:{line}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check every crate source and return a failing status for missing sections."""
    faults: list[str] = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit documentation from their plain functions.
        if path.parent == ROOT / "src/generated":
            continue
        relative = path.relative_to(ROOT).as_posix()
        faults.extend(check_source(relative, path.read_text(encoding="utf-8")))
    if faults:
        print("\n".join(faults))
        return 1
    print("public function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
