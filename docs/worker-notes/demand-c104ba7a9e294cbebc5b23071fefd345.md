Plan: pin libm =0.2.16, add tests/edge_inputs.rs, properties.rs, api_names.rs for nbody; fix faults found.
libm pinned in Cargo.toml; writing edge_inputs/properties/api_names next
api_names.rs done, plain_api.txt regen additive; writing edge_inputs next
edge_inputs passes, no faults found; next properties, libm pin test, changelog
properties: 2 failures (moment_of_inertia law, kepler_drift nonconvergence) investigating
clippy clean, tests pass; finishing
