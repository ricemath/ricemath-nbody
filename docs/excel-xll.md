# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed and not published. It is never code-signed (owner decision D55); the build has no signing step or certificate placeholder. The checks run a Windows harness under Wine, not an interactive Excel installation.

## Which route

The [main Excel page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md#functions) explains every function, its inputs and examples.

Use the [Office.js add-in](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) where available on Excel web, Mac and Windows. Use the XLL for Windows desktop without a web server. Its native C interface avoids the browser runtime and is intended to be faster on large sheets; no comparative speed measurement is supplied. Both routes register the same `NBODY.<ID>` names: **load only one route** in an Excel session.

## Functions

Every call uses double precision (f64), with no f32 suffix. The table gives the Excel argument order and corresponding C function. C length, output and error-detail arguments are supplied by the XLL; see the [C API](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) for that interface.

Choose consistent length `L` and time `t` units. `mu = G m` has units `L^3/t^2`. Ranges flatten in row-major order; body vectors have three consecutive components per body, and mass ranges have one value per body. System ranges must have matching, nonzero body counts. Fixed vectors have exactly three numeric cells. Ranges must contain finite numeric cells, including work ranges: supply zeros for work storage. The XLL copies ranges, so formulas do not change their input cells.

Scalar results occupy one cell. All other results are a single horizontal row, flattened in body order, with x, y, z consecutive. Leave enough cells free to spill. Arguments `steps` must be integers from 0 through 4294967295; they are counts, not method enums. No UDF takes an enum selector. Signed finite integration `dt` and stage `h` are allowed; encounter search durations must be nonnegative.

| Excel name                           | Arguments (units, in call order)                                                                                                     | C function                              |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------- |
| `NBODY.KICK`                         | vel (L/t); acc (L/t^2); h (t)                                                                                                        | `rm_nbody_kick`                         |
| `NBODY.DRIFT`                        | pos (L); vel (L/t); h (t)                                                                                                            | `rm_nbody_drift`                        |
| `NBODY.ADD`                          | a (same units); b (same units)                                                                                                       | `rm_nbody_add`                          |
| `NBODY.SUB`                          | a (same units); b (same units)                                                                                                       | `rm_nbody_sub`                          |
| `NBODY.ACCELERATIONS`                | mu (L^3/t^2); pos (L); softening (L); acc (L/t^2)                                                                                    | `rm_nbody_accelerations`                |
| `NBODY.ENERGY`                       | mu (L^3/t^2); pos (L); vel (L/t); softening (L)                                                                                      | `rm_nbody_energy`                       |
| `NBODY.MOMENTUM`                     | mu (L^3/t^2); vel (L/t)                                                                                                              | `rm_nbody_momentum`                     |
| `NBODY.ANGULAR_MOMENTUM`             | mu (L^3/t^2); pos (L); vel (L/t)                                                                                                     | `rm_nbody_angular_momentum`             |
| `NBODY.CENTER_OF_MASS`               | mu (L^3/t^2); pos (L); vel (L/t)                                                                                                     | `rm_nbody_center_of_mass`               |
| `NBODY.TO_CENTER_OF_MASS_FRAME`      | mu (L^3/t^2); pos (L); vel (L/t)                                                                                                     | `rm_nbody_to_center_of_mass_frame`      |
| `NBODY.MIN_FREE_FALL_TIME`           | mu (L^3/t^2); pos (L)                                                                                                                | `rm_nbody_min_free_fall_time`           |
| `NBODY.MIN_CROSSING_TIME`            | pos (L); vel (L/t)                                                                                                                   | `rm_nbody_min_crossing_time`            |
| `NBODY.HILL_RADIUS`                  | a (L); e (dimensionless); mu_body (L^3/t^2); mu_central (L^3/t^2)                                                                    | `rm_nbody_hill_radius`                  |
| `NBODY.VIRIAL_RATIO`                 | mu (L^3/t^2); pos (L); vel (L/t); softening (L)                                                                                      | `rm_nbody_virial_ratio`                 |
| `NBODY.LEAPFROG_KDK`                 | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_leapfrog_kdk`                 |
| `NBODY.LEAPFROG_DKD`                 | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_leapfrog_dkd`                 |
| `NBODY.YOSHIDA4`                     | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_yoshida4`                     |
| `NBODY.TRIPLE_JUMP6`                 | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_triple_jump6`                 |
| `NBODY.TRIPLE_JUMP8`                 | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_triple_jump8`                 |
| `NBODY.TO_JACOBI`                    | mu (L^3/t^2); pos (L); vel (L/t); out_pos (L); out_vel (L/t)                                                                         | `rm_nbody_to_jacobi`                    |
| `NBODY.FROM_JACOBI`                  | mu (L^3/t^2); pos (L); vel (L/t); out_pos (L); out_vel (L/t)                                                                         | `rm_nbody_from_jacobi`                  |
| `NBODY.CLOSEST_PAIR`                 | pos (L)                                                                                                                              | `rm_nbody_closest_pair`                 |
| `NBODY.LINEAR_CLOSEST_APPROACH`      | r1 (L); v1 (L/t); r2 (L); v2 (L/t); dt (t)                                                                                           | `rm_nbody_linear_closest_approach`      |
| `NBODY.SCALE`                        | s (factor); a (L)                                                                                                                    | `rm_nbody_scale`                        |
| `NBODY.DOT`                          | a (L); b (L)                                                                                                                         | `rm_nbody_dot`                          |
| `NBODY.CROSS`                        | a (L); b (L)                                                                                                                         | `rm_nbody_cross`                        |
| `NBODY.NORM`                         | a (L)                                                                                                                                | `rm_nbody_norm`                         |
| `NBODY.CHANGEOVER_WEIGHT`            | r (L); r_crit (L)                                                                                                                    | `rm_nbody_changeover_weight`            |
| `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE` | r (L); r_crit (L)                                                                                                                    | `rm_nbody_changeover_weight_derivative` |
| `NBODY.MUTUAL_HILL_RADIUS`           | a1 (L); a2 (L); mu1 (L^3/t^2); mu2 (L^3/t^2); mu_central (L^3/t^2)                                                                   | `rm_nbody_mutual_hill_radius`           |
| `NBODY.LINEAR_COLLISION_TIME`        | r1 (L); v1 (L/t); r2 (L); v2 (L/t); radius_sum (L); dt (t)                                                                           | `rm_nbody_linear_collision_time`        |
| `NBODY.MERGE_PAIR`                   | mu1 (L^3/t^2); r1 (L); v1 (L/t); mu2 (L^3/t^2); r2 (L); v2 (L/t)                                                                     | `rm_nbody_merge_pair`                   |
| `NBODY.SUZUKI4`                      | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_suzuki4`                      |
| `NBODY.SUZUKI6`                      | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); softening (L); dt (t); steps (integer)                                                | `rm_nbody_suzuki6`                      |
| `NBODY.MOMENT_OF_INERTIA`            | mu (L^3/t^2); pos (L)                                                                                                                | `rm_nbody_moment_of_inertia`            |
| `NBODY.MOMENT_OF_INERTIA_RATE`       | mu (L^3/t^2); pos (L); vel (L/t)                                                                                                     | `rm_nbody_moment_of_inertia_rate`       |
| `NBODY.INERTIA_TENSOR`               | mu (L^3/t^2); pos (L)                                                                                                                | `rm_nbody_inertia_tensor`               |
| `NBODY.PAIR_SEMI_MAJOR_AXIS`         | mu_pair (L^3/t^2); dr (L); dv (L/t)                                                                                                  | `rm_nbody_pair_semi_major_axis`         |
| `NBODY.PAIR_ECCENTRICITY`            | mu_pair (L^3/t^2); dr (L); dv (L/t)                                                                                                  | `rm_nbody_pair_eccentricity`            |
| `NBODY.MIN_PAIR_PERIOD`              | mu (L^3/t^2); pos (L); vel (L/t)                                                                                                     | `rm_nbody_min_pair_period`              |
| `NBODY.KEPLER_DRIFT`                 | gm (L^3/t^2); pos (L); vel (L/t); dt (t)                                                                                             | `rm_nbody_kepler_drift`                 |
| `NBODY.WISDOM_HOLMAN`                | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); jpos (L); jvel (L/t); dt (t); steps (integer)                                         | `rm_nbody_wisdom_holman`                |
| `NBODY.LEAPFROG_KDK_COMPENSATED`     | mu (L^3/t^2); pos (L); vel (L/t); acc (L/t^2); pos_c (L); vel_c (L/t); softening (L); dt (t); steps (integer)                        | `rm_nbody_leapfrog_kdk_compensated`     |
| `NBODY.ACCELERATIONS_TILED_NHP07`    | mu (L^3/t^2); pos (L); softening (L); tile (integer, at least 1)                                                                     | `rm_nbody_accelerations_tiled_nhp07`    |
| `NBODY.ACCELERATIONS_TREE_BH86`      | mu (L^3/t^2); pos (L); softening (L); theta (dimensionless)                                                                          | `rm_nbody_accelerations_tree_bh86`      |
| `NBODY.TO_HENON_HM86`                | mu (L^3/t^2); pos (L); vel (L/t)                                                                                                     | `rm_nbody_to_henon_hm86`                |
| `NBODY.TO_PHYSICAL`                  | length (L); mass (M); time (t); pos (system units); vel (system units)                                                               | `rm_nbody_to_physical`                  |
| `NBODY.FROM_PHYSICAL`                | length (L); mass (M); time (t); pos (L); vel (L/t)                                                                                   | `rm_nbody_from_physical`                |
| `NBODY.HYBRID_C99`                   | mu (L^3/t^2); pos (L); vel (L/t); r_crit (L); dt (t); steps (integer); substeps (integer, at least 1)                                | `rm_nbody_hybrid_c99`                   |
| `NBODY.HYBRID_DLL98`                 | mu (L^3/t^2); pos (L); vel (L/t); r_crit (L); dt (t); steps (integer); levels (0 to 255); substeps (0 to 255); ratio (dimensionless) | `rm_nbody_hybrid_dll98`                 |

