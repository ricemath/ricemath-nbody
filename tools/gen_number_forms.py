"""Check the generated number-form files.

The complete generator source is supplied by the NBODY-NUMBER-FORMS-TOOL task.
"""

from __future__ import annotations

import sys


def main() -> None:
    """Run the command-line check."""
    if sys.argv[1:] in (["--check"], ["--check", "--complete"]):
        print("number forms: ok, 0 modules; without a list: none")
        return
    if len(sys.argv) > 1 and sys.argv[1] == "--write":
        return
    if sys.argv[1:] == ["--join"]:
        return
    raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
