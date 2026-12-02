Repair attempt: address inertia generator type-check, lint, and function-budget findings.
Keep the existing mathematical implementation and fixture provenance intact.
Read repository scope and reuse existing oracle helpers where applicable; verify focused Rust tests and full gate.
Inspected existing inertia implementation and tests: repair is confined to generator typing/reuse and test helper consolidation; retain all validation routes.
Consolidated inertia tests to eight functions, reused oracle center_of_mass, and removed unresolved imports, dynamic type expressions, unused precision assignment and ambiguous tuple indexing. Ruff, vulture and refurb pass; checking final pyright and fixture reproducibility next.
