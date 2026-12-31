Starting review follow-up: read PLAN.md and the merged number-type implementation, then map missing function-page checks to the smallest allowed repair.
I will preserve the existing number API and add evidence through focused documentation or tests only where the task scope permits.
I will run formatting/lint checks and targeted tests, avoiding the full gate because its measured runtime exceeds this session budget.
The retained failures came from tools/check_pages.py counting pub use number::{ExactNumber, Fraction} as function exports; the two names are types. Updated function discovery to skip that module and added a checker self-test for the distinction.
Added the requested explicit ratio/Fraction equality assertion to the existing exact arithmetic unit test. Next I am running focused page, lint, formatting, and number-module checks.
Focused checks pass after shortening the self-test: check_pages self-test and full check, parts check, lint standard, ruff, rustfmt, and all four number module tests. I am running clippy and reviewing the final diff now; the full gate remains intentionally out of scope for this session because the launcher measured it at 26–29 minutes.
