"""Check the user pages of ricemath-nbody (standard library only).

Usage: tools/check_pages.py [--self-test]
"""

import re
import sys
from pathlib import Path

SEP = "|"
ROOT = Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-nbody/blob/main/"
_SPEC = (
    "Rust=README.md|Go=go/README.md|Python=python/README.md"
    "|JavaScript and TypeScript=wasm/js/README.md|C=docs/c-api.md|R=r/README.md|Perl=docs/perl.md"
    "|Java=java/README.md|Ada=docs/ada.md|Kotlin=kotlin/README.md|Fortran=fortran/README.md"
    "|MATLAB and Octave=docs/matlab.md"
    "|C# and .NET=csharp/README.md|Excel=docs/excel.md|PHP=php/README.md|Swift=swift/README.md"
    "|Visual Basic=vb/README.md"
    "|COBOL=cobol/README.md"
)
_LANGS = [x.split("=") for x in _SPEC.split(SEP)]
LANGUAGES_LINE = "**Languages:** " + " | ".join(
    f"[{n}]({B}{p})" for n, p in _LANGS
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
BANNED = (
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X"
    "|not yet published|names no overlap"
).split(SEP)
PAGES = (
    "README.md|python/README.md|wasm/js/README.md|go/README.md|r/README.md|fortran/README.md"
    "|java/README.md|csharp/README.md|kotlin/README.md|php/README.md|swift/README.md|vb/README.md"
    "|cobol/README.md|docs/*.md|docs/pages/*.md"
    "|docs/guide/numbers-with-an-uncertainty.md"
).split(SEP)
OWN = (
    "docs/pages/functions.md",
    "docs/pages/under-construction.md",
    "docs/guide/numbers-with-an-uncertainty.md",
)
TECH = "## Technical notes"
PREP = "<!-- package: in preparation -->"
PREP = "<!-- package: in preparation -->"
STRICT = (
    "docs/c-api.md",
    "java/README.md",
    "cobol/README.md",
    "docs/ada.md",
    "docs/perl.md",
    "docs/matlab.md",
)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def crate_functions(lib_text: str) -> list[str]:
    """Public function names that src/lib.rs re-exports."""
    # Generated forms follow their plain functions in each language.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    names = []
    for m in re.finditer(r"^pub use (\w+)::(\{[^}]*\}|\w+);", lib_text, re.MULTILINE):
        # The number module re-exports input types, not callable functions.
        if m.group(1) in ("error", "float", "number"):
            continue
        names += [name for name in re.findall(r"\w+", m.group(2)) if name not in generated]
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
    if own or PREP in text:
        return faults
    skip, heads = not_here(text), headings(body)
    for f in funcs:
        key = norm(f)
        para = pw.get(key, (f, None))[1]
        if (para and para in body) or key in skip:
            continue
        faults.append(
            f"changed plain words for {f}" if key in heads else f"missing function {f}"
        )
    return faults


def check_strict(text: str, funcs: list, pw: dict) -> list:
    """Faults of a page where each function has a section or a Not in this language name."""
    faults = []
    skip = not_here(text)
    secs = {}
    for part in re.split(
        r"^### ", text.split("\n" + TECH, maxsplit=1)[0], flags=re.MULTILINE
    )[1:]:
        m = re.search(r"\*\*In plain words:\*\*[^\n]*", part)
        secs[norm(part.splitlines()[0].strip().strip("`"))] = (
            None,
            m.group(0) if m else None,
        )
    for f in funcs:
        key = norm(f)
        if key in skip:
            continue
        if key not in secs:
            faults.append(f"no section and not on the Not in this language line: {f}")
        elif secs[key][1] != pw[key][1].split("\n")[0]:
            faults.append(f"plain words differ from functions.md for {f}")
    return faults


def run(root: Path) -> list:
    """Faults of all user pages under root."""
    fp = root / "docs/pages/functions.md"
    if not fp.exists():
        return ["docs/pages/functions.md: missing"]
    ftext = fp.read_text()
    funcs = crate_functions((root / "src/lib.rs").read_text())
    every = [t for t, _ in plain_words(ftext).values()]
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
            if rel in STRICT:
                errs += [f"{rel}: {x}" for x in check_strict(text, every, pw)]
            if MARKER not in text:
                continue
            errs += [f"{rel}: {x}" for x in check_page(text, funcs, pw, own=rel in OWN)]
    return errs


def self_test() -> None:
    """Check the checker."""
    funcs = ["rafter_length", "slope"]
    exports = "pub use number::{ExactNumber, Fraction};\n"
    exports += "pub use gravity::{energy, accelerations};"
    assert crate_functions(exports) == ["energy", "accelerations"]
    gf = "### rafter_length\n\n**In plain words:** Tells length.\n\n**Inputs:** x\n\n"
    gf += "### slope\n\n**In plain words:** Tells slope.\n"
    pw = plain_words(gf)
    assert check_functions_page(gf, funcs) == []
    assert check_functions_page(gf.replace("### slope", "### other"), funcs)
    assert check_functions_page(
        gf.replace("**In plain words:** Tells slope.", ""), funcs
    )
    tail = f"\n{LANGUAGES_LINE}\n\n## Release notes\n\nx\n\n{FOOTER}\n\n{MARKER}\n"
    p1, p2 = pw["rafterlength"][1], pw["slope"][1]
    good = f"# P\n\n### RafterLength\n\n{p1}\n\n### Slope\n\n{p2}\n{tail}"

    def faults(text: str, *, own: bool = False) -> str:
        return " ".join(check_page(text, funcs, pw, own=own))

    assert faults(good) == ""
    assert "missing function" in faults(
        good.replace("### Slope", "### No").replace(p2, "x")
    )
    assert "changed plain words" in faults(good.replace("Tells slope.", "Other."))
    assert (
        faults(
            good.replace("### Slope", "").replace(p2, "")
            + "\nNot in this language: slope"
        )
        == ""
    )
    assert "footer" in faults(good.replace(FOOTER, ""))
    assert "Languages" in faults(good.replace(LANGUAGES_LINE, ""))
    assert "Release notes" in faults(good.replace("## Release notes", "## Other"))
    assert "banned" in faults(good + "\nSee PLAN.md\n")
    prep = f"# K\n\n{PREP}\nThe K package is in preparation.\n{tail}"
    assert faults(prep) == ""
    assert "missing function" in faults(prep.replace(PREP + "\n", ""))
    assert "banned" in faults(prep + "\nSee PLAN.md\n")
    assert "footer" in faults(prep.replace(FOOTER, ""))
    prep = f"# K\n\n{PREP}\nThe K package is in preparation.\n{tail}"
    assert faults(prep) == ""
    assert "missing function" in faults(prep.replace(PREP + "\n", ""))
    assert "banned" in faults(prep + "\nSee PLAN.md\n")
    assert "footer" in faults(prep.replace(FOOTER, ""))
    assert faults(good + "\n## Technical notes\n\nSee PLAN.md\n") == ""
    assert faults(good.replace("## Release notes", "## Other"), own=True) == ""
    strict = "### a\n\n**In plain words:** One.\n\n### B\n\n**In plain words:** Two.\n"
    spw = plain_words(strict)
    assert not check_strict(strict, ["a", "b"], spw)
    assert check_strict(strict, ["a", "b", "c"], spw)
    not_in = strict + "\nNot in this language: `c`.\n"
    assert not check_strict(not_in, ["a", "b", "c"], spw)
    assert check_strict(strict.replace("Two", "Other"), ["a", "b"], spw)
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
