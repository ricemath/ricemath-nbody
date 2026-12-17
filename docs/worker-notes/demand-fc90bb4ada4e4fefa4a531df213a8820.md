Plan: confirm the dev-001 merge is resolved (no markers, 33 ahead / 0 behind), then find why the gate is "red".
The reported failure is "gate timed out", not a failed check. Run the full gate to see if any step fails.
- no conflict markers in the tree; starting tools/gate.sh in the background.
