"""Check or write the register of sources and methods (standard library only).

Usage: python3 -I tools/bibliography.py (--check | --write) [--root DIR]

The register is docs/bibliography/works.toml and docs/bibliography/functions.toml, the method
sections are docs/methods/<module>.md, and the gap list is docs/missing-citations.txt (the names
at the start are in docs/bibliography/first-gaps.txt). See docs/bibliography/README.md.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

DEFAULT_ROOT = Path(__file__).resolve().parent.parent
FILES = [
    "batch/kernel",
    "composition",
    "encounter",
    "gravity",
    "gravity_tiled",
    "hybrid",
    "invariants",
    "jacobi",
    "leapfrog",
    "stages",
    "timescales",
    "tree",
    "uncertain",
    "units",
    "vector",
]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB_TYPE = {"paper": "article", "book": "book", "standard": "techreport", "report": "techreport"}
README_MARK = "**Sources:**"
HEAD = "# References"


def module_of(path: str) -> str:
    """Return the method file name of a source file such as batch/kernel."""
    return path.rsplit("/", maxsplit=1)[-1]


def public_functions(root: Path) -> dict[str, tuple[str, int]]:
    """Return qualified name -> (source file, line index) of each public function."""
    found: dict[str, tuple[str, int]] = {}
    for stem in FILES:
        rel = f"src/{stem}.rs"
        lines = (root / rel).read_text(encoding="utf-8").splitlines()
        owner = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                m = re.match(r"impl(?:<.*?>)?\s+(\w+)", line)
                owner = None if " for " in line or not m else m.group(1)
            elif line == "}":
                owner = None
            m = re.match(r"^(\s*)pub (?:const )?fn (\w+)", line)
            if m and (owner is None) == (m.group(1) == ""):
                found[f"{owner}::{m.group(2)}" if owner else m.group(2)] = (rel, i)
    return found


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^a-z0-9_\- ]", "", heading.lower()).replace(" ", "-")


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Return works, functions, gaps (name -> reason) and first gaps."""
    reg = root / "docs/bibliography"
    works = tomllib.loads((reg / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((reg / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    path = root / "docs/missing-citations.txt"
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {x.strip() for x in (reg / "first-gaps.txt").read_text(encoding="utf-8").splitlines()}
    return works, funcs, gaps, first - {""}


def headings(root: Path, method: str) -> set[str] | None:
    """Return the anchors of the method file named in a method value, or None."""
    path = root / method.split("#", maxsplit=1)[0]
    if not path.is_file():
        return None
    text = path.read_text("utf-8")
    return {slug(m.group(1)) for m in re.finditer(r"^#+ (.+)$", text, re.MULTILINE)}


def is_complete(entry: dict, funcs: dict) -> bool:
    """Apply the completeness rule of the register."""
    kind = entry.get("kind")
    if kind == "same-as":
        other = funcs.get(entry.get("of", ""))
        return bool(other) and other is not entry and is_complete(other, funcs)
    if kind in ("definition", "derived"):
        return True
    return any(
        r.get("locator", "missing") != "missing" and r.get("read") in ("direct", "via")
        for r in entry.get("refs", [])
    )


def spec_faults(root: Path, works: dict, funcs: dict) -> list[str]:
    """Return faults of spec citations that say more than the register."""
    top = {}
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            top[ref["work"]] = max(top.get(ref["work"], 0), READS.get(ref.get("read"), 0))
    faults = []
    for spec in sorted((root / "spec").glob("*.yaml")):
        work = None
        for line in spec.read_text(encoding="utf-8").splitlines():
            if line.startswith("  - source:"):
                work = None
            m = re.match(r"\s+work:\s*(\S+)", line)
            if m:
                work = m.group(1)
                if work not in works:
                    faults.append(f"{spec.name}: work {work} is not in works.toml")
            m = re.match(r"\s+read:\s*(\w+)", line)
            if m and work in works and READS.get(m.group(1), 0) > top.get(work, 0):
                faults.append(
                    f"{spec.name}: read {m.group(1)} for {work} says more than the register"
                )
    return faults


def entry_faults(root: Path, name: str, entry: dict, works: dict, funcs: dict) -> list[str]:
    """Return the faults of one entry of functions.toml."""
    kind = entry.get("kind")
    faults = [] if kind in KINDS else [f"{name}: kind must be one of {sorted(KINDS)}"]
    if kind == "same-as":
        if entry.get("of") not in funcs:
            faults.append(f"{name}: same-as needs `of` = a plain function that has an entry")
        return faults
    method = entry.get("method", "")
    anchors = headings(root, method) if "#" in method else None
    file, _, heading = method.partition("#")
    if anchors is None:
        faults.append(f"{name}: method must be docs/methods/<module>.md#<heading> of a file")
    elif heading not in anchors:
        faults.append(f"{name}: heading {heading} is missing in {file}")
    for ref in entry.get("refs", []):
        faults += ref_faults(name, ref, works)
    return faults


def ref_faults(name: str, ref: dict, works: dict) -> list[str]:
    """Return the faults of one ref."""
    work, read = ref.get("work"), ref.get("read")
    checks = [
        (work not in works, f"ref names no work; add [{work}] to works.toml"),
        (read not in READS, "read must be direct, via or none"),
        (ref.get("role") not in ROLES, f"role must be one of {sorted(ROLES)}"),
        (
            read == "via" and ref.get("via") not in works,
            "read via needs `via` = the key of the work that was read",
        ),
        (
            read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"),
            f"a {read} ref needs a locator; write it or set read none",
        ),
    ]
    return [f"{name}: {text}" for bad, text in checks if bad]


def gap_faults(public: dict, funcs: dict, gaps: dict, first: set) -> list[str]:
    """Return the faults of the gap list."""
    faults = []
    for name in gaps:
        checks = [
            (name not in public, "gap name does not exist in src/; remove the line"),
            (name not in first, "gap name is not in first-gaps.txt; the list only gets shorter"),
            (
                name in funcs and is_complete(funcs[name], funcs),
                "function is complete; remove it from missing-citations.txt",
            ),
        ]
        faults += [f"{name}: {text}" for bad, text in checks if bad]
    for name, entry in funcs.items():
        if name in public and name not in gaps and not is_complete(entry, funcs):
            faults.append(f"{name}: not complete; add it to missing-citations.txt with a reason")
    return faults


def check_data(root: Path) -> list[str]:
    """Return the faults of the register, each with the name and what to write."""
    works, funcs, gaps, first = load(root)
    public = public_functions(root)
    faults = [
        f"{name}: public function has no entry; add it to functions.toml or the gap list"
        for name in sorted(public)
        if name not in funcs and name not in gaps
    ]
    for name, entry in funcs.items():
        if name.endswith("::*"):
            continue
        if name not in public:
            faults.append(f"{name}: name does not exist in src/; remove the entry")
        faults += entry_faults(root, name, entry, works, funcs)
    faults += gap_faults(public, funcs, gaps, first)
    return faults + spec_faults(root, works, funcs)


def author_text(work: dict) -> str:
    """Return a short author text."""
    names = work.get("authors", [])
    return names[0] + (
        " and others" if len(names) > 2 else f" and {names[1]}" if len(names) == 2 else ""
    )


def best_read(refs: list) -> str:
    """Return the strongest read state of refs in plain words."""
    state = max((READS.get(r.get("read"), 0) for r in refs), default=0)
    return {2: "read directly", 1: "taken from another work that was read", 0: "not read"}[state]


def reference_lines(name: str, entry: dict, works: dict, gaps: dict, indent: str) -> list[str]:
    """Return the rustdoc lines of the References section of one function."""
    out = [f"{indent}///", f"{indent}/// {HEAD}", f"{indent}///"]
    if entry["kind"] == "same-as":
        out.append(f"{indent}/// Same as `{entry['of']}`; see its sources.")
        return out
    out.append(f"{indent}/// Kind: {entry['kind']}. Method: `{entry['method']}`")
    for ref in entry.get("refs", []):
        work = works[ref["work"]]
        out.append(
            f"{indent}/// - {author_text(work)} ({work['year']}), {work['title']}: "
            f"locator {ref.get('locator', 'missing')}; read: {ref.get('read')}; "
            f"role: {ref.get('role')}."
        )
    if not entry.get("refs"):
        out.append(
            f"{indent}/// - No outside source is named; the method file holds the derivation."
        )
    if name in gaps:
        out.append(f"{indent}/// - Open gap: {gaps[name]}")
    return out


def rewrite_source(text: str, edits: dict[int, list[str]]) -> str:
    """Put the References section at the end of the doc block above each function line."""
    lines = text.splitlines()
    for idx in sorted(edits, reverse=True):
        end = idx
        while end > 0 and lines[end - 1].lstrip().startswith("#["):
            end -= 1
        start = end
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        block = lines[start:end]
        for k, line in enumerate(block):
            if line.strip() == f"/// {HEAD}":
                block = block[: k - 1] if k and block[k - 1].strip() == "///" else block[:k]
                break
        lines[start:end] = block + edits[idx]
    return "\n".join(lines) + "\n"


def sources_line(name: str, entry: dict, works: dict, gaps: dict) -> str:
    """Return the Sources line of a function on the functions page."""
    if entry["kind"] == "same-as":
        return f"**Sources:** Same as `{entry['of']}`; see that function."
    parts = [
        f"{author_text(works[r['work']])} ({works[r['work']]['year']}), {r['role']}, "
        f"{best_read([r])}"
        for r in entry.get("refs", [])
    ]
    text = (
        "; ".join(parts)
        if parts
        else "no outside source; the method is a definition or is derived in the method notes"
    )
    tail = f" Open gap: {gaps[name]}." if name in gaps else ""
    return f"**Sources:** {text}.{tail} Method notes: {entry['method']}."


def bib_text(works: dict) -> str:
    """Return works.bib."""
    out = []
    for key in sorted(works):
        w = works[key]
        out.append(f"@{BIB_TYPE.get(w['kind'], 'misc')}{{{key},")
        out.append(f"  author = {{{' and '.join(w['authors'])}}},")
        out.append(f"  title = {{{w['title']}}},")
        out.append(f"  year = {{{w['year']}}},")
        for field, bib in (
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if field in w:
                out.append(f"  {bib} = {{{w[field]}}},")
        out.append("}\n")
    return "\n".join(out)


def page_text(works: dict, funcs: dict, gaps: dict) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Sources and methods",
        "",
        "Each work below is named by at least one function.",
        "The read state tells you whether the project read the work.",
        "A work that nobody read shows where an idea comes from. It does not prove a number.",
        "The formula of a work is published in that work.",
        "This library does not copy its text, tables or figures.",
        "",
    ]
    for key in sorted(works):
        w = works[key]
        users = sorted(n for n, e in funcs.items() for r in e.get("refs", []) if r["work"] == key)
        refs = [r for e in funcs.values() for r in e.get("refs", []) if r["work"] == key]
        place = ", ".join(str(w[k]) for k in ("container", "volume", "pages") if k in w)
        out += [f"## {w['title']} ({author_text(w)}, {w['year']})", ""]
        out.append(f"Key `{key}`; kind: {w['kind']}; authors: {'; '.join(w['authors'])}.")
        if place:
            out.append(f"Published in {place}.")
        if "doi" in w:
            out.append(f"DOI: {w['doi']}.")
        out.append(f"Publication data checked: {w.get('checked', 'no')}.")
        out.append(f"Read state: {best_read(refs)}.")
        out.append("Functions that use it: " + (", ".join(f"`{n}`" for n in users) or "none") + ".")
        out.append("")
    out += ["## Functions with an open gap", ""]
    out += [f"- `{n}`: {r}" for n, r in sorted(gaps.items())] or ["None."]
    return "\n".join(out) + "\n"


def counts(public: dict, funcs: dict, gaps: dict) -> tuple[int, int]:
    """Return the number of public functions and of complete ones."""
    done = sum(1 for n in public if n in funcs and n not in gaps and is_complete(funcs[n], funcs))
    return len(public), done


def page_with_sources(root: Path, public: dict, works: dict, funcs: dict, gaps: dict) -> str:
    """Return docs/pages/functions.md with a Sources line in each function section."""
    text = (root / "docs/pages/functions.md").read_text("utf-8")
    for name, entry in funcs.items():
        if name not in public or "::" in name:
            continue
        pattern = rf"^### {re.escape(name)}\n.*?(?=^### |^## |\Z)"
        m = re.search(pattern, text, re.MULTILINE | re.DOTALL)
        if m:
            old = r"^\*\*Sources:\*\*[^\n]*\n\n?"
            body = re.sub(old, "", m.group(0), flags=re.MULTILINE).rstrip("\n")
            line = sources_line(name, entry, works, gaps)
            text = text.replace(m.group(0), body + "\n\n" + line + "\n\n")
    return text


def build(root: Path) -> dict[str, str]:
    """Return the text of every written file."""
    works, funcs, gaps, _ = load(root)
    public = public_functions(root)
    out = {
        "docs/bibliography/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(works, funcs, gaps),
    }
    edits: dict[str, dict[int, list[str]]] = {}
    for name, entry in funcs.items():
        if name in public:
            rel, idx = public[name]
            indent = re.match(r"\s*", (root / rel).read_text("utf-8").splitlines()[idx]).group()
            edits.setdefault(rel, {})[idx] = reference_lines(name, entry, works, gaps, indent)
    for rel, found in edits.items():
        out[rel] = rewrite_source((root / rel).read_text("utf-8"), found)
    if (root / "docs/pages/functions.md").exists():
        out["docs/pages/functions.md"] = page_with_sources(root, public, works, funcs, gaps)
    readme = root / "README.md"
    if readme.exists():
        total, done = counts(public, funcs, gaps)
        line = (
            f"{README_MARK} {done} of {total} functions in the checked part of the library are "
            "complete (a read source, a definition or a full derivation); "
            f"{len(gaps)} are open. See [Sources and methods](docs/pages/bibliography.md)."
        )
        lines = readme.read_text("utf-8").split("\n")
        for i, old in enumerate(lines):
            if old.startswith(README_MARK):
                lines[i] = line
                out["README.md"] = "\n".join(lines)
    return out


def check(root: Path) -> list[str]:
    """Return the faults of the data and of the written files."""
    faults = check_data(root)
    if faults:
        return faults
    for rel, text in build(root).items():
        path = root / rel
        if not path.exists() or path.read_text("utf-8") != text:
            faults.append(
                f"{rel}: differs from what --write gives; "
                "run python3 -I tools/bibliography.py --write"
            )
    text = (root / "README.md").read_text("utf-8") if (root / "README.md").exists() else ""
    if (root / "README.md").exists() and README_MARK not in text:
        faults.append("README.md: add one line that starts with **Sources:**")
    return faults


def main(argv: list[str]) -> int:
    """Run the command line."""
    root = DEFAULT_ROOT
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        faults = check_data(root)
        if not faults:
            for rel, text in build(root).items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text, encoding="utf-8")
    elif "--check" in argv:
        faults = check(root)
    else:
        print(__doc__)
        return 2
    for fault in faults:
        print(f"bibliography: {fault}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
