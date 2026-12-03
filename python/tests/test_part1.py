"""Given/When/Then checks for the first ctypes package boundary."""

import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_nbody as nb
from ricemath_nbody._native import load

ROOT = Path(__file__).resolve().parents[2]


def test_given_library_when_imported_then_version_matches_crate() -> None:
    """The loaded C library reports the core package version."""
    manifest = (ROOT / "Cargo.toml").read_text()
    assert f'version = "{nb.__version__}"' in manifest


def test_given_missing_override_when_imported_then_names_both_paths() -> None:
    """An explicit missing library fails without hiding the attempted paths."""
    missing = str(ROOT / "target" / "missing-nbody-library")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_nbody"],
        env={**os.environ, "RICEMATH_NBODY_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
    assert missing in run.stderr
    assert str(ROOT / "target" / "release") in run.stderr


def test_given_no_override_when_loaded_then_repository(monkeypatch: pytest.MonkeyPatch) -> None:
    """The default path loads the built repository library."""
    monkeypatch.delenv("RICEMATH_NBODY_LIB", raising=False)
    assert load().rm_nbody_version().decode() == nb.__version__
