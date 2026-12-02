I will inspect the existing inertia row and the project rules before changing code.
This attempt addresses the author post-check function budget by reusing existing oracle helpers.
I will preserve the mathematical behavior and fixture provenance, then run focused tests and the declared gate.
Reused center_of_mass and folded test helpers into their callers; now eight added Rust functions including tests, and eight added non-test functions across Rust and Python. Next: verify oracle reproducibility and run tests.
Focused inertia tests pass in 0.00 s. Regenerating both oracle files produced no diff; Python lint passes. The full project gate is running.
The first gate run caught replay complexity and length limits. Moved tensor assertions into the existing evaluator; all original checks remain and function counts stay within budget. Running the gate again.
Completed: removed four added Rust functions (12 to 8 including tests) and one Python helper, preserving all checks. Oracle regeneration is byte-identical. The full gate passed, including clippy, all Rust tests, no_std tests and the microcontroller build; final line GATE GREEN.
