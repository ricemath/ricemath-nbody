Trim the existing Go Jacobi port to the requested 400-line budget.
Preserve operation order, input errors, and generated fixture replays.
Reuse existing Go helpers and table-driven tests; change only task files and this required note.
Run focused race tests and the declared project gate before handoff.
Existing files total 698 lines; checked shared replay helpers. Consolidating specialized replay validation and retaining fixture/error coverage within 400 lines.
Reused replayRows for Kepler and shared ordered validators/transform plumbing. Generated Wisdom-Holman rows remain; focused tests next.
Focused race replays passed before further consolidation. All specialized replays now use replayRows; checking tighter shared X bounds next.
All generated O/X replays pass through shared replayRows. Replaced duplicate error mutations with a table; final budget and gate checks next.
Reused the shared table loader as well; Go files now fit the budget with room for the required notes. Gate is running; no fixture or dependency changes.
Gate reached Go lint, then staticcheck could not write its default cache outside the checkout. Rerunning with process-local cache paths under /tmp.
Final focused race tests pass: 488 transform rows, 487 Kepler rows, and 70 Wisdom-Holman systems. Gate retry is progressing through existing Rust/C checks.
Gate found one prealloc lint in the compact Kepler adapter; allocated its known fixture-row capacity. Rerunning the complete gate.
Complete: Go files reduced from 698 to 384 lines; all 1045 generated fixture rows pass, focused race tests pass, and tools/gate.sh exits 0 with GATE GREEN. Optional property ports omitted to meet the budget; listed in handoff.
