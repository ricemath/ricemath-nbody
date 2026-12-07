"""Stdlib-only check for the README factory-progress block.

Scenario: README refresh uses ordinary project tasks
(tests/features/project_progress.feature). Run with: python3 -I tests/test_bdd_project_progress.py
"""

import pathlib
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
START = "<!-- factory-progress:start -->"
END = "<!-- factory-progress:end -->"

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


class ProgressBlockTest(unittest.TestCase):
    def setUp(self):
        self.readme = (ROOT / "README.md").read_text(encoding="utf-8")

    def test_exactly_one_marker_pair_holds_the_block(self):
        # Given README.md, when the task is authored, then it holds exactly one block.
        self.assertEqual(self.readme.count(START), 1)
        self.assertEqual(self.readme.count(END), 1)
        self.assertIn(BLOCK, self.readme)

    def test_block_sits_after_first_heading(self):
        # Given README.md, the block follows the first heading.
        first_heading = self.readme.index("# ricemath-nbody")
        self.assertGreater(self.readme.index(START), first_heading)

    def test_only_readme_changes(self):
        # Given the reviewed diff, only README.md (and this task's own files) change.
        out = subprocess.run(
            ["git", "-C", str(ROOT), "diff", "--name-only", "HEAD"],
            capture_output=True, text=True, check=True,
        ).stdout.split()
        allowed = {
            "README.md",
            "tests/test_bdd_project_progress.py",
            "tests/features/project_progress.feature",
            "docs/worker-notes/demand-46e9344c3ffc4745ad7b30ec7a5291ca.md",
        }
        self.assertTrue(set(out) <= allowed, out)


if __name__ == "__main__":
    unittest.main()
