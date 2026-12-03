"""The Python example prints the block of docs/python.md, which equals the C example block."""

import os
import subprocess
import sys
from pathlib import Path

import ricemath_nbody as nb

ROOT = Path(__file__).resolve().parents[2]
PYTHON_MARKER = "<!-- expected output of python/examples/example.py -->"
C_MARKER = "<!-- expected output of capi/examples/example.c -->"


def block(document: str, marker: str) -> str:
    """Return the text of the fenced `text` block that follows the marker line."""
    after = document.split(marker + "\n```text\n", 1)[1]
    return after.split("```", 1)[0]


def test_example_output_equals_documents() -> None:
    """The example output equals the Python block; that block equals the C block."""
    python_doc = (ROOT / "docs" / "python.md").read_text()
    expected = block(python_doc, PYTHON_MARKER)
    assert expected.strip()
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    assert run.stdout == expected
    assert expected == block((ROOT / "docs" / "c-api.md").read_text(), C_MARKER)


def test_api_table_names_every_export() -> None:
    """Each name of `__all__` is in the API table; the f32 name through its base row."""
    text = (ROOT / "docs" / "python.md").read_text()
    rows = {
        line.split("|")[1].strip().strip("`")
        for line in text.splitlines()
        if line.startswith("| `")
    }
    missing = [name for name in vars(nb)["__all__"] if name.removesuffix("_f32") not in rows]
    assert not missing, f"not in the API table: {missing}"
    assert "`energy_f32`" in text
