# ricemath-nbody for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

COBOL programs call the C library with `CALL STATIC`. The copybooks `copy/RMCONST.cpy` and `copy/RMDETAIL.cpy` hold the status constants and the error detail.

Plain calls are `rm_nbody_hill_radius` and the other functions of the C library. See `tests/byvalue.cob`.

## Functions checked against reference data

COBOL has no wrapper layer: each C function is called with `CALL STATIC`, so the C name (`rm_nbody_` and the name) is the COBOL name. `tests/replaydata64.cob` calls these functions on the rows of `tests/data/` and the table of reference systems, with the tolerance `k * eps * scale` of each row, and checks the error kind of the error rows: `suzuki4`, `suzuki6`, `kepler_drift`, `leapfrog_kdk_compensated`, `pair_semi_major_axis`, `pair_eccentricity`, `min_pair_period`, `moment_of_inertia`, `moment_of_inertia_rate`, `inertia_tensor`, `linear_collision_time` (the result is the flag `present` and the time), `merge_pair` and `wisdom_holman`. `cobol/tools/make_data_replay.py` turns the files into the binary file `target/cobol/data64.dat`; it types no value.

A call with several results writes them to one array or to several fields, as in `tests/replaydata64.cob`: `kepler_drift` gives 6 values (position, then velocity), `inertia_tensor` 9 values and `merge_pair` 7 values (mu, position, velocity). Status 0 is success; any other status is `kind + 256 * (k + 1)`.

Not in this language: `add`, `dot`, `sub`, `norm`, `kick`, `drift`, `accelerations_tiled_nhp07`, `accelerations_tree_bh86`, `hybrid_c99`, `hybrid_dll98`, `to_physical`, `from_physical`, `to_henon_hm86`. The `_f32` forms are not in COBOL yet.

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Call:** `CALL STATIC "rm_nbody_accelerations" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY VALUE softening BY REFERENCE acc BY VALUE acc-len BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.

**Result:** The pull on each body, written into `acc`, in length per time². The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Any other status is `kind + 256 * (k + 1)` as above.

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Call:** `CALL STATIC "rm_nbody_energy" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY VALUE softening BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.

**Result:** One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. Any other status is `kind + 256 * (k + 1)` as above.

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Call:** `CALL STATIC "rm_nbody_momentum" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. Any other status is `kind + 256 * (k + 1)` as above.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Call:** `CALL STATIC "rm_nbody_angular_momentum" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. Any other status is `kind + 256 * (k + 1)` as above.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Call:** `CALL STATIC "rm_nbody_center_of_mass" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out-pos BY REFERENCE out-vel BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Two triples: the balance point, then its velocity. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0. Any other status is `kind + 256 * (k + 1)` as above.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Call:** `CALL STATIC "rm_nbody_to_center_of_mass_frame" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.

**Result:** Nothing is returned. `pos` and `vel` hold the shifted values. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Any other status is `kind + 256 * (k + 1)` as above.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Call:** `CALL STATIC "rm_nbody_moment_of_inertia" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** One number, in length⁵ per time². The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Any other status is `kind + 256 * (k + 1)` as above.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Call:** `CALL STATIC "rm_nbody_moment_of_inertia_rate" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** One number, in length⁵ per time³. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Any other status is `kind + 256 * (k + 1)` as above.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Call:** `CALL STATIC "rm_nbody_inertia_tensor" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** A 3 by 3 table, in length⁵ per time². The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0. Any other status is `kind + 256 * (k + 1)` as above.

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Call:** `CALL STATIC "rm_nbody_leapfrog_kdk" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Call:** `CALL STATIC "rm_nbody_leapfrog_dkd" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Call:** `CALL STATIC "rm_nbody_leapfrog_kdk_compensated" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY REFERENCE pos-c BY VALUE pos-c-len BY REFERENCE vel-c BY VALUE vel-c-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `corr`: two work lists of one `[x, y, z]` triple for each body. They hold the rounding loss. Start them at 0 and keep them between calls.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos`, `vel` and `corr` hold the new state. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Call:** `CALL STATIC "rm_nbody_yoshida4" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Call:** `CALL STATIC "rm_nbody_triple_jump6" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### yoshida6

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

**Call:** `CALL STATIC "rm_nbody_yoshida6" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Call:** `CALL STATIC "rm_nbody_triple_jump8" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Call:** `CALL STATIC "rm_nbody_suzuki4" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Call:** `CALL STATIC "rm_nbody_suzuki6" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY VALUE softening BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Call:** `CALL STATIC "rm_nbody_to_jacobi" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out-pos BY VALUE out-pos-len BY REFERENCE out-vel BY VALUE out-vel-len BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.
- `out_pos`: a work list for the result, one triple for each body. `out_vel`: the same for velocity.

