Continue the retained WebAssembly gate implementation within its named paths.
Reproduce the reported gate failure, then repair the smallest verified cause.
Validate native fixture output, Node type checking and replay, and negative probes.
Run the declared full gate and record counts, timing, and remaining limitations here.
Reproduced cargo fmt failure in fixture_results.rs; applied rustfmt to that file. CodeGraph returned no indexed symbols, so direct reads are needed. Next: focused native/Node checks.
Native example ran: 8249 rows, 136 omitted by the existing parser/ABI limits. Split long helpers and fixed string-format lint without lint exceptions. Added stage/vector coverage derived from a generated system and missing-function rejection; documented the proof limits.
