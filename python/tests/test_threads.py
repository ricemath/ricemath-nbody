"""Concurrent calls from threads give the serial bits, errors included.

The C library has no state, each call makes its own detail struct and its own buffers,
and ctypes releases the interpreter lock during the C call, so calls may overlap.
"""

from concurrent.futures import ThreadPoolExecutor

from test_replay import call_line, read_lines, results_path

REPEAT = 4
WORKERS = 8


def test_threads_equal_serial() -> None:
    """Every `R` line, run 4 times on 8 threads, equals the serial run bit for bit."""
    rows, _ = read_lines(results_path())
    assert rows, "no R line in the result file"
    serial = [call_line(row) for row in rows]
    jobs = [row for _ in range(REPEAT) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        parallel = list(pool.map(call_line, jobs))
    for index, got in enumerate(parallel):
        want = serial[index % len(rows)]
        assert got == want, f"{rows[index % len(rows)][1:4]}: {got} differs from serial {want}"
