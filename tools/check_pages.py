"""Check the user pages of ricemath-nbody (standard library only).

Usage: tools/check_pages.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-nbody/blob/main/"
_SPEC = (
    "Rust=README.md|Go=go/README.md|Python=python/README.md|JavaScript and TypeScript=wasm/js/README.md|C=docs/c-api.md|R (under construction)=#r"
    "|Perl=docs/perl.md|Java (under construction)=#java"
    "|Ada (under construction)=#ada|Kotlin (under construction)=#kotlin|Fortran (under construction)=#fortran|MATLAB and Octave=docs/matlab.md|C# and .NET (under construction)=#csharp"
    "|Excel=docs/excel.md|PHP (under construction)=#php|Swift (under construction)=#swift|Visual Basic (under construction)=#vb"
)
_LANGS = [x.split("=") for x in _SPEC.split("|")]
UC = "docs/pages/under-construction.md"
LANGUAGES_LINE = "**Languages:** " + " | ".join(
    f"[{n}]({B}{UC + p if p[0] == '#' else p})" for n, p in _LANGS
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
OWN = ("docs/pages/functions.md", "docs/pages/under-construction.md")
TECH = "## Technical notes"


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def crate_functions(lib_text: str) -> list[str]:
    """Public function names that src/lib.rs re-exports."""
    names = []
    for m in re.finditer(r"^pub use (\w+)::(\{[^}]*\}|\w+);", lib_text, re.MULTILINE):
        if m.group(1) in ("error", "float"):
            continue
        names += re.findall(r"\w+", m.group(2))
    return names


def plain_words(text: str) -> dict:
    """Map normalised function name -> (title, plain-words paragraph)."""
    out = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title = part.splitlines()[0].strip().strip("`")
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", part, re.DOTALL)
        out[norm(title)] = (title, m.group(0).strip() if m else None)
    return out


def not_here(text: str) -> set:
    """Names listed on Not in this language lines."""
    names = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        names |= {norm(n) for n in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    return names


def headings(text: str) -> set:
    """Normalised words of the heading lines."""
    out = set()
    for line in text.splitlines():
        if line.startswith("#"):
            for w in re.findall(r"[A-Za-z0-9_]+", line):
                out.add(norm(w[3:] if w.startswith("New") and len(w) > 3 else w))
                out.add(norm(w))
    return out


def check_functions_page(text: str, funcs: list) -> list:
    """Faults of functions.md."""
    faults = []
    pw = plain_words(text)
    for f in funcs:
        if norm(f) not in pw:
            faults.append(f"missing ### header for {f}")
        elif not pw[norm(f)][1]:
            faults.append(f"missing In plain words paragraph for {f}")
    return faults


def check_page(text: str, funcs: list, pw: dict, *, own: bool = False) -> list:
    """Faults of one user page."""
    faults = []
    body = text.split("\n" + TECH, maxsplit=1)[0]
    if LANGUAGES_LINE not in text:
        faults.append("Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("footer is missing or changed")
    if not own and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    faults.extend(f"banned text: {w}" for w in BANNED if w in body)
    if own:
        return faults
    skip, heads = not_here(text), headings(body)
    for f in funcs:
        key = norm(f)
        para = pw.get(key, (f, None))[1]
        if (para and para in body) or key in skip:
            continue
        faults.append(f"changed plain words for {f}" if key in heads else f"missing function {f}")
    return faults


def run(root: Path) -> list:
    """Faults of all user pages under root."""
    funcs = crate_functions((root / "src/lib.rs").read_text())
    fp = root / "docs/pages/functions.md"
    if not fp.exists():
        return ["docs/pages/functions.md: missing"]
    ftext = fp.read_text()
    errs = [f"docs/pages/functions.md: {x}" for x in check_functions_page(ftext, funcs)]
    pw = plain_words(ftext)
    seen = set()
    for pat in PAGES:
        for p in sorted(root.glob(pat)):
            rel = str(p.relative_to(root))
            if rel in seen or not p.is_file():
                continue
            seen.add(rel)
            text = p.read_text()
            if MARKER not in text:
                continue
            errs += [f"{rel}: {x}" for x in check_page(text, funcs, pw, own=rel in OWN)]
    return errs


def self_test() -> None:
    """Check the checker."""
    funcs = ["rafter_length", "slope"]
    good_f = "### rafter_length\n\n**In plain words:** Tells length.\n\n**Inputs:** x\n\n"
    good_f += "### slope\n\n**In plain words:** Tells slope.\n"
    pw = plain_words(good_f)
    assert check_functions_page(good_f, funcs) == []
    assert check_functions_page(good_f.replace("### slope", "### other"), funcs)
    assert check_functions_page(good_f.replace("**In plain words:** Tells slope.", ""), funcs)
    tail = f"\n{LANGUAGES_LINE}\n\n## Release notes\n\nx\n\n{FOOTER}\n\n{MARKER}\n"
    good = (
        "# P\n\n### RafterLength\n\n"
        + pw["rafterlength"][1]
        + "\n\n### Slope\n\n"
        + pw["slope"][1]
        + "\n"
        + tail
    )
    assert check_page(good, funcs, pw) == []
    assert any(
        "missing function" in x
        for x in check_page(
            good.replace("### Slope", "### Nothing").replace(pw["slope"][1], "x"), funcs, pw
        )
    )
    assert any(
        "changed plain words" in x
        for x in check_page(good.replace("Tells slope.", "Other."), funcs, pw)
    )
    assert (
        check_page(
            good.replace("### Slope", "").replace(pw["slope"][1], "")
            + "\nNot in this language: slope\n",
            funcs,
            pw,
        )
        == []
    )
    assert any("footer" in x for x in check_page(good.replace(FOOTER, ""), funcs, pw))
    assert any("Languages" in x for x in check_page(good.replace(LANGUAGES_LINE, ""), funcs, pw))
    assert any(
        "Release notes" in x
        for x in check_page(good.replace("## Release notes", "## Other"), funcs, pw)
    )
    assert any("banned" in x for x in check_page(good + "\nSee PLAN.md\n", funcs, pw))
    tech = good + "\n## Technical notes\n\nSee PLAN.md\n"
    assert check_page(tech, funcs, pw) == []
    assert check_page(good.replace("## Release notes", "## Other"), funcs, pw, own=True) == []
    print("check_pages self-test: ok")


def main() -> int:
    """Entry point."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(ROOT)
    for e in errs:
        print("check_pages:", e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
