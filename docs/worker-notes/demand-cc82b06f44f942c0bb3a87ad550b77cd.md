Repair attempt: address inertia generator type-check, lint, and function-budget findings.
Keep the existing mathematical implementation and fixture provenance intact.
Read repository scope and reuse existing oracle helpers where applicable; verify focused Rust tests and full gate.
Inspected existing inertia implementation and tests: repair is confined to generator typing/reuse and test helper consolidation; retain all validation routes.
Consolidated inertia tests to eight functions, reused oracle center_of_mass, and removed unresolved imports, dynamic type expressions, unused precision assignment and ambiguous tuple indexing. Ruff, vulture and refurb pass; checking final pyright and fixture reproducibility next.
Generator regenerated both fixture files byte for byte using the approved oracle environment. Focused Rust tests and pyright/ruff/vulture/refurb pass; full gate is running.
Full gate found replay cognitive complexity 22/20 after consolidation. Restored its tensor helper and combined property/validation entry points to keep eight functions and all assertions.
Finished: full tools/gate.sh ends GATE GREEN, including std/no_std tests, clippy, documentation and microcontroller build. Generator has six functions and inertia tests eight; pyright, ruff, vulture and refurb are clean, and both oracle files reproduce byte for byte.
