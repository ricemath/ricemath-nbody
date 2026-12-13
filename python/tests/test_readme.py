"""Check the PyPI page, its function reference, and every printed example."""

import ast
import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON_DIR = Path(__file__).resolve().parent.parent
ROOT = PYTHON_DIR.parent
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```([\w-]+)\n(.*?)```", re.DOTALL)
BLOCKS = FENCE.findall(README)
EXAMPLES = [(i, code) for i, (kind, code) in enumerate(BLOCKS) if kind == "python"]
STUB = ast.parse((PYTHON_DIR / "pyrmathnbody/__init__.pyi").read_text(encoding="utf-8"))
FUNCTIONS = [node for node in STUB.body if isinstance(node, ast.FunctionDef)]


@pytest.mark.parametrize(("index", "code"), EXAMPLES)
def test_example_runs_and_prints_the_documented_output(
    index: int,
    code: str,
    tmp_path: Path,
) -> None:
    """Given each Python example, when run alone, then it prints the next block."""
    assert BLOCKS[index + 1][0] == "text", "each program needs a printed result"
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue() == BLOCKS[index + 1][1]


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given package metadata, when read, then it describes Python and links support."""
    project = tomllib.loads((PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    base = "https://github.com/ricemath/ricemath-nbody"
    assert (
        project["urls"]
        | {
            "Homepage": base,
            "Documentation": base + "/blob/main/docs/python.md",
            "Repository": base,
            "Issues": base + "/issues",
            "Changelog": base + "/blob/main/CHANGELOG.md",
        }
        == project["urls"]
    )
    assert {"gravity", "astronomy", "simulation"} <= set(project["keywords"])
    for version in ("3.11", "3.12", "3.13", "3.14"):
        assert f"Programming Language :: Python :: {version}" in project["classifiers"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])


def test_every_link_is_absolute() -> None:
    """Given page links, when parsed, then each is absolute or a valid local anchor."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    anchors = {
        re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-")
        for title in re.findall(r"^#+ (.+)$", README, re.MULTILINE)
    }
    for target in targets:
        assert target.startswith("https://") or (
            target.startswith("#") and target[1:] in anchors
        ), target


def test_first_line_and_sections() -> None:
    """Given the page start, when read, then install and two complete programs come first."""
    assert README.splitlines()[0] == "# pyrmathnbody"
    assert re.findall(r"^## (.*)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathnbody" in README
    quick_start = README.split("## Quick start\n")[1].split("## Functions\n")[0]
    assert quick_start.count("```python\n") == 2
    assert "except nb.InvalidInputError" in quick_start
    description = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    description = description.split("## In plain words\n\n")[1].split("\n\n")[0]
    assert description in README.split("## Install")[0]


def test_each_function_has_a_complete_reference() -> None:
    """Given the public stubs, when compared, then every family has a full section."""
    shared = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    sections = dict(
        re.findall(r"^### `?(\w+)`?\n(.*?)(?=^##|\Z)", README, re.MULTILINE | re.DOTALL)
    )
    families = {node.name for node in FUNCTIONS if not node.name.endswith("_f32")}
    assert set(sections) == families
    for node in FUNCTIONS:
        name = node.name.removesuffix("_f32")
        section = sections[name]
        signature = next(
            code for kind, code in FENCE.findall(section) if kind == "python-signature"
        )
        documented = ast.parse(signature)
        actual = next(item for item in documented.body if item.name == node.name)
        assert ast.dump(actual.args) == ast.dump(node.args), node.name
        assert ast.dump(actual.returns) == ast.dump(node.returns), node.name
        if node.name != name:
            continue
        if f"### {name}\n" in shared:
            plain = re.search(
                r"\*\*In plain words:\*\*[^\n]+",
                shared.split(f"### {name}\n", 1)[1],
            )[0]
            assert plain in section
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in section, (name, label)
        assert "| Name | Type | Unit | Meaning | Limits |" in section
        for arg in node.args.args:
            assert f"| `{arg.arg}` |" in section, (name, arg.arg)
        assert "```python\n" in section
        assert f"](#{name})" in README.split("## Errors\n")[0]


def test_page_contract_and_no_repository_work_text() -> None:
    """Given the user page, when checked, then shared text, releases and footer pass."""
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    shared = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    names = checker["crate_functions"]((ROOT / "src/lib.rs").read_text(encoding="utf-8"))
    assert checker["check_page"](README, names, checker["plain_words"](shared)) == []
    assert README.rstrip().endswith(checker["FOOTER"] + "\n\n" + checker["MARKER"])
    assert "0.1.1 (2026-12-11)" in README
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert banned not in README
