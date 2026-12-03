Continue the retained WebAssembly gate implementation within its named paths.
Reproduce the reported gate failure, then repair the smallest verified cause.
Validate native fixture output, Node type checking and replay, and negative probes.
Run the declared full gate and record counts, timing, and remaining limitations here.
Reproduced cargo fmt failure in fixture_results.rs; applied rustfmt to that file. CodeGraph returned no indexed symbols, so direct reads are needed. Next: focused native/Node checks.
Native example ran: 8249 rows, 136 omitted by the existing parser/ABI limits. Split long helpers and fixed string-format lint without lint exceptions. Added stage/vector coverage derived from a generated system and missing-function rejection; documented the proof limits.
Negative type probe: removed one Functions member; check-types exited 1 in under one second; declaration restored. Positive focused checks: 8265 matching rows, 43/43 functions, 3 exports and 44 members.
Negative wasm-only probe: exchanged sub arguments only for wasm32; replay exited 1 with two bit differences; source restored. Next: full declared gate rebuilds the correct module.
Both missing-prerequisite branches tested in isolated shells against the exact gate suffix: node missing and target missing each print SKIPPED and end GATE GREEN; cargo is forbidden in these probes.
Full gate still running after 45 seconds; awaiting declared checks.
Replay edge probes also pass: wrong END count and a missing function both exit 1; each replay completes in about one second. Full gate is running.
Full gate still running after 90 seconds; awaiting declared checks.
Full gate exited 1 after 117.23 seconds.
First full gate reached Go staticcheck then failed after 117.23 seconds: its default cache is read-only. Retrying with XDG_CACHE_HOME and Go lint cache under target, without source/config changes.
Gate with writable caches running after 45 seconds.
Gate with writable caches running after 90 seconds.
Gate with writable caches running after 135 seconds.
Gate with writable caches exited 0 in 153.99 seconds.
