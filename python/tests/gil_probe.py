"""Print the state of the interpreter lock before and after the import of the package.

Run it in a fresh process: `python gil_probe.py`. It prints two words, `before` and `after`,
each `True` or `False`. A Python with a lock gives the same value twice; a free-threaded
Python gives `False` twice, because the compiled module says `gil_used = false`.
"""

import importlib
import sys


def lock_on() -> bool:
    """Return True when the interpreter lock is on (always True before Python 3.13)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Read the lock state, import the package, read it again."""
    before = lock_on()
    importlib.import_module("pyrmathnbody")

    print(before, lock_on())


if __name__ == "__main__":
    main()
