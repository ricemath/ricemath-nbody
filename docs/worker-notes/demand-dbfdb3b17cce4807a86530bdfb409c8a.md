Implement the MATLAB error output forms and replay the Rust fixture results through public wrappers.
Read the plan and existing binding conventions; write failing error tests before implementation.
Change only the three task files plus this required worker record.
Run focused Octave tests and the project gate, recording replay counts and timings.
Confirmed a scope blocker: public wrappers declare one output, and mex_core.c throws while discarding C status/detail; both are forbidden paths.
Wrote error tests first; focused Octave fails with 'hill_radius: function called with too many outputs'; all three MISS_HIT checks pass.
Recorded the owner scope question with two options: expand a successor task or add an error-transport prerequisite; protected implementation files remain unchanged. The full gate is running.
- 2026-12-04T18:30:59Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-dbfdb3b17cce4807a86530bdfb409c8a.md, matlab/tests/test_errors.m.
The full gate passed prerequisite checks, formatting, clippy and initial lints; it is still building cargo tests. No protected file changes were made while waiting for the owner scope decision.
Stopping for the required owner scope decision in NEEDS_OWNER.json. Error regression tests reproduce the public wrapper blocker; implementation and replay are not written, and GATE GREEN has not been reached.
