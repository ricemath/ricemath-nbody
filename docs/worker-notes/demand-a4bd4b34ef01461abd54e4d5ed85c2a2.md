Will inspect repository rules and existing fixed-seed laws for the six assigned modules.
Will add missing laws in tests/module_laws_1.rs with documented tolerance sources and input diagnostics.
Will add the changelog part and run focused Rust tests, formatting, and clippy; the factory runs the full gate.
Inspected existing module tests: existing laws use fixed inputs, while random tests cover other modules or uncertainty. Reading method contracts to choose six missing fixed-seed laws with bounded rounding errors.
Added the coverage guard, xorshift generator, composition reversal, tiled/direct gravity and mass scaling, and stage inverse laws. Each test runs 2000 cases and reports inputs; next add hybrid reflection, timescale scaling/orbits, and tree limits.