The output groups are:

- KICK and DRIFT return the updated vectors. ADD, SUB, SCALE and CROSS return three components; DOT and NORM return scalars. SCALE's factor can carry units; DOT and CROSS multiply the operand units, while NORM keeps its input units.
- ACCELERATIONS returns `acc`. ENERGY returns `G` times energy (`L^5/t^4`); MOMENTUM and ANGULAR_MOMENTUM return `G` times momentum (`L^4/t^3`) and angular momentum (`L^5/t^3`). Divide by your `G` to recover physical quantities.
- CENTER_OF_MASS returns position then velocity. TO_CENTER_OF_MASS_FRAME returns all shifted positions then all shifted velocities. Both require positive total mass. MOMENT_OF_INERTIA, MOMENT_OF_INERTIA_RATE and INERTIA_TENSOR use the center-of-mass frame and return scaled quantities (`L^5/t^2`, `L^5/t^3`, `L^5/t^2`); the tensor is nine row-major values.
- Integrators return all positions, all velocities, then work accelerations. WISDOM_HOLMAN also appends Jacobi positions and velocities; LEAPFROG_KDK_COMPENSATED appends position and velocity corrections. Supply one work vector per body.
- TO_JACOBI and FROM_JACOBI return all output positions then all output velocities; `out_pos` and `out_vel` are work ranges of the same body count. The first mass must be positive, as it must for WISDOM_HOLMAN.
- CLOSEST_PAIR returns zero-based body indices `i`, `j`, then distance (`L`). LINEAR_CLOSEST_APPROACH returns time (`t`) then distance (`L`). LINEAR_COLLISION_TIME returns time (`t`); no collision within `dt` gives `#NUM!`. MERGE_PAIR returns merged mu, three position components and three velocity components.
- Time scales and MIN_PAIR_PERIOD return `t`; Hill radii and PAIR_SEMI_MAJOR_AXIS return `L`; PAIR_ECCENTRICITY, VIRIAL_RATIO and CHANGEOVER_WEIGHT are dimensionless. CHANGEOVER_WEIGHT_DERIVATIVE has units `1/L`.

