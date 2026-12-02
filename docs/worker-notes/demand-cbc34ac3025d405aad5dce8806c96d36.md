Port the four Jacobi functions to Go with Rust-compatible validation and arithmetic.
Write failing replay and property tests first, using the existing Go replay helpers.
Keep implementation changes to go/jacobi.go and go/jacobi_test.go.
Run focused race tests and tools/gate.sh; record results here.
Source and Rust property review complete; writing replay tests before implementation.
- 2026-12-02T21:31:06Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-cbc34ac3025d405aad5dce8806c96d36.md, go/jacobi_test.go.
Replay tests fail on missing exports as expected; implemented transforms, universal Kepler solver and Wisdom-Holman splitting.
Added all Jacobi property ports and Wisdom-Holman energy comparison using existing Kick/Drift for the unported leapfrog function.
All generated replays pass for both types, including typed error rows; running expanded property tests and Go lint.
Expanded race tests pass. Go lint found two test helpers over the statement limit; split bounds checking and reduced setup statements without exceptions.
Go lint passes with zero issues using a writable temporary cache. Full project gate has passed fixtures, specs, Rust lint and begun integration tests.
Reviewed arithmetic and validation against Rust; tightened round-trip checks to the same per-slice scale. Only the two Go files and required notes differ from the dependency head.
Gate passed Rust std/no_std tests, docs, microcontroller builds and C checks, but staticcheck could not write its default cache in the sandbox. Rerunning the unchanged gate with temporary cache paths.
Final Go lint has zero issues, round-trip bounds match Rust, and total Go additions are 698 lines. Waiting for the gate Go checks and cross builds.
Full Go race suite and benchmark invocation pass; gate cross-compiles are still running without errors.
Finished: tools/gate.sh exited 0 with final line GATE GREEN using temporary lint caches. All 1045 replay rows, requested property ports, full race suite and cross builds pass; no requested tests omitted.
