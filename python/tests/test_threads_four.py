"""Four threads give the bits of the single-thread run; the module keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import call_line, read_lines, results_path

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Every `R` line run on 4 threads has the same bits as the run in one thread."""
    rows, _ = read_lines(results_path())
    assert rows, "no R line in the result file"
    serial = [call_line(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parallel = list(pool.map(call_line, rows))
    for row, got, want in zip(rows, parallel, serial, strict=True):
        assert got == want, f"{row[1:4]}: {got} differs from serial {want}"


def test_import_keeps_gil_state() -> None:
    """When the GIL is off before the import of the package, it is still off after it."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = check() if check else None\n"
                "import pyrmathnbody\n"
                "after = check() if check else None\n"
                "assert not (before is False and after is not False), (before, after)\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
