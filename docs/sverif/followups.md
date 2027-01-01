# Follow-ups after recheck 5 (2027-01-01, base 7dd7185be44111a1c50ffd856d274e22ffc3e75e)

Grade B. One finding is open: F3 (verification coverage). F9 is closed (E30 in report.md).

## Open

- D4.8: `r3::f3_d4_8_triple_jump8_f32_order_ratio` fails when run (ratio 64.35 at n=16, outside [128, 512]); needs a truncation-dominated f32 example. No bound is widened.
- D3.7, D3.8, D3.9: mixed competing-fault matrix; failure-state map of every mutating routine; a u32::MAX zero-step loop is over the test time limit.
- D4.9, D4.23, D4.24: a nondegenerate order-ratio example; a system-specific theta error statement; a long-run central-energy probe.
- D3.25, D3.31: hybrid argument matrix (Shells, workspace, extreme and competing inputs); per-component Henon failure states.
- D5.2, D5.3, D5.12, D5.13, D5.14, D5.15: C pointer matrix; 32 uncovered C fresh families and cgo fresh replay; backend assertion for the Python wheel; item-to-probe map; function inventory across languages.
- D6.1 to D6.5, D6.9: per-declaration documentation fields on C, Python and wasm (through their generators).
- D7.2, D7.3, D7.4, D7.10: assertion-constant audit; audit of how each generator chose k; O/P route map; per-function both-type inventory.

## Limits

- D1.15, D6.6: need source texts that are not available offline; no locator is written. They keep their grade.
