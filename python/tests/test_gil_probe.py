"""The compiled module does not turn the interpreter lock back on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def compare(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the pair of lock states is right for this Python."""
    if free_threaded:
        return not before and not after
    return before == after


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return its two values."""
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
        cwd=PROBE.parent.parent,
    )
    before, after = done.stdout.split()
    return before == "True", after == "True"


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is right."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    before, after = probe()
    assert compare(before, after, free), (before, after, free)


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then it is refused."""
    assert not compare(True, False, free_threaded=False)
    assert not compare(False, True, free_threaded=False)
    assert not compare(False, True, free_threaded=True)
    assert not compare(True, True, free_threaded=True)
    assert compare(True, True, free_threaded=False)
    assert compare(False, False, free_threaded=True)
