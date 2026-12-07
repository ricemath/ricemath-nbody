"""Check the README factory-progress block.

Scenario: README refresh uses ordinary project tasks
(tests/features/project_progress.feature). Standard library only.
"""

import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
START = "<!-- factory-progress:start -->"
END = "<!-- factory-progress:end -->"
HEADING = "# ricemath-nbody"

BLOCK = """<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 19:03:43 UTC
Development branch: `dev-001`
Commits main..dev-001: 105
Commits to the 500 close: 395

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 105 | 3 | 1 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `NBODY-MUTANTS-4-FLOAT-JACOBI-TIMESCALES`

Last cycle close: none recorded.
<!-- factory-progress:end -->"""


def read_readme() -> str:
    """Return the text of README.md."""
    return (ROOT / "README.md").read_text(encoding="utf-8")


def test_exactly_one_marker_pair_holds_the_block() -> None:
    """Given README.md, when authored, then it holds exactly one block."""
    text = read_readme()
    assert text.count(START) == 1
    assert text.count(END) == 1
    assert BLOCK in text


def test_block_sits_after_first_heading() -> None:
    """Given README.md, the block follows the first heading."""
    text = read_readme()
    assert text.index(HEADING) < text.index(START)


def test_block_replaces_previous_block_without_extra_text() -> None:
    """Given the block is written, no stale progress text remains."""
    text = read_readme()
    assert "Updated: 2026-12-07 12:33:58 UTC" not in text
    assert text.count("Factory progress") == 1


if __name__ == "__main__":
    test_exactly_one_marker_pair_holds_the_block()
    test_block_sits_after_first_heading()
    test_block_replaces_previous_block_without_extra_text()
    print("project progress checks: ok")
