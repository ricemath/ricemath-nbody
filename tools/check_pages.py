#!/usr/bin/env python3
"""Check the user pages of ricemath-nbody (standard library only).

Usage: tools/check_pages.py [--self-test]
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-nbody/blob/main/"
U = "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R (under construction)", U + "r"), ("Perl", "docs/perl.md"),
    ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"), ("Excel", "docs/excel.md"),
    ("PHP (under construction)", U + "php"), ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({B}{p})" for n, p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
OWN = ("docs/pages/functions.md", "docs/pages/under-construction.md")
TECH = "## Technical notes"


def norm(name):
    name = name.replace("_", "").lower()
    return name


def crate_functions(lib_text):
    names = []
    for m in re.finditer(r"^pub use (\w+)::(\{[^}]*\}|\w+);", lib_text, re.M):
        if m.group(1) in ("error", "float"):
            continue
        names += re.findall(r"\w+", m.group(2))
    return names


def plain_words(text):
    """Map normalised function name -> (title, plain-words paragraph)."""
    out = {}
    for part in re.split(r"^### ", text, flags=re.M)[1:]:
        title = part.splitlines()[0].strip().strip("`")
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", part, re.S)
        out[norm(title)] = (title, m.group(0).strip() if m else None)
    return out


def not_here(text):
    names = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        names |= {norm(n) for n in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    return names


def headings(text):
    out = set()
    for line in text.splitlines():
        if line.startswith("#"):
            for w in re.findall(r"[A-Za-z0-9_]+", line):
                out.add(norm(w[3:] if w.startswith("New") and len(w) > 3 else w))
                out.add(norm(w))
    return out


def check_functions_page(text, funcs):
    faults = []
    pw = plain_words(text)
    for f in funcs:
        if norm(f) not in pw:
            faults.append(f"missing ### header for {f}")
        elif not pw[norm(f)][1]:
            faults.append(f"missing In plain words paragraph for {f}")
    return faults


def check_page(text, own, funcs, pw):
    faults = []
    body = text.split("\n" + TECH)[0]
    if LANGUAGES_LINE not in text:
        faults.append("Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("footer is missing or changed")
    if not own and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    for word in BANNED:
        if word in body:
            faults.append(f"banned text: {word}")
    if own:
        return faults
    skip, heads = not_here(text), headings(body)
    for f in funcs:
        key = norm(f)
        para = pw.get(key, (f, None))[1]
        if para and para in body or key in skip:
            continue
        faults.append(f"changed plain words for {f}" if key in heads
                      else f"missing function {f}")
    return faults


def run(root):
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
            errs += [f"{rel}: {x}" for x in check_page(text, rel in OWN, funcs, pw)]
    return errs


def self_test():
    funcs = ["rafter_length", "slope"]
    good_f = "### rafter_length\n\n**In plain words:** Tells length.\n\n**Inputs:** x\n\n"
    good_f += "### slope\n\n**In plain words:** Tells slope.\n"
    pw = plain_words(good_f)
    assert check_functions_page(good_f, funcs) == []
    assert check_functions_page(good_f.replace("### slope", "### other"), funcs)
    assert check_functions_page(good_f.replace("**In plain words:** Tells slope.", ""), funcs)
    tail = f"\n{LANGUAGES_LINE}\n\n## Release notes\n\nx\n\n{FOOTER}\n\n{MARKER}\n"
    good = ("# P\n\n### RafterLength\n\n" + pw["rafterlength"][1] + "\n\n### Slope\n\n"
            + pw["slope"][1] + "\n" + tail)
    assert check_page(good, False, funcs, pw) == []
    assert any("missing function" in x for x in
               check_page(good.replace("### Slope", "### Nothing").replace(pw["slope"][1], "x"),
                          False, funcs, pw))
    assert any("changed plain words" in x for x in
               check_page(good.replace("Tells slope.", "Other."), False, funcs, pw))
    assert check_page(good.replace("### Slope", "").replace(pw["slope"][1], "")
                      + "\nNot in this language: slope\n", False, funcs, pw) == []
    assert any("footer" in x for x in check_page(good.replace(FOOTER, ""), False, funcs, pw))
    assert any("Languages" in x for x in
               check_page(good.replace(LANGUAGES_LINE, ""), False, funcs, pw))
    assert any("Release notes" in x for x in
               check_page(good.replace("## Release notes", "## Other"), False, funcs, pw))
    assert any("banned" in x for x in check_page(good + "\nSee PLAN.md\n", False, funcs, pw))
    tech = good + "\n## Technical notes\n\nSee PLAN.md\n"
    assert check_page(tech, False, funcs, pw) == []
    assert check_page(good.replace("## Release notes", "## Other"), True, funcs, pw) == []
    print("check_pages self-test: ok")


def main():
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