**Result:** Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Call:** `CALL STATIC "rm_nbody_from_jacobi" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out-pos BY VALUE out-pos-len BY REFERENCE out-vel BY VALUE out-vel-len BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities.
- `out_pos`: a work list for the result, one triple for each body. `out_vel`: the same for velocity.

**Result:** Nothing is returned. `out_pos` and `out_vel` hold the body coordinates. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Call:** `CALL STATIC "rm_nbody_kepler_drift" USING BY VALUE gm BY REFERENCE pos BY REFERENCE vel BY VALUE dt BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `gm`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `pos`: the start position of one body relative to the other. It is finite and not all zero.
- `vel`: the start relative velocity. It is finite.
- `dt`: the time to move on, in time units. It is finite. It may be negative.

**Result:** Two triples: the new relative position and the new relative velocity. The status is 0 on success.

**Errors:** `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type. Any other status is `kind + 256 * (k + 1)` as above.

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Call:** `CALL STATIC "rm_nbody_wisdom_holman" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE acc BY VALUE acc-len BY REFERENCE jpos BY VALUE jpos-len BY REFERENCE jvel BY VALUE jvel-len BY VALUE dt BY VALUE steps BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `jpos`, `jvel`: work lists for Jacobi positions and velocities, one triple for each body.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps. The status is 0 on success.

**Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result. Any other status is `kind + 256 * (k + 1)` as above.

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Call:** `CALL STATIC "rm_nbody_closest_pair" USING BY REFERENCE pos BY VALUE pos-len BY REFERENCE out-i BY REFERENCE out-j BY REFERENCE out-distance BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least two bodies.

**Result:** The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie. The status is 0 on success.

**Errors:** A value is not finite, or there are fewer than two bodies, or the distance is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Call:** `CALL STATIC "rm_nbody_linear_closest_approach" USING BY REFERENCE r1 BY REFERENCE v1 BY REFERENCE r2 BY REFERENCE v2 BY VALUE dt BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `r1`, `r2`: the positions of the two bodies. Each is finite.
- `v1`, `v2`: their velocities. Each is finite.
- `dt`: the length of time to look at. It is finite and at least 0.

**Result:** Two numbers: the time of the closest pass, and the distance then. The status is 0 on success.

**Errors:** A value is not finite, `dt` is below 0, or the result is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Call:** `CALL STATIC "rm_nbody_linear_collision_time" USING BY REFERENCE r1 BY REFERENCE v1 BY REFERENCE r2 BY REFERENCE v2 BY VALUE radius-sum BY VALUE dt BY REFERENCE out-present BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `r1`, `r2`: the positions of the centres. Each is finite.
- `v1`, `v2`: their velocities. Each is finite.
- `radius_sum`: the sum of the two radii. It is finite and at least 0.
- `dt`: the length of time to look at. It is finite and at least 0.

**Result:** The time of the first touch, or no value (`None`) when they do not touch within `dt`. The status is 0 on success.

**Errors:** A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Call:** `CALL STATIC "rm_nbody_merge_pair" USING BY VALUE mu1 BY REFERENCE r1 BY REFERENCE v1 BY VALUE mu2 BY REFERENCE r2 BY REFERENCE v2 BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu1`, `mu2`: the mass of each body times `G`. Each is finite and at least 0. At least one is above 0.
- `r1`, `r2`: the positions. Each is finite.
- `v1`, `v2`: the velocities. Each is finite.

**Result:** Three values: the joined mass times `G`, the new position and the new velocity. The status is 0 on success.

**Errors:** A value is not finite, a mass is below 0, or both masses are 0. Any other status is `kind + 256 * (k + 1)` as above.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Call:** `CALL STATIC "rm_nbody_changeover_weight" USING BY VALUE r BY VALUE r-crit BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `r`: the distance between the bodies. It is finite and at least 0.
- `r_crit`: the distance where the weight reaches 1. It is finite and above 0.

