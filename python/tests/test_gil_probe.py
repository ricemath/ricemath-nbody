"""The compiled module does not turn the interpreter lock back on."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair of lock states is right for this Python."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return its two values."""
    done = subprocess.run(
        [sys.executable, "tests/gil_probe.py"],
        cwd=PYTHON,
        env=os.environ | {"PYTHONPATH": str(PYTHON)},
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    )
    before, after = done.stdout.split()
    return before == "True", after == "True"


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is right."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(probe(), free_threaded=free), free


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then it is refused."""
    assert not compare((True, False), free_threaded=False)
    assert not compare((False, True), free_threaded=False)
    assert not compare((False, True), free_threaded=True)
    assert not compare((True, True), free_threaded=True)
    assert compare((True, True), free_threaded=False)
    assert compare((False, False), free_threaded=True)
