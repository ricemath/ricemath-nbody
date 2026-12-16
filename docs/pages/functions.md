# ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb)

## In plain words

`ricemath-nbody` is a library that works out how bodies move when they pull on each other with gravity. You give it the mass, position and speed of each body. It tells you where they go next. Astronomers use it for planets, stars and star clusters. People who write games or teach physics use it too. For example, you can start with a star and two planets, and see their orbits for a thousand years. The library also checks that the answer stays honest: it can measure the total energy and the total push of the system.

## Words to know

- **Body**: one object in the system, such as a star or a planet.
- **`mu`**: the mass of a body times the gravity constant `G`. The library uses `mu` and not the plain mass.
- **Softening**: a small length added to each distance. It stops the pull from growing without limit when two bodies come very close.
- **Step**: one small jump forward in time. A run is many steps.
- **Order**: how fast the error falls when you use smaller steps. A higher order is more exact.
- **Leapfrog**: a simple method to move bodies in time. It kicks the speed, then drifts the position.
- **Kick**: a change of velocity from the pull of the other bodies.
- **Drift**: a change of position from the present velocity.
- **Balance point (centre of mass)**: the average place of all the mass.
- **Momentum**: mass times velocity. The total stays the same in a closed system.
- **Angular momentum**: the amount of spin. The total stays the same in a closed system.
- **Energy**: the sum of the motion energy and the pull energy. It stays the same in a closed system.
- **Jacobi coordinates**: a way to describe each body relative to the balance point of the bodies before it.
- **Semi-major axis**: the size of an orbit.
- **Eccentricity**: how stretched an orbit is. 0 is a circle. Near 1 is a long thin shape.
- **Hill radius**: the size of the zone around a body in which its pull wins over the central body.
- **Virial ratio**: a number that tells if a system is in balance.
- **Symplectic**: a kind of method that keeps the energy error small over very long runs.

## Forces and energy

### accelerations_tiled_nhp07

**In plain words:** Gives the same pull of gravity on each body as `accelerations`, but works through the bodies in small blocks. You choose the size of a block.

**Inputs:** as for `accelerations`, and `tile`, the number of bodies in a block (at least 1). This function is in the Rust crate only.

### accelerations

**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.

**Result:** The pull on each body, written into `acc`, in length per time².

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0.

**Method:** Adds up the pull of every other body on each body, pair by pair.

### energy

**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.

**Result:** One number: the total energy times `G`, in length⁵ per time⁴. It is not in mass units.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0.

**Method:** Adds the motion energy of each body to the pull energy of each pair.

## Conserved quantities and the centre-of-mass frame

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit.

**Method:** Adds the mass times the velocity of every body.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit.

**Method:** Adds the mass times the cross product of position and velocity of every body.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Two triples: the balance point, then its velocity.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0.

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.

**Result:** Nothing is returned. `pos` and `vel` hold the shifted values.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Subtracts the balance point from each position and its velocity from each velocity.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** One number, in length⁵ per time².

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Adds the mass times the squared distance from the balance point.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** One number, in length⁵ per time³.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** A 3 by 3 table, in length⁵ per time².

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Builds the table from the offsets of the bodies from the balance point.

## Moving bodies forward in time

### leapfrog_kdk

**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Kick-drift-kick leapfrog: second order, one force calculation for each step.

### leapfrog_dkd

**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Drift-kick-drift leapfrog: second order, one force calculation for each step.

### leapfrog_kdk_compensated