**Result:** One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`. The status is 0 on success.

**Errors:** A value is not finite, `r` is below 0, or `r_crit` is not above 0. Any other status is `kind + 256 * (k + 1)` as above.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Call:** `CALL STATIC "rm_nbody_changeover_weight_derivative" USING BY VALUE r BY VALUE r-crit BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `r`: the distance between the bodies. It is finite and at least 0.
- `r_crit`: the distance where the weight reaches 1. It is finite and above 0.

**Result:** One number: the slope, per length unit. The status is 0 on success.

**Errors:** A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Call:** `CALL STATIC "rm_nbody_mutual_hill_radius" USING BY VALUE a1 BY VALUE a2 BY VALUE mu1 BY VALUE mu2 BY VALUE mu-central BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `a1`, `a2`: the orbit sizes (semi-major axes) of the two bodies. Each is finite and above 0.
- `mu1`, `mu2`: the mass of each body times `G`. Each is finite and at least 0.
- `mu_central`: the mass of the central body times `G`. It is finite and above 0.

**Result:** One length. The status is 0 on success.

**Errors:** A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Call:** `CALL STATIC "rm_nbody_min_free_fall_time" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** One time. It is 0 when two bodies sit at the same place. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Call:** `CALL STATIC "rm_nbody_min_crossing_time" USING BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least one body.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `pos`.

**Result:** One time. The status is 0 on success.

**Errors:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference. Any other status is `kind + 256 * (k + 1)` as above.

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Call:** `CALL STATIC "rm_nbody_hill_radius" USING BY VALUE a BY VALUE e BY VALUE mu-body BY VALUE mu-central BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `a`: the orbit size (semi-major axis). It is finite and above 0.
- `e`: the orbit shape (eccentricity). It is finite, at least 0 and below 1.
- `mu_body`: the body mass times `G`. It is finite and at least 0.
- `mu_central`: the central mass times `G`. It is finite and above 0.

**Result:** One length. It is 0 for a body with no mass. The status is 0 on success.

**Errors:** A value is not finite, or one is outside its range. Any other status is `kind + 256 * (k + 1)` as above.

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Call:** `CALL STATIC "rm_nbody_virial_ratio" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY VALUE softening BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.

**Result:** One number without unit. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0. Any other status is `kind + 256 * (k + 1)` as above.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Call:** `CALL STATIC "rm_nbody_pair_semi_major_axis" USING BY VALUE mu-pair BY REFERENCE dr BY REFERENCE dv BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu_pair`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `dr`: the relative position of the two bodies. It is finite and not all zero.
- `dv`: the relative velocity. It is finite.

**Result:** One length. It is positive for a bound pair and negative for a free pair. The status is 0 on success.

**Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite. Any other status is `kind + 256 * (k + 1)` as above.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Call:** `CALL STATIC "rm_nbody_pair_eccentricity" USING BY VALUE mu-pair BY REFERENCE dr BY REFERENCE dv BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu_pair`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `dr`: the relative position of the two bodies. It is finite and not all zero.
- `dv`: the relative velocity. It is finite.

**Result:** One number without unit. The status is 0 on success.

**Errors:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. Any other status is `kind + 256 * (k + 1)` as above.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Call:** `CALL STATIC "rm_nbody_min_pair_period" USING BY REFERENCE mu BY VALUE mu-len BY REFERENCE pos BY VALUE pos-len BY REFERENCE vel BY VALUE vel-len BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** One time. The status is 0 on success.

