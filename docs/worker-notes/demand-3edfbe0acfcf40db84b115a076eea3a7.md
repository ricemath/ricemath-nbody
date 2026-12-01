Will inspect PLAN.md and the existing leapfrog row before making changes.
Will apply the owner-approved eccentric binary energy convergence test and preserve the stated operation order.
Will run focused Rust tests, no-default-features tests, and tools/gate.sh; only task files and this required note will change.
Existing KDK/DKD implementations, spec status, replay tests, and reversal/edge-case tests are present; added the approved 200/400-step eccentric binary energy convergence regression.
Focused leapfrog tests pass in default and no-default-features modes (8 each, under 0.1 s execution); corrected rustfmt output after the first gate stopped on formatting, and reran the full gate.
Complete: tools/gate.sh exited 0 with GATE GREEN, including all tests in both feature modes, clippy, fixtures/specs, documentation, and the microcontroller no_std build; no implementation or fixture changes were needed.
