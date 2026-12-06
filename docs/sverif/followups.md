KEY_TAIL: SVERIF-FIX-1-CGO-MISSING-FUNCTIONS
TITLE: Nbody SVERIF fix 1: add the 16 missing functions to the cgo binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D5.9). The cgo binding go/cgo/nbodycgo.go lacks 16 functions (ChangeoverWeight to Suzuki6, listed in docs/sverif/report.md). Turn on the ignored test cgo_binding_has_every_function in tests/sverif.rs. Files it may change: go/cgo/, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given go/cgo/nbodycgo.go, when it is read, then it has a function and an F32 variant for each of the 16 functions.
2. Given the ignored test cgo_binding_has_every_function, when the ignore mark is removed and `cargo test --offline --test sverif` runs, then it passes.
3. Given the Go cgo tests, when `go test` runs in go/cgo, then each new function agrees with the pure Go function on the fixtures of tests/data/.

KEY_TAIL: SVERIF-FIX-2-C-REPLAY-LATER-FUNCTIONS
TITLE: Nbody SVERIF fix 2: replay the 16 later functions through the C and cgo bindings
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 (D5.12) and F4 (D1.12). Add a replay of tests/data/*.tsv to capi/tests/ for the 16 later functions, with their error variants. Add the root re-exports of src/lib.rs only if its row allows it; otherwise leave F4 to ROOT-RE-EXPORTS-AND-VALIDATION-REPORT. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/data/*.tsv, when the new C replay runs, then every row of the 16 functions meets its route tolerance.
2. Given an invalid input for each of the 16 functions, when the C call runs, then it returns RM_NBODY_INVALID_INPUT, and a NoValue case returns RM_NBODY_NO_VALUE.

KEY_TAIL: SVERIF-FIX-3-FRESH-POINTS-REST
TITLE: Nbody SVERIF fix 3: fresh oracle points for the functions not yet checked
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3. Extend tools/sverif/fresh_points.py and tests/sverif.rs to the SKIPPED statements of docs/sverif/report.md, with mpmath in a venv if a copy exists. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the script, when it runs with mpmath installed, then its first line names the mpmath version and no input equals a fixture input.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every public function has fresh f64 and f32 rows that pass.
