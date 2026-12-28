I will read PLAN.md and the relevant repository rules before editing.
I will trace the core dependency purpose from src/ and locate present Rust dependency claims.
I will update only current Rust wording, preserving historical and other-language claims.
I will run focused checks for the changed documentation/comments and inspect the diff.
Focused check: rustfmt check without child modules passed; broader rustfmt check found existing formatting differences in unrelated source files.
Focused checks: cargo test --lib passed (17 tests) and cargo test --doc passed (69 tests).
Final review confirms only README.md, src/lib.rs, and this required notes file changed; Cargo.toml and historical changelog text are unchanged.
