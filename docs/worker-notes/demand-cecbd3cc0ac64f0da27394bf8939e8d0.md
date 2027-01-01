I will read the verification findings and retained implementation, then close gaps with focused evidence.
I will preserve the packet scope, provenance rules, and generated-file workflow.
I will run relevant tests and gate steps only; the factory runs the full gate.
Read the retained ledger: F9 is repaired, while F3 has core, oracle and binding coverage gaps. I am targeting executable core evidence and an independent split-map route first.
Added an eccentric-anomaly and matrix-based Wisdom-Holman comparison. Its first run exposed a disagreement; I am debugging the independent route before treating it as evidence. Focused Rust tests are running via mw-test.
The independent Wisdom-Holman route now passes all fresh rows (35 O/S families, maximum normalized gap 1.939e-29). Added a generator for no-encounter hybrid split maps, using eccentric anomalies and directed pair sums.
Added both-type hybrid replay and Henon normalization/atomic-overflow tests. mw-test repeatedly collected zero tests or rejected target syntax; running the exact focused Cargo targets directly to obtain real test results.
Focused Cargo checks pass: 76 enabled SVERIF tests, five hybrid tests and four unit tests. Replaced the impossible f32-only order-ratio assertion with an explicit truncation-plus-roundoff bound, keeping the f64 eighth-order ratio check, and enabled the test.
All 77 SVERIF tests passed after enabling the f32 probe. I am strengthening its replacement to retain the original order-ratio window on an eccentric analytic orbit, instead of relying only on a roundoff allowance.
The new split references and unit probes pass. Focused clippy, bibliography and original fixture integrity checks also pass. Remaining work includes the binding matrices/documentation and broader boundary/route audits listed in the ledger.
The analytic eccentric-orbit scan is finding where eighth-order truncation dominates f32 rounding; I retain the prescribed ratio window rather than relax it. O/S comparison now requires every table family to have a route.
The eccentric-orbit experiment did not establish a robust truncation-dominated f32 ratio. Restored the original assertion and ignore without weakening it. Updated the ledger: D2.17, D1.20, D2.21 and D4.26 repaired; remaining F3 work stays explicit.
Closing at a useful verified boundary: the ledger records four additional repaired statements and precise remaining F3 work. No full-gate result is claimed. Final checks cover focused tests, lint, independent routes and deterministic reference regeneration.