**Errors:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass. Any other status is `kind + 256 * (k + 1)` as above.

### henon_units_hm86

**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.

**Call:** `CALL STATIC "rm_nbody_henon_units_hm86" USING BY VALUE total-mass BY VALUE virial-radius BY VALUE g BY REFERENCE out BY REFERENCE detail`. The C type of each argument is in the [C page](../docs/c-api.md). Each array is passed `BY REFERENCE` with its length `BY VALUE`.

**Inputs:**
- `total_mass`: the total mass. It is finite and above 0.
- `virial_radius`: the length of one length unit. It is finite and above 0.
- `g`: the gravity constant in your units. It is finite and above 0.

**Result:** Three numbers: the length unit, the mass unit and the time unit. The time is `sqrt(length³ / (g mass))`. The status is 0 on success.

**Errors:** A value is not finite or is not above 0, or the time is not finite. Any other status is `kind + 256 * (k + 1)` as above.


## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is optional. Plain calls do not change.

The copybook `copy/RMUNCERT.cpy` has one group of entries with names that end in `-U` for each function: `RM-HILL-RADIUS-U`, `RM-CHANGEOVER-WEIGHT-U`, `RM-CHANGEOVER-WEIGHT-DERIVATIVE-U`, `RM-MUTUAL-HILL-RADIUS-U` and `RM-HENON-UNITS-HM86-U`. Fill one value and one std_dev for each input, in the order of the plain function (a std_dev of 0 is an exact input), then call the C function with the ending `_propagate`: COBOL passes the arrays by reference. The example program is `tests/uncertain.cob`, with the plain call first and the uncertain call after it.

### How to read the note

The note field (for example `RM-HILL-RADIUS-NOTE-U`) is 0 when there is nothing to report. A note is not a failure: the status is 0 and the result is complete. The kind is `MOD (note, 256)` (`RM-NOTE-NEAR-LIMIT` is 1: an input is within 2 standard deviations of its limit) and the input is `note / 256`, counted from 1. The call `rm_nbody_note_text` gives the text. A std_dev that is negative, infinite or NaN gives status 6 (`RM-BAD-STD-DEV`). Read the note after every call.

## Release notes

The COBOL binding calls the C library through the copybooks in `cobol/copy/`. The page shows the functions with an uncertainty and the checked functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### cross

`COPY RMUTILITY` supplies two three-double vectors and an output vector.
**Call:** `CALL STATIC "rm_nbody_cross" USING BY REFERENCE RM-VECTOR-A RM-VECTOR-B RM-VECTOR-OUT RM-DETAIL RETURNING RM-UTILITY-ST`.
The result is the cross product, with units equal to the product of the input units.
The call follows C vector arithmetic without input range checks. `tests/utility.cob` replays positions and forces from `tests/data/tree.tsv`.

### tree_node_size

**Call:** `CALL STATIC "rm_nbody_tree_node_size" RETURNING RM-TREE-NODE-SIZE`.
The unsigned native-size result is the size in bytes of an opaque C tree node.

### tree_node_align

**Call:** `CALL STATIC "rm_nbody_tree_node_align" RETURNING RM-TREE-NODE-ALIGN`.
The unsigned native-size result is the required alignment in bytes of opaque C tree storage.
Use aligned storage; an ordinary COBOL byte array does not guarantee this alignment.

### version

**Call:** `CALL STATIC "rm_nbody_version" RETURNING RM-VERSION-POINTER`.
The result points to a static, zero-terminated version string. The caller must not free it.
`RMUTILITY.cpy` declares the pointer and the two geometry results for the 64-bit C ABI.
