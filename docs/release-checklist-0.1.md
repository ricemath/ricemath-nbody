# Release 0.1.0 checklist for the owner

Release 0.1.0 is ready for the owner's first publish. Nothing has been published by this row.
The repository keeps `publish = false`. The following commands are owner steps, not commands run
by the release-preparation row.

1. Review the release metadata, README function table, validation report, package contents below,
   and the open points. Decide whether the package should retain fixtures and tools.
2. Remove `publish = false` from `Cargo.toml` when ready for the first publish.
3. Run `tools/gate.sh` and require exit 0 with final line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` and review the final package contents.
5. Run `cargo publish --dry-run` and inspect the result before uploading anything.
6. Run `cargo publish` to perform the first publish.
7. Tag the published revision `v0.1.0`.

## Package contents recorded during preparation

Command run: `cargo package --offline --locked --list --allow-dirty`.
The list below is its stdout, one file per line, captured after this checklist was created.
Cargo adds `.cargo_vcs_info.json` and `Cargo.toml.orig` to the package.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-bb37d102c48e4faf9fd6ebe88dd99600.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/composition.yaml`
- `spec/encounter.yaml`
- `spec/gravity.yaml`
- `spec/invariants.yaml`
- `spec/jacobi.yaml`
- `spec/leapfrog.yaml`
- `spec/timescales.yaml`
- `src/composition.rs`
- `src/encounter.rs`
- `src/error.rs`
- `src/float.rs`
- `src/gravity.rs`
- `src/invariants.rs`
- `src/jacobi.rs`
- `src/leapfrog.rs`
- `src/lib.rs`
- `src/stages.rs`
- `src/timescales.rs`
- `src/vector.rs`
- `tests/common/mod.rs`
- `tests/composition.rs`
- `tests/encounter.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/fixtures/systems.tsv`
- `tests/fixtures.rs`
- `tests/gravity.rs`
- `tests/invariants.rs`
- `tests/jacobi.rs`
- `tests/leapfrog.rs`
- `tests/replay_guard.rs`
- `tests/timescales.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

Both `tests/fixtures/` and `tools/` are included, as shown above. The fixture files total
331,478 bytes (about 0.33 MB). The owner decides whether to retain them in the
published package. The required worker record is also included in this preparation snapshot.
Review the list again after any owner packaging changes; this list describes the dirty preparation
checkout, not a later clean release revision.

## Open points from PLAN.md

The following limitations under “Not measured or not done in the seed” remain open:

- Integrator bounds depend on the specified operation order. Another order can change rounding
  beyond the factor 4 tolerance margin in sensitive `far` and `chain5` cases.
- Long-run energy conservation and speed are not measured. The README's 100-step example and
  finite property tests do not replace those measurements.
- No comparison with published test cases or another N-body package has been made. REBOUND
  remains denied by the project source rules.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but no build with the
  1.85 toolchain has been performed.
- No CI workflow is supplied; adding one is an owner step.