Softening is nonnegative; zero is the unsoftened field. Masses are nonnegative, with zero representing a test particle. HILL_RADIUS requires `a > 0`, `0 <= e < 1`, `mu_central > 0`. See the [function guide](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/index.md) and module documentation for the remaining domains and methods.

## Errors

| Condition                                                                                         | Excel error | Error number      |
| ------------------------------------------------------------------------------------------------- | ----------- | ----------------- |
| Invalid core input or no finite value; malformed vector length or nonnumeric/nonfinite range cell | `#NUM!`     | 36 (`xlerrNum`)   |
| Range coercion or allocation failure; other C status                                              | `#VALUE!`   | 15 (`xlerrValue`) |

The C status kinds are 0 success, 1 invalid input, 2 no value, 3 null pointer, 4 panic and 5 unknown error. The XLL maps kinds 1 and 2 to `#NUM!` and other failures to `#VALUE!`; it does not expose C error details as a hover message.

## Build

From the repository root, run the project gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), the installed Rust `x86_64-pc-windows-gnu` target, Node and Wine, plus clang-tidy and cppcheck for lint. The full gate also checks the other bindings and their tools. XLL steps report a skip when their optional compiler, target or Wine is missing; a skipped harness is not evidence of an XLL pass.

The gate builds the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-nbody-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-nbody-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links `excel-xll/src/xll.c` against that library and the reported native system libraries, with `-static-libgcc -shared`. The result is `target/xll/ricemath_nbody.xll`; `target/xll/harness.exe` links the test harness. The import check rejects external libgcc_s and libwinpthread runtime DLLs. The exact compiler and linker commands are in `tools/gate.sh`.

