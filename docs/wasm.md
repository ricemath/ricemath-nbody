# WebAssembly module and JavaScript wrapper

## Status

| Part | Scope | Status |
|---|---|---|
| 1 | Workspace crate, module ABI, stages, vectors, encounters, gravity and compositions | Implemented |
| 2 | Remaining numbered calls | Implemented |
| 3 | JavaScript wrapper | Pending |
| 4 | Gate integration, types check and fixture replay | Pending |
| 5 | Wrapper documentation and example | Pending |

The module is not published. Build it from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-nbody-wasm
```

The artifact is `target/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm`.
It requires no imports. The native Rust interface also exposes `call<T: Float>`
for testing against direct core calls.

## Module ABI

All addresses are unsigned 32-bit byte offsets into exported `memory`.
Argument and result slots are little-endian f64 values, including for the f32
entry point. That entry point rounds each floating input to f32 and widens each
floating result to f64. Counts and step counts remain integers.

| Export | Arguments | Return |
|---|---|---|
| `rm_nbody_wasm_args` | `count: u32` | Argument address, or 0 if count exceeds 16777216 |
| `rm_nbody_wasm_call` | `function: u32` | `status: i32`, f64 computation |
| `rm_nbody_wasm_call_f32` | `function: u32` | `status: i32`, f32 computation |
| `rm_nbody_wasm_result_ptr` | None | Result address |
| `rm_nbody_wasm_result_len` | None | Result slot count |
| `rm_nbody_wasm_error_ptr` | None | Detail record address |
| `rm_nbody_wasm_function_count` | None | 43 |
| `rm_nbody_wasm_function_name` | `function: u32` | NUL-terminated name address, or 0 for unknown number |
| `rm_nbody_wasm_status_name` | `status: i32` | NUL-terminated status name address |
| `rm_nbody_wasm_version` | None | NUL-terminated version address |

Call order:

1. Call `rm_nbody_wasm_args(count)` to allocate and zero the argument list.
2. Obtain a view of the current `memory.buffer` and write the argument slots.
3. Call one computation entry point with a function number from the table below.
4. Read status, then the result list on success or the detail record on failure.

Allocation or computation can grow memory. Refresh JavaScript views after either
operation. Copy results before another call replaces them. Argument allocation
replaces the previous argument list. Computation replaces results and details.
The module keeps one argument list, result list and detail record per thread.

### Record layout and status codes

The error record is the C library's `RmNbodyErrorDetail`, 208 bytes with 8-byte
alignment. Integer fields and floating fields are little-endian.

| Byte offset | Type | Field |
|---|---|---|
| 0 | i32 | code |
| 4 | u32 | set |
| 8 | u64 | expected |
| 16 | u64 | found |
| 24 | u64 | index |
| 32 | f64 | expected_value |
| 40 | f64 | found_value |
| 48 | char[32] | field, NUL-terminated UTF-8 |
| 80 | char[128] | reason, NUL-terminated UTF-8 |

The `set` bits 1, 2, 4, 8 and 16 mark valid `expected`, `found`, `index`,
`expected_value` and `found_value` fields, respectively. Read u64 fields as
JavaScript BigInt values to preserve all bits.

Status 0 means success and clears the detail record. Status 100
(`RM_NBODY_WASM_BAD_CALL`, name `bad_call`) means a wrong argument count, an
unknown function number, an invalid integer count, or an argument
list longer than 16777216 values. A failure leaves an empty result list.
Core errors use the C library's status and detail conversion: the status is
`kind + 256 * (k + 1)` when C argument position `k` is identified, or `kind`
otherwise. See [C status codes](c-api.md#status-codes-and-outputs).
The `field` identifies the core argument; `reason` describes the error.
Stages and vector functions have no fallible core return value.

### Function numbers and lists

Numbers 0–18 follow the current C export order. Numbers 19–42 append missing
functions in root re-export order. All 43 numbered calls are implemented.

`a`, `b`, `r1`, `v1`, `r2`, `v2`, `dr` and `dv` each denote three consecutive
slots. For `kepler_drift`, `pos` and `vel` each have three slots.
`n` is the common body count; `mu` has n slots and `pos`, `vel`, `acc` each
have 3n slots, in body order and x, y, z order. `jpos`, `jvel`, `pos_c`
and `vel_c` also have 3n slots. The compensated call represents `corr` as
`pos_c`, then `vel_c`. Work arrays are inputs and their final values are results.
Jacobi output arrays are allocated by the module; they are not argument slots.
Slice calls put n first, then scalar arguments, then arrays as shown. `steps` is a whole number in the
u32 range. Indices in this part fit in numeric f64 slots. Future integers
wider than 53 bits use their bit pattern in an f64 slot, decoded as BigInt.

| Number | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | accelerations | n, softening, mu, pos | acc |
| 1 | energy | n, softening, mu, pos, vel | energy |
| 2 | momentum | n, mu, vel | vector |
| 3 | angular_momentum | n, mu, pos, vel | vector |
| 4 | center_of_mass | n, mu, pos, vel | center position, center velocity |
| 5 | to_center_of_mass_frame | n, mu, pos, vel | pos, vel |
| 6 | min_free_fall_time | n, mu, pos | scalar |
| 7 | min_crossing_time | n, pos, vel | scalar |
| 8 | hill_radius | a, e, mu_body, mu_central | scalar |
| 9 | virial_ratio | n, softening, mu, pos, vel | scalar |
| 10 | leapfrog_kdk | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 11 | leapfrog_dkd | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 12 | yoshida4 | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 13 | triple_jump6 | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 14 | triple_jump8 | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 15 | to_jacobi | n, mu, pos, vel | out_pos, out_vel |
| 16 | from_jacobi | n, mu, pos, vel | out_pos, out_vel |
| 17 | closest_pair | n, pos | i, j, distance |
| 18 | linear_closest_approach | r1, v1, r2, v2, dt | time, distance |
| 19 | kick | n, h, vel, acc | vel |
| 20 | drift | n, h, pos, vel | pos |
| 21 | add | a, b | vector |
| 22 | sub | a, b | vector |
| 23 | scale | s, a | vector |
| 24 | dot | a, b | scalar |
| 25 | cross | a, b | vector |
| 26 | norm | a | scalar |
| 27 | linear_collision_time | r1, v1, r2, v2, radius_sum, dt | time, or empty for None |
| 28 | merge_pair | mu1, r1, v1, mu2, r2, v2 | mu, position vector, velocity vector |
| 29 | changeover_weight | r, r_crit | scalar |
| 30 | changeover_weight_derivative | r, r_crit | scalar |
| 31 | mutual_hill_radius | a1, a2, mu1, mu2, mu_central | scalar |
| 32 | suzuki4 | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 33 | suzuki6 | n, softening, dt, steps, mu, pos, vel, acc | pos, vel, acc |
| 34 | moment_of_inertia | n, mu, pos | scalar |
| 35 | moment_of_inertia_rate | n, mu, pos, vel | scalar |
| 36 | inertia_tensor | n, mu, pos | tensor (9 slots, row order) |
| 37 | kepler_drift | gm, dt, pos, vel | pos, vel |
| 38 | wisdom_holman | n, dt, steps, mu, pos, vel, acc, jpos, jvel | pos, vel, acc, jpos, jvel |
| 39 | leapfrog_kdk_compensated | n, softening, dt, steps, mu, pos, vel, acc, pos_c, vel_c | pos, vel, acc, pos_c, vel_c |
| 40 | pair_semi_major_axis | mu_pair, dr, dv | scalar |
| 41 | pair_eccentricity | mu_pair, dr, dv | scalar |
| 42 | min_pair_period | n, mu, pos, vel | scalar |
