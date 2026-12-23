Implement the Java jar distribution with embedded native libraries and an offline gate replay.
Read the project rules and existing binding/workflows before choosing the implementation.
Add loader edge-case checks, Maven metadata validation, and the platform release workflow.
Run focused validation and the declared project gate; do not publish or alter the plan.
Inspected the loader, replay, gate and C release matrix; the current jar path is flat and no pom exists. Next add failing distribution checks, then platform extraction and packaging.
The workflow contract test fails on the absent Maven workflow as expected. Added platform extraction with a closable shared arena, shutdown cleanup, Maven metadata, and jar-based gate replay; next implement the workflow and run focused checks.
- 2026-12-23T09:16:59Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-6bc2158c97ac48d19adfc50e2b4abb5b.md, java/pom.xml, java/src/main/java/com/ricemath/nbody/Native.java, java/src/test/java/com/ricemath/nbody/NativeLoaderTest.java, tests/wheels_manylinux.rs, tools/gate.sh.
Workflow contracts now pass for the native matrix, tag-only publication, pinned actions and replay dependency. Maven metadata validation passes. Running the exact Java gate block to verify jar extraction, fixtures and cleanup before the full gate.
The first jar replay ran before the native build finished; rerunning after the build. Strict javadoc found eight pre-existing missing-doc warnings, so adding the required API/serialized-field comments for the source and javadoc artifacts. The full gate is running.
Jar replay passes all 109 exports and 3276 fixture/error rows; extraction cleanup and missing-platform diagnostics pass. Strict javadoc is clean. Fixed the gate prerequisite interaction by checking jar at the Java stage, preserving the existing prerequisite contract; rerunning the full gate.
