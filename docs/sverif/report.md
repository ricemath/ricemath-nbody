# SVERIF-2 report: release 0.1 checked against docs/sverif/dod.md

Grade: C (the lowest grade of the findings). This row is a partial check: see F3.

## Findings

- F1 (grade C, D5.9): the cgo binding (go/cgo/nbodycgo.go) has no function for ChangeoverWeight, ChangeoverWeightDerivative, MutualHillRadius, LinearCollisionTime, MergePair, MomentOfInertia, MomentOfInertiaRate, InertiaTensor, PairSemiMajorAxis, PairEccentricity, MinPairPeriod, KeplerDrift, WisdomHolman, LeapfrogKdkCompensated, Suzuki4, Suzuki6. The pure Go and C bindings have them. The task service was not read, so it is not known whether an open binding row adds them; if one does, F1 is not a finding. Proof: ignored test `cgo_binding_has_every_function`.
- F2 (grade B, D5.12): capi/tests/replay.rs replays tests/fixtures/cases.tsv and cases_f32.tsv only. The 16 later functions (data in tests/data/) have no C replay, and capi/tests/mutants_1_ov.rs and mutants_2_ov.rs cover only drift, kick, version and error kind. The Python replay needs the fixture_results file of a native run.
- F3 (grade B, SKIPPED statements): fresh points exist for momentum, energy and hill_radius only. Every statement marked SKIPPED in the table was not checked. Missing tools: `mpmath` (not installed; no network, so no download was tried; tools/sverif/fresh_points.py fell back to the standard `decimal` module at 60 digits and says so in the header), numpy and scipy (route X not run), upstream source (`--upstream-src` not given: upstream column is `-`), `cargo public-api` (not installed; the `pub use` lines of src/lib.rs were read), `cargo llvm-cov` (installed, not run: coverage is not correctness evidence).
- F4 (grade B, D1.12): src/lib.rs re-exports 21 functions at the root; the 16 later functions need a module path. The row ROOT-RE-EXPORTS-AND-VALIDATION-REPORT of PLAN.md is the planned fix.

## Ignored tests (`cargo test --offline --test sverif -- --ignored`)

```
cgo_binding_has_every_function: panicked at tests/sverif.rs: cgo lacks: ["ChangeoverWeight(", ... "Suzuki6("] (16 names)
test result: FAILED. 0 passed; 1 failed
```

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.2 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.3 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.5 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.6 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.7 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.8 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.9 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.10 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.11 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.12 | no | no (F4): src/lib.rs re-exports 21 functions at the root; the 16 later functions are reachable only by module path although the lib.rs comment says "of every module". |
| D1.13 | yes | yes: `grep -rnE "todo!|unimplemented!|panic!" src/` printed nothing; all 15 spec files have `status: implemented`. |
| D1.14 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D1.15 | SKIPPED | upstream source inventories unavailable (no upstream path given, no network). |
| D1.16 | SKIPPED | Cargo metadata not re-read in this row. |
| D2.1 | SKIPPED | partial: energy yes (fresh rows, both types); accelerations not freshly drawn (SKIPPED, time). |
| D2.2 | yes | yes (momentum only; angular_momentum, center_of_mass, frame not freshly drawn): 10 fresh rows per type, tests/sverif.rs fresh_points_f64/f32 pass within 16*eps*scale. |
| D2.3 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.5 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.6 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.7 | SKIPPED | partial: hill_radius yes (fresh rows incl. e near 0 and near 1, both types); the other three time scales SKIPPED (time). |
| D2.8 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.9 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.10 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.11 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.12 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.13 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.14 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.15 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.16 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D2.17 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.1 | SKIPPED | partial: tests/sverif.rs checks NaN/inf for momentum only; other functions SKIPPED (time). |
| D3.2 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.3 | SKIPPED | partial: length mismatch checked for energy and momentum; others SKIPPED. |
| D3.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.5 | SKIPPED | partial: coincident bodies, zero softening, energy gives NoValue (yes); gravity not checked. |
| D3.6 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.7 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.8 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.9 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.10 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.11 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.12 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.13 | SKIPPED | partial: a=0, e=1, e=NaN rejected by hill_radius (yes); other boundaries SKIPPED. |
| D3.14 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.15 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.16 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.17 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.18 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.19 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.20 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D3.21 | SKIPPED | partial: InvalidInput and NoValue both reached through energy/hill_radius/momentum (yes). |
| D4.1 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.2 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.3 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.5 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.6 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.7 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.8 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.9 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.10 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.11 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.12 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.13 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.14 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.15 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.16 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.17 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.18 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.19 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D4.20 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.1 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.2 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.3 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.5 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.6 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.7 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.8 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.9 | no | no (F1): go/cgo/nbodycgo.go has no func for 16 functions (ChangeoverWeight .. Suzuki6); ignored test `cgo_binding_has_every_function` fails. |
| D5.10 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.11 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.12 | no | no (F2): capi/tests/replay.rs replays only tests/fixtures/cases*.tsv; the 16 later functions (tests/data/*.tsv) have no C replay and no cgo replay. |
| D5.13 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D5.14 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D6.1 | SKIPPED | partial: `python3 -I tools/lint/check_fn_docs.py` prints "public function rustdoc sections: ok"; the doc text itself was not read (SKIPPED). |
| D6.2 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D6.3 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D6.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D6.5 | SKIPPED | partial: same lint ok; the text of each # Errors section was not read (SKIPPED). |
| D6.6 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D6.7 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D7.1 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D7.2 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D7.3 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D7.4 | SKIPPED | not checked in this row: the 40-minute budget covered fresh points for momentum, energy and hill_radius only (finding F3). |
| D7.5 | SKIPPED | yes: the one ignored test names F1 and the requirement D5.9; the repository has no other ignored test in tests/sverif.rs. |
| D7.6 | yes | yes: `cargo test --offline --test sverif` finished in 0.00 s. |
| D7.7 | yes | `tools/gate.sh` exit 0 with last line GATE GREEN (see the end of this row) |
| D7.8 | SKIPPED | belongs to row SVERIF-1, not checked here. |
| D7.9 | yes | yes: only tests/sverif.rs, tools/sverif/, tests/sverif/generated/, docs/sverif/ and the notes file changed. |
SVERIF: C 2026-12-06 04f9599e359d4d9b94ae932f1135ec59fc02437e
