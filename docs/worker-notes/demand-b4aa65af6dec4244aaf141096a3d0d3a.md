This attempt fixes the reported generator type errors without changing calculations.
I will inspect the affected closure inputs and use precise annotations.
Only the generator source hash will change in the fixture manifest; fixtures will not be regenerated.
Validation will include focused typing and lint checks, fixture integrity, and the project gate.
Reproduced the reported default-argument errors. Added list-preserving overloads to conv and updated only its generator hash; no runtime expression changed.
Focused checks pass: strict Ruff, fixture manifest integrity, lint guard and its self-test. Pyright drops from 47 to 5 errors, clearing all reported findings; remaining diagnostics predate this change (missing mpmath/scipy, text conversion, dynamic module annotation). Full gate is running.
The gate passed Rust, no_std, C, Python and fixture checks, then staticcheck failed because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
The cache override resolved Go staticcheck and golangci-lint: zero issues. The repeated gate is now running Go race tests and cross builds; all preceding checks pass.
Go race tests and one-iteration benchmarks pass. The final gate stage is cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