## Install and unblock

These are **owner steps**, performed manually in Windows after reviewing the local build or downloaded file. The gate does not install an add-in or change Excel security.

1. Copy `ricemath_nbody.xll` to a trusted folder that you control.
2. For a downloaded file, right-click the copied XLL, choose **Properties**, tick **Unblock**, then choose **Apply** and **OK**. Do this before adding it to Excel. If Unblock is absent, Windows has not offered that flag for this file.
3. In 64-bit Excel for Windows, choose **File > Options > Add-ins**. At **Manage**, choose **Excel Add-ins**, then **Go > Browse**. Select the copied XLL, tick its entry and choose **OK**.
4. Windows SmartScreen or Excel may warn about this unsigned add-in. The XLL is never signed (D55). Follow your organization's policy; an administrator may need to permit it. Unblock does not override organizational restrictions.
5. Call a function such as `=NBODY.HILL_RADIUS(1,0.1,0.001,1)`. Use your locale's argument separators. Disable the Office.js NBODY add-in before loading the XLL.

## Uncertainty

This section is for a sheet that has a measured number and its standard deviation for each input. Existing formulas do not change: every function above keeps its name, arguments and result.

A cell holds one number, so the same name cannot give a value and a standard deviation. A function with the suffix `_U` is added beside the plain function. Its arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0. The result is one row of three cells: value, std_dev, note. The note cell is empty, or has the text `near_limit: <input>` when the nominal value plus or minus 2 standard deviations of that input leaves its range. A refused call shows `#NUM!`; an XLL error cell cannot carry a reason, so the reason is in the [Office.js add-in](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) error text. std_dev has the unit of its input.

| Plain call                             | Call with standard deviations                                   |
| -------------------------------------- | --------------------------------------------------------------- |
| `=NBODY.HILL_RADIUS(1,0.2,0.0003,1.3)` | `=NBODY.HILL_RADIUS_U(1,0.2,0.0003,1.3,0.01,0.02,0.00001,0.03)` |

