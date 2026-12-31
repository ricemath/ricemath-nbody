"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists the functions that LANGUAGE has not written yet.
Each list only becomes shorter: --write changes only lists that shrink and removes empty files.
When the folder does not exist, --write creates it from the current sources.
--exports compares the header with the names in the compiled C library.
"""

import asyncio
import re
import shutil
import sys
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Read the language files, rejecting legacy lists and unknown file names."""
    if path.with_suffix(".txt").exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the version of the base; "
            "when the base has no old file, run `git rm tools/language_gaps.txt`, "
            "then run `python3 -I tools/check_language_functions.py --write`"
        )
        raise ValueError(message)
    if not path.exists():
        return set()
    if not path.is_dir():
        message = f"{path}: expected a folder of language gap files"
        raise ValueError(message)
    gaps: set[tuple[str, str]] = set()
    for file in sorted(path.iterdir()):
        language = file.stem
        if file.suffix != ".txt" or language not in LANGUAGES or not file.is_file():
            message = f"{file}: unknown language gap file; expected LANGUAGE.txt from LANGUAGES"
            raise ValueError(message)
        for line in file.read_text(encoding="utf-8").splitlines():
            if not line or line.startswith("#"):
                continue
            if not re.fullmatch(r"[A-Za-z0-9_]+", line):
                message = f"{file}: invalid function name: {line}"
                raise ValueError(message)
            gaps.add((language, line))
    return gaps


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Change only language lists that shrink; create lists only on initialization."""
    previous = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= previous
    path.mkdir(parents=True, exist_ok=True)
    head = (
        "# Functions of the C header that this language does not have yet. "
        "Write them; add no line.\n"
    )
    languages = {file.stem for file in path.iterdir()} | {x for x, _ in now}
    for language in sorted(languages):
        before = {n for x, n in previous if x == language}
        after = {n for x, n in now if x == language}
        if before == after and after:
            continue
        file = path / f"{language}.txt"
        if after:
            file.write_text(head + "".join(n + "\n" for n in sorted(after)), encoding="utf-8")
        else:
            file.unlink()


async def gap_git(git: str, root: Path, args: tuple[str, ...]) -> str:
    """Run one bounded Git operation in the temporary self-test repository."""
    process = await asyncio.create_subprocess_exec(
        git,
        "-c",
        "core.hooksPath=/dev/null",
        "-c",
        "commit.gpgsign=false",
        *args,
        cwd=root,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=5)
    assert process.returncode == 0, stderr.decode()
    return stdout.decode().strip()


def gap_merge_test(root: Path, gaps: Path, lost: set[tuple[str, str]]) -> None:
    """Prove that independent language updates merge in a temporary repository."""
    git = shutil.which("git")
    if git is None:
        print("self-test: gap merge skipped: git is absent")
        return

    def run(*args: str) -> str:
        """Run Git only in the temporary test tree, without hooks or signing."""
        return asyncio.run(gap_git(git, root, args))

    run("init", "--quiet", "--initial-branch=initial")
    run("config", "user.name", "Test")
    run("config", "user.email", "test@example.invalid")
    run("add", ".")
    run("commit", "--quiet", "-m", "Initial gaps")
    base = run("rev-parse", "HEAD")
    run("checkout", "--quiet", "-b", "go")
    write_gaps(gaps, lost - {("go", "shared")}, [])
    run("add", ".")
    run("commit", "--quiet", "-m", "Complete Go function")
    run("checkout", "--quiet", "-b", "java", base)
    write_gaps(gaps, lost - {("java", "shared")}, [])
    run("add", ".")
    run("commit", "--quiet", "-m", "Complete Java function")
    run("merge", "--quiet", "--no-edit", "go")
    assert read_gaps(gaps) == lost - {("go", "shared"), ("java", "shared")}


def gap_error_test(gaps: Path, lost: set[tuple[str, str]]) -> None:
    """Reject unknown files, malformed function names, and the obsolete shared list."""
    for filename, content in (
        ("unknown.txt", "shared\n"),
        ("go.csv", "shared\n"),
        ("go.txt", "shared: java\n"),
    ):
        invalid = gaps / filename
        invalid.write_text(content, encoding="utf-8")
        message = ""
        try:
            read_gaps(gaps)
        except ValueError as error:
            message = str(error)
        assert filename in message
        invalid.unlink()
    old = gaps.with_suffix(".txt")
    old.write_text("shared: go java\n", encoding="utf-8")
    for operation in (lambda: read_gaps(gaps), lambda: write_gaps(gaps, lost, [])):
        message = ""
        try:
            operation()
        except ValueError as error:
            message = str(error)
        assert "git rm tools/language_gaps.txt" in message
        assert "python3 -I tools/check_language_functions.py --write" in message
    old.unlink()


def gap_self_test() -> None:
    """Check separate files, monotone updates, strict errors and independent merges."""
    with TemporaryDirectory() as folder:
        root = Path(folder)
        gaps = root / "tools/language_gaps"
        lost = {("go", "shared"), ("go", "other"), ("java", "shared")}
        write_gaps(gaps, lost, [])
        assert {p.name for p in gaps.iterdir()} == {"go.txt", "java.txt"}
        assert read_gaps(gaps) == lost
        go, java = gaps / "go.txt", gaps / "java.txt"
        assert go.read_text(encoding="utf-8") == (
            "# Functions of the C header that this language does not have yet. "
            "Write them; add no line.\nother\nshared\n"
        )
        java_bytes, java_time = java.read_bytes(), java.stat().st_mtime_ns
        errors = check(lost - {("go", "shared")}, [], read_gaps(gaps))
        assert errors == ["go: shared is there: run --write"]
        write_gaps(gaps, lost - {("go", "shared")}, [])
        assert read_gaps(gaps) == lost - {("go", "shared")}
        assert java.read_bytes() == java_bytes
        assert java.stat().st_mtime_ns == java_time
        go_time = go.stat().st_mtime_ns
        write_gaps(gaps, lost | {("go", "new"), ("perl", "new")}, [])
        assert read_gaps(gaps) == lost - {("go", "shared")}
        assert go.stat().st_mtime_ns == go_time
        assert "go: new is absent" in check(lost | {("go", "new")}, [], read_gaps(gaps))
        write_gaps(gaps, {("java", "shared")}, [])
        assert not go.exists()
        write_gaps(gaps, lost, [])
        assert not go.exists()  # A removed file must not be recreated.
        write_gaps(gaps, set(), [])
        assert not list(gaps.iterdir())
        write_gaps(gaps, lost, [])
        assert not list(gaps.iterdir())  # An empty folder is still an existing list.
        go.write_text("# No remaining functions\n", encoding="utf-8")
        write_gaps(gaps, lost, [])
        assert not go.exists()
        gap_error_test(gaps, lost)
        gaps.rmdir()
        write_gaps(gaps, lost, [("go", "other", "not exposed")])
        assert read_gaps(gaps) == lost - {("go", "other")}
        write_gaps(gaps, set(), [])
        gaps.rmdir()
        write_gaps(gaps, lost, [])
        gap_merge_test(root, gaps, lost)


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    gap_self_test()
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def dynamic_names(library: str) -> set[str]:
    """Return the defined dynamic symbols of a little-endian 64-bit ELF library."""
    data = Path(library).read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit(f"{library}: not a little-endian 64-bit ELF file")
    shoff, shentsize, shnum = (
        int.from_bytes(data[o : o + n], "little") for o, n in ((0x28, 8), (0x3A, 2), (0x3C, 2))
    )
    sections = []
    for i in range(shnum):
        base = shoff + i * shentsize
        kind = int.from_bytes(data[base + 4 : base + 8], "little")
        offset, size = (int.from_bytes(data[base + o : base + o + 8], "little") for o in (24, 32))
        link = int.from_bytes(data[base + 40 : base + 44], "little")
        sections.append((kind, offset, size, link))
    found: set[str] = set()
    for kind, offset, size, link in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        _, str_offset, _, _ = sections[link]
        for at in range(offset + 24, offset + size, 24):
            name = int.from_bytes(data[at : at + 4], "little")
            defined = int.from_bytes(data[at + 6 : at + 8], "little") != 0
            end = data.index(b"\0", str_offset + name)
            text = data[str_offset + name : end].decode("ascii", errors="replace")
            if defined and text.startswith("rm_"):
                found.add(text)
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = dynamic_names(library)
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
