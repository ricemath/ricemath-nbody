"""Run and verify the Python blocks in the worked examples page."""

import contextlib
import io
import re
import runpy
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
PAGE = DOCS / "pages" / "examples.md"
HEADING = re.compile(r"(?m)^## (.+)$")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def run_code(code: str, tmp_path: Path) -> str:
    """Run one page example in its own file and return its printed text."""
    script = tmp_path / "worked_example.py"
    script.write_text(code, encoding="utf-8")
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script))
    return output.getvalue()


def test_python_blocks_match_worked_examples_page(tmp_path: Path) -> None:
    """Run every example's Python block and compare it with the documented result."""
    if not DOCS.exists():
        print("docs/ is absent; skipping worked examples page check")
        return
    assert PAGE.is_file(), f"worked examples page is absent: {PAGE}"
    text = PAGE.read_text(encoding="utf-8")
    headings = list(HEADING.finditer(text))
    assert headings, "worked examples page has no examples"

    for index, heading in enumerate(headings):
        end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
        section = text[heading.end() : end]
        blocks = FENCE.findall(section)
        kinds = [kind for kind, _ in blocks]
        label = heading.group(1)
        assert "rust" not in kinds or "python" in kinds, (
            f"{label}: Rust example has no Python block"
        )
        python_blocks = [code for kind, code in blocks if kind == "python"]
        assert python_blocks, f"{label}: example has no Python block"
        results = [code for kind, code in blocks if kind == "text"]
        assert results, f"{label}: example has no result block"
        for code in python_blocks:
            try:
                actual = run_code(code, tmp_path)
            except (
                ArithmeticError,
                AssertionError,
                ImportError,
                LookupError,
                NameError,
                OSError,
                RuntimeError,
                SyntaxError,
                TypeError,
                ValueError,
            ) as error:
                pytest.fail(f"{label}: Python block failed: {error}", pytrace=False)
            assert actual == results[0], f"{label}: printed text differs from the result block"
