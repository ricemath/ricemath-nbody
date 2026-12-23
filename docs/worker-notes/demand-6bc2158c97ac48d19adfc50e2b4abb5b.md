Implement the Java jar distribution with embedded native libraries and an offline gate replay.
Read the project rules and existing binding/workflows before choosing the implementation.
Add loader edge-case checks, Maven metadata validation, and the platform release workflow.
Run focused validation and the declared project gate; do not publish or alter the plan.
Inspected the loader, replay, gate and C release matrix; the current jar path is flat and no pom exists. Next add failing distribution checks, then platform extraction and packaging.
The workflow contract test fails on the absent Maven workflow as expected. Added platform extraction with a closable shared arena, shutdown cleanup, Maven metadata, and jar-based gate replay; next implement the workflow and run focused checks.
