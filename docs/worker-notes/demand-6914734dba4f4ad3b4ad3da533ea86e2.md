Read project rules, public exports, specifications and validation report before writing.
Rewrite README with task links, a complete function index and a tested public API example.
Set package search metadata and add repository metadata within the assigned scope.
Run focused Rust documentation tests and the declared gate; preserve fixtures and library code.
Confirmed 19 root functions; CodeGraph index is empty, so inspected local source and specs. Next: add documentation regression tests before rewriting README.
Added the example test and observed the README synchronization test fail on the original examples. Rewrote README, shortened package description, and added search metadata; next run formatting, focused tests and gate.
Focused tests passed; gate found Clippy assert_is_empty in the synchronization test. Replaced the assertion as requested by the lint; rerunning the full gate.
Full standard-feature tests, doctests, Clippy and validation-report comparison passed. Gate is completing no_std tests and rustdoc; new documentation tests run in under one second.
Completed: tools/gate.sh ended GATE GREEN, including standard/no_std tests, doctests, rustdoc and microcontroller build. Metadata constraints and all 19 root function entries checked; guide links remain explicitly planned. No library, fixture, dependency or publication changes.