| Excel name                             | Arguments (units, in call order)                               | C function                                |
| -------------------------------------- | -------------------------------------------------------------- | ----------------------------------------- |
| `NBODY.CHANGEOVER_WEIGHT_U`            | r (L); r_crit (L); std_dev of r; std_dev of r_crit             | `rm_nbody_changeover_weight_u`            |
| `NBODY.CHANGEOVER_WEIGHT_DERIVATIVE_U` | r (L); r_crit (L); std_dev of r; std_dev of r_crit             | `rm_nbody_changeover_weight_derivative_u` |
| `NBODY.MUTUAL_HILL_RADIUS_U`           | a1; a2; mu1; mu2; mu_central; one std_dev for each, same order | `rm_nbody_mutual_hill_radius_u`           |
| `NBODY.HILL_RADIUS_U`                  | a; e; mu_body; mu_central; one std_dev for each, same order    | `rm_nbody_hill_radius_u`                  |

The value cell has the same bits as the plain result. A function is in scope when [uncertainty-scope.md](https://github.com/ricemath/ricemath-nbody/blob/main/docs/uncertainty-scope.md) says so and Excel has the plain function today; `henon_units_hm86` has no Excel function and is listed on the main Excel page.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interoperability declarations for the public Excel C API reference. It contains no Microsoft SDK code. No Microsoft SDK file is in the tree or fetched by the build. The declarations are project text under the repository's MIT OR Apache-2.0 licence; this is not a redistribution of an SDK licence. The provenance record states that the public reference was not read in the offline declaration row; no reference text or SDK header was copied.

The compile-time size checks pin `XLOPER12` to 32 bytes, its `xltype` offset to 24, `XCHAR` to 2 bytes and pointers to 8 bytes. The declarations cover only the types, constants and callback signature used here. These checks enforce the Windows x64 layout and reject unsupported targets; the harness checks registration and callbacks.

## Lint and tests

The gate uses GCC C11 with `-O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`, and include paths `capi/include` and `excel-xll/src`. It runs clang-tidy with `excel-xll/.clang-tidy`, Windows target headers and warnings as errors. cppcheck uses `--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11`. An exception must use `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The Wine harness exports a simulated Excel callback, loads the actual XLL, checks all 47 registrations, exercises failures and replays every generated fixture row against native Rust results. The gate creates the replay input and runs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-nbody-wasm --example fixture_results > target/xll/fixture_results.tsv
node --test excel-xll/tests/wine.test.mjs
node excel-xll/tests/wine.mjs
```

The runner changes to `target/xll`, keeps the Wine prefix in `target/xll/wine`, sets `WINEDEBUG=-all` and `WINEDLLOVERRIDES=mscoree,mshtml=`, and uses a temporary short `XDG_RUNTIME_DIR` for Unix socket paths. Fixture paths are relative to that working folder. `excel-xll/tests/docs.c` is included in the harness build: it checks each registered Excel name has exactly one function-table row and compares the following example block line by line, reporting the first difference.

## Example

The harness calls exports from three modules: vector NORM with `{1,2,3}`, encounter CHANGEOVER_WEIGHT with `r=0.5`, `r_crit=2`, and timescales HILL_RADIUS with `a=1`, `e=0.1`, `mu_body=0.001`, `mu_central=1`. It then repeats HILL_RADIUS with `e=1` to obtain `#NUM!`. It prints numbers with 12 significant digits (`%.12g`, which omits unnecessary trailing zeros). The expected output below is checked against those exported calls by the harness. It is not an oracle fixture.

<!-- expected output of the XLL harness example -->

```text
NBODY.NORM({1,2,3}) = 3.74165738677
NBODY.CHANGEOVER_WEIGHT(0.5,2) = 0.0354938271605
NBODY.HILL_RADIUS(1,0.1,0.001,1) = 0.0624025146916
NBODY.HILL_RADIUS(1,1,0.001,1) = #NUM!
```
