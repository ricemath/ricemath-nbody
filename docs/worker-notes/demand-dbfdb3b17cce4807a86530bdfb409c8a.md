Implement the MATLAB error output forms and replay the Rust fixture results through public wrappers.
Read the plan and existing binding conventions; write failing error tests before implementation.
Change only the three task files plus this required worker record.
Run focused Octave tests and the project gate, recording replay counts and timings.
Confirmed a scope blocker: public wrappers declare one output, and mex_core.c throws while discarding C status/detail; both are forbidden paths.
Wrote error tests first; focused Octave fails with 'hill_radius: function called with too many outputs'; all three MISS_HIT checks pass.
Recorded the owner scope question with two options: expand a successor task or add an error-transport prerequisite; protected implementation files remain unchanged. The full gate is running.