**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `corr`: two work lists of one `[x, y, z]` triple for each body. They hold the rounding loss. Start them at 0 and keep them between calls.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos`, `vel` and `corr` hold the new state.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result. A `corr` list has the wrong length or a value that is not finite.

**Method:** Kick-drift-kick leapfrog that keeps a running correction for each sum.

### yoshida4

**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Fourth-order triple-jump composition of the drift-kick-drift leapfrog.

### triple_jump6

**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Sixth-order triple-jump composition built on `yoshida4`.

### triple_jump8

**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Eighth-order triple-jump composition built on `triple_jump6`.

### suzuki4

**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Fourth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

### suzuki6

**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value. `softening` is negative. Two bodies sit at the same place and `softening` is 0. A force is not finite. After an error the lists may hold a part-way result.

**Method:** Sixth-order Suzuki fractal composition of the drift-kick-drift leapfrog.

## Jacobi coordinates and orbit steps

### to_jacobi

**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.
- `out_pos`: a work list for the result, one triple for each body. `out_vel`: the same for velocity.

**Result:** Nothing is returned. `out_pos` and `out_vel` hold the new coordinates. Entry 0 is the balance point of the whole system.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite.

**Method:** Builds each coordinate from the balance point of the earlier bodies.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities.
- `out_pos`: a work list for the result, one triple for each body. `out_vel`: the same for velocity.

**Result:** Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite.

**Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

### kepler_drift

**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.

**Inputs:**
- `gm`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `pos`: the start position of one body relative to the other. It is finite and not all zero.
- `vel`: the start relative velocity. It is finite.
- `dt`: the time to move on, in time units. It is finite. It may be negative.

**Result:** Two triples: the new relative position and the new relative velocity.

**It fails when:** `gm` is not above 0, or a value is not finite, or `pos` is zero. The solver does not converge in 50 steps, or the result is too big for the type.

**Method:** Solves the universal Kepler equation with Newton steps and applies the f and g functions.

### wisdom_holman

**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.
- `acc`: a work list of one `[x, y, z]` triple for each body. The function writes into it. Its start values do not matter.
- `jpos`, `jvel`: work lists for Jacobi positions and velocities, one triple for each body.
- `dt`: the length of one time step, in time units. It is finite. It may be 0 or negative.
- `steps`: how many steps to take, a whole number from 0 up.

**Result:** Nothing is returned. `pos` and `vel` hold the state after the steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite. The lists may hold a part-way result.

**Method:** Kick-drift-kick splitting: orbit steps by `kepler_drift`, small pulls between the bodies as kicks.

## Close encounters

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Inputs:**
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least two bodies.

**Result:** The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

**It fails when:** A value is not finite, or there are fewer than two bodies, or the distance is not finite.

**Method:** Compares the squared distance of every pair.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Inputs:**
- `r1`, `r2`: the positions of the two bodies. Each is finite.
- `v1`, `v2`: their velocities. Each is finite.
- `dt`: the length of time to look at. It is finite and at least 0.

**Result:** Two numbers: the time of the closest pass, and the distance then.

**It fails when:** A value is not finite, `dt` is below 0, or the result is not finite.

**Method:** Finds the minimum of the distance on a straight path, within the time window.

### linear_collision_time

**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.

**Inputs:**
- `r1`, `r2`: the positions of the centres. Each is finite.
- `v1`, `v2`: their velocities. Each is finite.
- `radius_sum`: the sum of the two radii. It is finite and at least 0.
- `dt`: the length of time to look at. It is finite and at least 0.

**Result:** The time of the first touch, or no value (`None`) when they do not touch within `dt`.

**It fails when:** A value is not finite, `radius_sum` or `dt` is below 0, or the time is not finite.

**Method:** Solves the quadratic equation for the distance between the centres on a straight path.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Inputs:**
- `mu1`, `mu2`: the mass of each body times `G`. Each is finite and at least 0. At least one is above 0.
- `r1`, `r2`: the positions. Each is finite.
- `v1`, `v2`: the velocities. Each is finite.

**Result:** Three values: the joined mass times `G`, the new position and the new velocity.

**It fails when:** A value is not finite, a mass is below 0, or both masses are 0.

**Method:** Takes the mass-weighted average of the positions and of the velocities.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Inputs:**
- `r`: the distance between the bodies. It is finite and at least 0.
- `r_crit`: the distance where the weight reaches 1. It is finite and above 0.

**Result:** One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

**It fails when:** A value is not finite, `r` is below 0, or `r_crit` is not above 0.

**Method:** Uses a smooth polynomial of the fifth degree between the two distances.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Inputs:**
- `r`: the distance between the bodies. It is finite and at least 0.
- `r_crit`: the distance where the weight reaches 1. It is finite and above 0.

**Result:** One number: the slope, per length unit.

**It fails when:** A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite.

**Method:** Takes the exact slope of the same polynomial.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Inputs:**
- `a1`, `a2`: the orbit sizes (semi-major axes) of the two bodies. Each is finite and above 0.
- `mu1`, `mu2`: the mass of each body times `G`. Each is finite and at least 0.
- `mu_central`: the mass of the central body times `G`. It is finite and above 0.

**Result:** One length.

**It fails when:** A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite.

**Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

## Time scales and orbit measures

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** One time. It is 0 when two bodies sit at the same place.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite.

**Method:** Takes the smallest pair time over all pairs with mass.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Inputs:**
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least one body.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `pos`.

**Result:** One time.

**It fails when:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference.

**Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

### hill_radius

**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.

**Inputs:**
- `a`: the orbit size (semi-major axis). It is finite and above 0.
- `e`: the orbit shape (eccentricity). It is finite, at least 0 and below 1.
- `mu_body`: the body mass times `G`. It is finite and at least 0.
- `mu_central`: the central mass times `G`. It is finite and above 0.

**Result:** One length. It is 0 for a body with no mass.

**It fails when:** A value is not finite, or one is outside its range.

**Method:** Uses the closest distance `a * (1 - e)` times the cube root of the mass ratio over three.

### virial_ratio

**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.
- `softening`: a small length that keeps close pairs from giving huge forces. It is finite and at least 0. Use the same value for the whole run.

**Result:** One number without unit.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. Two bodies sit at the same place and `softening` is 0, or the pull energy is not above 0.

**Method:** Divides twice the motion energy by the size of the pull energy.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Inputs:**
- `mu_pair`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `dr`: the relative position of the two bodies. It is finite and not all zero.
- `dv`: the relative velocity. It is finite.

**Result:** One length. It is positive for a bound pair and negative for a free pair.

**It fails when:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite.

**Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Inputs:**
- `mu_pair`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `dr`: the relative position of the two bodies. It is finite and not all zero.
- `dv`: the relative velocity. It is finite.

**Result:** One number without unit.

**It fails when:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero.

**Method:** Takes the length of the eccentricity vector of the pair.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** One time.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass.

**Method:** Computes the Kepler period of each bound pair and keeps the smallest.

Every function takes `f32` or `f64` numbers. A failure returns an `Error`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
