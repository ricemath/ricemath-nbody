"""Check python/README.md, the PyPI page: sections, examples, links and banned text."""

import ast
import contextlib
import io
import json
import re
import runpy
import tomllib
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parent.parent
ROOT = PYTHON_DIR.parent
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
BLOCKS = FENCE.findall(README)
STUB = (PYTHON_DIR / "pyrmathnbody" / "__init__.pyi").read_text(encoding="utf-8")


def run_code(code: str, tmp_path: Path) -> str:
    """Run one example in its own file and return what it prints."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    return out.getvalue()


def test_every_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Run each python block and compare its output with the text block after it."""
    kinds = [kind for kind, _ in BLOCKS]
    examples = [i for i, kind in enumerate(kinds) if kind == "python" and "nb." in BLOCKS[i][1]]
    assert len(examples) >= 40
    for i in examples:
        assert kinds[i + 1] == "text"
        assert run_code(BLOCKS[i][1], tmp_path) == BLOCKS[i + 1][1]


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Check the readme key, the description, the keywords, the classifiers and the URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert isinstance(project["readme"], str)
    assert len(project["description"]) <= 120
    assert len(project["keywords"]) >= 5
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    base = "https://github.com/ricemath/ricemath-nbody"
    urls = project["urls"]
    assert urls["Homepage"] == base
    assert urls["Repository"] == base
    assert urls["Issues"] == f"{base}/issues"
    assert urls["Changelog"] == f"{base}/blob/main/CHANGELOG.md"
    assert urls["Documentation"].startswith(f"{base}/blob/main/docs/")


def test_every_link_is_absolute_or_in_page() -> None:
    """Check that every link target is an https link or a link to a heading of the page."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    prefixes = ("https://github.com/ricemath/ricemath-nbody/", "#")
    assert all(t.startswith(prefixes) or t == "https://justanyone.com" for t in targets)
    headings = set(re.findall(r"^#+ `?([\w ]+?)`?$", README, re.MULTILINE))
    for t in targets:
        if t.startswith("#"):
            assert t[1:] in headings


def test_first_line_and_sections() -> None:
    """Check the first line, the section order and the install command."""
    assert README.splitlines()[0] == "# pyrmathnbody"
    assert README.splitlines()[2].startswith("**Languages:**")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    assert headings == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
        "Numbers with an uncertainty",
    ]
    assert "pip install pyrmathnbody" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_public_function_has_a_full_section() -> None:
    """Compare the page with the stubs: each function has its parts and its _f32 form."""
    names = [n.name for n in ast.parse(STUB).body if isinstance(n, ast.FunctionDef)]
    plain = [n for n in names if not n.endswith("_f32")]
    assert len(plain) >= 40
    for name in plain:
        assert f"{name}_f32" in names
        start = README.index(f"\n### `{name}`\n")
        end = README.find("\n### `", start + 1)
        body = README[start : end if end > 0 else len(README)]
        for part in (
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "| Name | Type | Unit |",
            "**Result:**",
            "**Errors:**",
            f"`{name}_f32`",
            "**Example:**",
            "**Method:**",
        ):
            assert part in body, (name, part)
        assert f"- **Call:** `{name}(" in body
        assert f"](#{name})" in README


def test_largest_error_is_the_value_of_the_validation_report() -> None:
    """Check that the largest error of the page is the largest worst value of the report."""
    rows = json.loads((ROOT / "docs" / "validation-report.json").read_text(encoding="utf-8"))
    top = max(rows, key=lambda r: float(r["worst"]))
    assert f"`{top['worst']}`, for `{top['function']}` at {top['type']}" in README


def test_no_repository_work_text() -> None:
    """Check that no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert banned not in README
    assert "justanyone.com" in README
    assert "MIT licence" in README
