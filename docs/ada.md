# Ada library

The Ada 2022 library calculates how point masses move under gravity.
Use it for small systems of planets, stars, or test particles.
It is a native port. It does not call the Rust or C library.

## Install and run

Use an Ada 2022 compiler and Alire. The crate is not in the Alire index yet, so `alr with ricemath_nbody` does not work alone. Make a copy of this repository, then in your Alire project run:
```sh
alr with ricemath_nbody --use=<path of the copy>/ada
alr build
```
Without Alire, build the library with `gprbuild -P ada/ricemath_nbody.gpr` in the copy.
Add `with "ada/ricemath_nbody.gpr";` to your project, with the path relative to it.
To build and run the checked example from the repository root, install AUnit, then run:
```sh
gprbuild -j2 -P ada/tests/ricemath_nbody_tests.gpr
./target/ada/bin/nbody_example
./target/ada/bin/run_tests
```

## Types, units, and limits

Instantiate `Ricemath_Nbody.Generic_Real (Long_Float)` as `R`, or use `Float`.
`Float_Instance` and `Long_Float_Instance` supply these two parent instances.
Instantiate the generic children as `V` (Vector), `S` (Stages), `G` (Gravity),
`I` (Invariants), `C` (Composition), `E` (Encounter), `J` (Jacobi), and `L` (Leapfrog).
Add a `with` clause for each generic child. The program below shows the syntax.
`Real` is the selected floating type. `Vector_3` holds three components indexed 1 to 3.
`Real_Array` and `Vector_Array` have caller-selected `Natural` bounds. Arrays belong to the caller.
Lengths use one unit `L`; times use one unit `t`. `Mu = G m` has units `L^3/t^2`.
Positions and softening use `L`; velocities use `L/t`; acceleration uses `L/t^2`.
System arrays have the same nonzero length. Masses are finite and nonnegative.
Zero mass is a test particle. All input components must be finite. Softening is nonnegative.
Force sums cost one operation group per body pair. Use small systems.
`Step_Count` is `Interfaces.Unsigned_32`. Negative `Dt` reverses time.
Read a result payload only when `Kind = Ricemath_Nbody.Ok`.
`State` holds an `Error`: `Invalid_Input` names a bad input; `No_Value` means no valid result.
Use `Ricemath_Nbody.Text (Result.State)` for its message. Arithmetic can overflow.
Vector and stage routines do not validate inputs. Ada arithmetic checks can raise an exception.
Ada floating math can differ in the last bits from Rust; equal bits are not promised.

## Functions

Calls below use the child aliases above. Each example is an Ada expression or procedure call.
For examples, `Mu`, `Pos`, `Vel`, and `Acc` are the arrays in the checked program.
`A = [1.0, 0.0, 0.0]` and `B = [0.0, 1.0, 0.0]` are `Vector_3` values.
`Out_Pos`, `Out_Vel`, `Jpos`, `Jvel`, `Pos_C`, and `Vel_C` are zeroed arrays of the same length.
Keep compensation arrays across calls. A failed integrator can leave a partially advanced state.

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-nbody/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

### Yoshida4
**In plain words:** Moves the bodies forward with a more exact method. You need it when the simple method needs too small a step.
**Call:** `C.Yoshida4 (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Softening : Real; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `C.Yoshida4 (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Yoshida6
**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.
**Call:** `C.Yoshida6 (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Softening : Real; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `C.Yoshida6 (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Triple_Jump6
**In plain words:** Moves the bodies forward with a still more exact method, at more work for each step.
**Call:** `C.Triple_Jump6 (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Softening : Real; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `C.Triple_Jump6 (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Triple_Jump8
**In plain words:** Moves the bodies forward with the most exact method of the triple-jump family, at the most work for each step.
**Call:** `C.Triple_Jump8 (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Softening : Real; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `C.Triple_Jump8 (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Suzuki4
**In plain words:** Moves the bodies forward with a fourth-order method of another family. It takes five force calculations for each step.
**Call:** `C.Suzuki4 (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Softening : Real; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `C.Suzuki4 (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Suzuki6
**In plain words:** Moves the bodies forward with a sixth-order method of the Suzuki family. It takes 25 force calculations for each step.
**Call:** `C.Suzuki6 (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Softening : Real; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `C.Suzuki6 (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Closest_Pair
**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.
**Call:** `E.Closest_Pair (Pos : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** distance L. **Result:** First and Second are zero-based offsets; Values (2) is distance. **Errors:** Invalid_Input for nonfinite positions; No_Value for fewer than two bodies or nonfinite distance. **Example:** `E.Closest_Pair (Pos)`.
### Linear_Closest_Approach
**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.
**Call:** `E.Linear_Closest_Approach (R1, V1, R2, V2 : Vector_3; Dt : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** time t, distance L. **Result:** Values (0) time, Values (1) distance. **Errors:** Invalid_Input for nonfinite inputs or negative Dt; No_Value for nonfinite output. **Example:** `E.Linear_Closest_Approach (A, B, B, A, 1.0)`.
### Linear_Collision_Time
**In plain words:** Tells you when two balls first touch, when you let them fly straight. You get no time when they do not touch.
**Call:** `E.Linear_Collision_Time (R1, V1, R2, V2 : Vector_3; Radius_Sum, Dt : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Radius_Sum L, time t. **Result:** Values (0) time; Present is false if no collision. **Errors:** Invalid_Input for nonfinite inputs, negative radius or Dt; No_Value for nonfinite time. **Example:** `E.Linear_Collision_Time (A, B, B, A, 0.1, 1.0)`.
### Merge_Pair
**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.
**Call:** `E.Merge_Pair (Mu1 : Real; R1, V1 : Vector_3; Mu2 : Real; R2, V2 : Vector_3) return Result`. **Types:** those in the call, from `R` or its child. **Units:** mass L^3/t^2, position L, velocity L/t. **Result:** Values (0 .. 6) mass, position, velocity. **Errors:** Invalid_Input for negative masses or nonfinite inputs; No_Value for zero or nonfinite combined mass. **Example:** `E.Merge_Pair (1.0, A, B, 1.0, B, A)`.
### Changeover_Weight
**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.
**Call:** `E.Changeover_Weight (Radius, R_Crit : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** radii L, weight unitless. **Result:** Values (0). **Errors:** Invalid_Input for nonfinite radii, Radius < 0, or R_Crit <= 0; No_Value for nonfinite output. **Example:** `E.Changeover_Weight (0.5, 1.0)`.
### Changeover_Weight_Derivative
**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.
**Call:** `E.Changeover_Weight_Derivative (Radius, R_Crit : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** radii L, slope 1/L. **Result:** Values (0). **Errors:** Invalid_Input for nonfinite radii, Radius < 0, or R_Crit <= 0; No_Value for nonfinite output. **Example:** `E.Changeover_Weight_Derivative (0.5, 1.0)`.
### Mutual_Hill_Radius
**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.
**Call:** `E.Mutual_Hill_Radius (A1, A2, Mu1, Mu2, Mu_Central : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** axes and radius L, masses L^3/t^2. **Result:** Values (0). **Errors:** Invalid_Input for nonpositive axes or central mass, negative masses, or nonfinite inputs; No_Value for nonfinite output. **Example:** `E.Mutual_Hill_Radius (1.0, 2.0, 0.001, 0.001, 1.0)`.
### Check_Mu
**In plain words:** Checks that masses are finite, nonnegative, and not empty.
**Call:** `G.Check_Mu (Mu : Real_Array) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** returns Error with Ok or Invalid_Input for the stated check. **Example:** `G.Check_Mu (Mu)`.
### Check_Vectors
**In plain words:** Checks vector length and finite components.
**Call:** `G.Check_Vectors (Name : String; V : Vector_Array; N : Natural) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** returns Error with Ok or Invalid_Input for the stated check. **Example:** `G.Check_Vectors ("pos", Pos, Mu'Length)`.
### Check_Len
**In plain words:** Checks an array length.
**Call:** `G.Check_Len (Name : String; Len, N : Natural) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** returns Error with Ok or Invalid_Input for the stated check. **Example:** `G.Check_Len ("acc", Acc'Length, Mu'Length)`.
### Check_Softening
**In plain words:** Checks finite, nonnegative softening.
**Call:** `G.Check_Softening (Softening : Real) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** returns Error with Ok or Invalid_Input for the stated check. **Example:** `G.Check_Softening (0.0)`.
### Check_Finite
**In plain words:** Checks that a scalar is finite.
**Call:** `G.Check_Finite (Name : String; X : Real) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** returns Error with Ok or Invalid_Input for the stated check. **Example:** `G.Check_Finite ("dt", 0.01)`.
### Accelerations
**In plain words:** Tells you how hard gravity pulls on each body, when you know where all the bodies are and how heavy they are. You need it to see the force before you move anything.
**Call:** `G.Accelerations (Mu : Real_Array; Pos : Vector_Array; Softening : Real; Acc : in out Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** L/t^2. **Result:** updated Acc. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `G.Accelerations (Mu, Pos, 0.0, Acc)`.
### Energy
**In plain words:** Tells you the total energy of the system: the motion energy plus the pull energy. You need it to check that a run keeps its energy.
**Call:** `G.Energy (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** G times energy, L^5/t^4. **Result:** Value. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `G.Energy (Mu, Pos, Vel, 0.0)`.
### Hill_Radius
**In plain words:** Tells you the size of the zone in which a body's own pull wins over the central body, at its closest point to the centre.
**Call:** `T.Hill_Radius (A, E, Mu_Body, Mu_Central : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** A and radius L, E unitless, masses L^3/t^2. **Result:** Value. **Errors:** Invalid_Input for A (not finite or not above 0), E (not in 0 to below 1), Mu_Body (not finite or below 0), Mu_Central (not finite or not above 0), checked in this order; No_Value for a result that is not finite. **Example:** `T.Hill_Radius (1.0, 0.0, 0.001, 1.0)`.
### Min_Free_Fall_Time
**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.
**Call:** `T.Min_Free_Fall_Time (Mu : Real_Array; Pos : Vector_Array) return Result`, with `T` an instance of the child `Timescales`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, Pos L, result t. **Result:** Value. **Errors:** Invalid_Input for `mu` (empty, nonfinite or negative) or `pos` (length or nonfinite part); No_Value when no pair has a positive total mass. **Example:** `T.Min_Free_Fall_Time (Mu, Pos)`.
### Min_Crossing_Time
**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.
**Call:** `T.Min_Crossing_Time (Pos, Vel : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Pos L, Vel L/t, result t. **Result:** Value. **Errors:** Invalid_Input for empty or nonfinite `pos`, then bad `vel`; No_Value when no pair has a positive relative speed. **Example:** `T.Min_Crossing_Time (Pos, Vel)`. For the two-body `binary` system in the reference data the value is 0.8.
### Virial_Ratio
**In plain words:** Tells you whether a system is in balance. A value near 1 means balance. You need it to check a start state.
**Call:** `T.Virial_Ratio (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, Pos and Softening L, Vel L/t, ratio unitless. **Result:** Value, `2 K / |W|`. **Errors:** Invalid_Input for `mu`, `pos`, `vel`, `softening`, in that order; No_Value for two bodies at one place with softening 0, or a potential sum not above 0. **Example:** `T.Virial_Ratio (Mu, Pos, Vel, 0.0)`. For the `binary` system the reference value is 1.5625.
### Pair_Semi_Major_Axis
**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.
**Call:** `T.Pair_Semi_Major_Axis (Mu_Pair : Real; Dr, Dv : Vector_3) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu_Pair L^3/t^2, Dr L, Dv L/t, result L. **Result:** Value. **Errors:** Invalid_Input for `mu_pair` (not above 0), `dr` (nonfinite or zero), `dv`; No_Value for a parabolic orbit. **Example:** `T.Pair_Semi_Major_Axis (1.0, A, B)` gives 1.0 (reference row `circular`).
### Pair_Eccentricity
**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.
**Call:** `T.Pair_Eccentricity (Mu_Pair : Real; Dr, Dv : Vector_3) return Result`. **Types:** those in the call, from `R` or its child. **Units:** as `Pair_Semi_Major_Axis`; result unitless. **Result:** Value. **Errors:** the same as `Pair_Semi_Major_Axis`. **Example:** `T.Pair_Eccentricity (1.0, A, B)` gives 0.0 (reference row `circular`).
### Min_Pair_Period
**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.
**Call:** `T.Min_Pair_Period (Mu : Real_Array; Pos, Vel : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, Pos L, Vel L/t, result t. **Result:** Value. **Errors:** Invalid_Input for `mu`, `pos`, `vel`; No_Value when no bound pair has a positive total mass. **Example:** `T.Min_Pair_Period ([1.0, 0.0], Pos, Vel)` gives 2 Pi for a unit circular orbit (reference row `circular`).
### Momentum
**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.
**Call:** `I.Momentum (Mu : Real_Array; Vel : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** G times momentum, L^4/t^3. **Result:** Value (1). **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.Momentum (Mu, Vel)`.
### Angular_Momentum
**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.
**Call:** `I.Angular_Momentum (Mu : Real_Array; Pos, Vel : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** G times angular momentum, L^5/t^3. **Result:** Value (1). **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.Angular_Momentum (Mu, Pos, Vel)`.
### Center_Of_Mass
**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.
**Call:** `I.Center_Of_Mass (Mu : Real_Array; Pos, Vel : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** L and L/t. **Result:** Value (1) position and Value (2) velocity. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.Center_Of_Mass (Mu, Pos, Vel)`.
### To_Center_Of_Mass_Frame
**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.
**Call:** `I.To_Center_Of_Mass_Frame (Mu : Real_Array; Pos, Vel : in out Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** L and L/t. **Result:** updated Pos and Vel. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.To_Center_Of_Mass_Frame (Mu, Pos, Vel)`.
### Moment_Of_Inertia
**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.
**Call:** `I.Moment_Of_Inertia (Mu : Real_Array; Pos : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** G times inertia, L^5/t^2. **Result:** Scalar. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.Moment_Of_Inertia (Mu, Pos)`.
### Moment_Of_Inertia_Rate
**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.
**Call:** `I.Moment_Of_Inertia_Rate (Mu : Real_Array; Pos, Vel : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** G times inertia rate, L^5/t^3. **Result:** Scalar. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.Moment_Of_Inertia_Rate (Mu, Pos, Vel)`.
### Inertia_Tensor
**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.
**Call:** `I.Inertia_Tensor (Mu : Real_Array; Pos : Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** G times inertia, L^5/t^2. **Result:** Value (1 .. 3) tensor rows. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; zero total mass gives No_Value for centre and inertia; overflow is unchecked. **Example:** `I.Inertia_Tensor (Mu, Pos)`.
### To_Jacobi
**In plain words:** Describes each body relative to the group of bodies before it. You need it for systems such as a star with planets.
**Call:** `J.To_Jacobi (Mu : Real_Array; Pos, Vel : Vector_Array; Out_Pos, Out_Vel : in out Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Out_Pos and Out_Vel; first entry is the mass centre. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; first mass must be positive; No_Value for nonfinite results or inner failures. **Example:** `J.To_Jacobi (Mu, Pos, Vel, Out_Pos, Out_Vel)`.
### From_Jacobi
**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.
**Call:** `J.From_Jacobi (Mu : Real_Array; Pos, Vel : Vector_Array; Out_Pos, Out_Vel : in out Vector_Array) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Out_Pos and Out_Vel in inertial coordinates. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; first mass must be positive; No_Value for nonfinite results or inner failures. **Example:** `J.From_Jacobi (Mu, Jpos, Jvel, Out_Pos, Out_Vel)`.
### Kepler_Drift
**In plain words:** Tells you where two bodies are after some time, when only their own pull counts. You need it for a body on an orbit.
**Call:** `J.Kepler_Drift (Gm : Real; Pos, Vel : Vector_3; Dt : Real) return Drift_Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** Pos and Vel. **Errors:** Invalid_Input for nonpositive Gm, zero position, or nonfinite inputs; No_Value after 50 failed Newton updates or nonfinite output. **Example:** `J.Kepler_Drift (1.0, A, B, 0.01)`.
### Wisdom_Holman
**In plain words:** Moves a system with one heavy body and light bodies on orbits forward in time, and it takes big steps. You need it for planets around a star.
**Call:** `J.Wisdom_Holman (Mu : Real_Array; Pos, Vel : in out Vector_Array; Acc : in out Vector_Array; Jpos, Jvel : in out Vector_Array; Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses; first mass must be positive; No_Value for nonfinite results or inner failures. **Example:** `J.Wisdom_Holman (Mu, Pos, Vel, Acc, Jpos, Jvel, 0.01, 1)`.
### Leapfrog_Kdk
**In plain words:** Moves the bodies forward in time with a simple, steady method. You need it for a run where you want few force calculations. It kicks, drifts, then kicks again.
**Call:** `L.Leapfrog_Kdk (Mu : Real_Array; Pos, Vel, Acc : in out Vector_Array; Softening, Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `L.Leapfrog_Kdk (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Leapfrog_Dkd
**In plain words:** Moves the bodies forward in time with a simple, steady method. It drifts, kicks, then drifts again. Pick it when you want that order of work.
**Call:** `L.Leapfrog_Dkd (Mu : Real_Array; Pos, Vel, Acc : in out Vector_Array; Softening, Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `L.Leapfrog_Dkd (Mu, Pos, Vel, Acc, 0.0, 0.01, 1)`.
### Leapfrog_Kdk_Compensated
**In plain words:** Moves the bodies forward like `leapfrog_kdk`, and it cuts the small rounding loss in long runs. You need it for very many steps.
**Call:** `L.Leapfrog_Kdk_Compensated (Mu : Real_Array; Pos, Vel, Acc, Pos_C, Vel_C : in out Vector_Array; Softening, Dt : Real; Steps : Step_Count) return Result`. **Types:** those in the call, from `R` or its child. **Units:** Mu L^3/t^2, positions L, velocities L/t, Dt t. **Result:** updated Pos and Vel; Acc is work space. **Errors:** Invalid_Input for bad lengths, nonfinite inputs, or negative masses or softening; No_Value for singular pairs or nonfinite force results. **Example:** `L.Leapfrog_Kdk_Compensated (Mu, Pos, Vel, Acc, Pos_C, Vel_C, 0.0, 0.01, 1)`.
### Kick
**In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method.
**Call:** `S.Kick (Vel : in out Vector_Array; Acc : Vector_Array; H : Real)`. **Types:** those in the call, from `R` or its child. **Units:** H t, Vel L/t, Acc L/t^2. **Result:** updated first array. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `S.Kick (Vel, Acc, 0.5);`.
### Drift
**In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method.
**Call:** `S.Drift (Pos : in out Vector_Array; Vel : Vector_Array; H : Real)`. **Types:** those in the call, from `R` or its child. **Units:** H t, Pos L, Vel L/t. **Result:** updated first array. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `S.Drift (Pos, Vel, 0.01);`.
### Add
**In plain words:** Adds two vectors of three numbers. You need it for your own step code, when you want the same rounding as the library.
**Call:** `V.Add (A, B : Vector_3) return Vector_3`. **Types:** those in the call, from `R` or its child. **Units:** input units. **Result:** return value. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `V.Add (A, B)`.
### Sub
**In plain words:** Subtracts two vectors.
**Call:** `V.Sub (A, B : Vector_3) return Vector_3`. **Types:** those in the call, from `R` or its child. **Units:** input units. **Result:** return value. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `V.Sub (A, B)`.
### Scale
**In plain words:** Multiplies a vector by a scalar.
**Call:** `V.Scale (S : Real; A : Vector_3) return Vector_3`. **Types:** those in the call, from `R` or its child. **Units:** scalar times input units. **Result:** return value. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `V.Scale (2.0, A)`.
### Dot
**In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another.
**Call:** `V.Dot (A, B : Vector_3) return Real`. **Types:** those in the call, from `R` or its child. **Units:** input units multiplied. **Result:** return value. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `V.Dot (A, B)`.
### Cross
**In plain words:** Gives the vector product.
**Call:** `V.Cross (A, B : Vector_3) return Vector_3`. **Types:** those in the call, from `R` or its child. **Units:** input units multiplied. **Result:** return value. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `V.Cross (A, B)`.
### Norm
**In plain words:** Gives the length of a vector. You need it for a distance or a speed.
**Call:** `V.Norm (A : Vector_3) return Real`. **Types:** those in the call, from `R` or its child. **Units:** input units. **Result:** return value. **Errors:** unchecked; nonfinite values propagate; arithmetic checks can raise. **Example:** `V.Norm (A)`.
### Accelerations_Tiled_Nhp07
**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor.
**Call:** `Tiled.Accelerations_Tiled_Nhp07 (Mu : Real_Array; Pos : Vector_Array; Softening : Real; Tile : Natural; Acc : in out Vector_Array) return Result`, in the child package `Tiled` of `R`. **Units:** L/t^2. **Inputs:** `mu`: the mass of each body times `G`. Each is finite and at least 0. `pos`: the position of each body. `softening`: a length, finite and at least 0. `tile`: the number of bodies in one block. It is at least 1. `acc`: the result, one triple for each body. **Result:** The pull on each body, in length per time². It agrees with [accelerations](#accelerations) to the rounding of the sums. **Errors:** A list has the wrong length. A value is not finite. `mu` or `softening` is negative. `tile` is 0. Two bodies sit at the same place and `softening` is 0. **Example:** see the other functions of the group.
### Accelerations_Tree_Bh86
**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error.
**Call:** `Tree.Accelerations_Tree_Bh86 (Mu : Real_Array; Pos : Vector_Array; Softening : Real; Theta : Real; Nodes : in out Node_Array; Order : in out Index_Array; Acc : in out Vector_Array) return Result`, in the child package `Tree` of `R`. **Units:** L/t^2. **Inputs:** `mu`: the mass of each body times `G`. Each is finite and at least 0. `pos`: the position of each body. `softening`: a length, finite and at least 0. `theta`: the opening angle. It is finite and at least 0. With 0 no lump is used and the result is the exact sum. `acc`: the result, one triple for each body. **Result:** The pull on each body, in length per time². **Errors:** A list has the wrong length. A value is not finite. `mu` or `softening` is negative. `theta` is not finite or is negative. Two bodies sit at the same place and `softening` is 0. **Example:** see the other functions of the group.
### Hybrid_C99
**In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings.
**Call:** `Hybrid.Hybrid_C99 (Mu : Real_Array; Pos, Vel : in out Vector_Array; R_Crit : Real_Array; Q, V : in out Vector_Array; Close : in out Flag_Array; Dt : Real; Steps : Step_Count; Substeps : Sub_Count) return Result`, in the child package `Hybrid` of `R`. `Q`, `V` and `Close` are work memory with one entry for each body. **Inputs:** `mu`: the mass of each body times `G`. Body 1 is the central body and is above 0. `pos`, `vel`: the state of each body, changed in place. `r_crit`: one radius for each body: a pair that comes closer than this is treated with fine steps. A few Hill radii is usual. `dt`: the step, in time units. It may be negative. `steps`: the number of steps, from 0 up. `substeps`: the number of fine steps for a close pair, from 1 to 65535. **Result:** `pos` and `vel` hold the state after `steps` steps. **Errors:** A list has the wrong length. A value is not finite. `mu` has a negative value, or the central mass is not above 0. `r_crit` is not above 0. `substeps` is out of range. A Kepler step does not converge. **Example:** see the other functions of the group.
### Hybrid_Dll98
**In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth.
**Call:** `Hybrid.Hybrid_Dll98 (Mu : Real_Array; Pos, Vel : in out Vector_Array; R_Crit : Real_Array; Q, V : in out Vector_Array; Close : in out Flag_Array; Dt : Real; Steps : Step_Count; Nest : Shells) return Result`, in the child package `Hybrid` of `R`. **Inputs:** `mu`, `pos`, `vel`, `r_crit`, `dt`, `steps`: as for [hybrid_c99](#hybrid_c99). `levels`: the number of shells, from 0 to 8. `substeps`: the number of finer steps in each level, at least 1. `ratio`: the ratio of the radii of two shells, above 0 and below 1. **Result:** `pos` and `vel` hold the state after `steps` steps. **Errors:** The same as for [hybrid_c99](#hybrid_c99). Also `levels` above 8, `substeps` below 1, or `ratio` outside the range. **Example:** see the other functions of the group.
### Henon_Units_Hm86
**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.
**Call:** `Units.Henon_Units_Hm86 (Total_Mass, Virial_Radius, G : Real) return Result`, in the child package `Units` of `R`. The field `Units` of the result holds the unit system. **Inputs:** `total_mass`: the total mass. It is finite and above 0. `virial_radius`: the length of one length unit. It is finite and above 0. `g`: the gravity constant in your units. It is finite and above 0. **Result:** Three numbers: the length unit, the mass unit and the time unit. The time is `sqrt(length³ / (g mass))`. **Errors:** A value is not finite or is not above 0, or the time is not finite. **Example:** see the other functions of the group.
### To_Henon_Hm86
**In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size.
**Call:** `Units.To_Henon_Hm86 (Mu : in out Real_Array; Pos, Vel : in out Vector_Array) return Result`, in the child package `Units` of `R`. **Inputs:** `mu`, `pos`, `vel`: the system, changed in place. The total of `mu` is above 0 and the system is bound (its energy is below 0). **Result:** The scaled state, and three numbers: the old length unit, the old mass unit and the old time unit. **Errors:** A value is not finite, `mu` has a negative value or its total is 0, two bodies sit at the same place, or the energy is not below 0. **Example:** see the other functions of the group.
### To_Physical
**In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds.
**Call:** `Units.To_Physical (U : Unit_System; Pos, Vel : in out Vector_Array) return Result`, in the child package `Units` of `R`. **Inputs:** `length`, `mass`, `time`: the sizes of the base units. Each is finite and above 0. `pos`, `vel`: the state, changed in place. **Result:** `pos` times `length`, and `vel` times `length / time`. **Errors:** A size is not finite or is not above 0, or a result is not finite. **Example:** see the other functions of the group.
### From_Physical
**In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds.
**Call:** `Units.From_Physical (U : Unit_System; Pos, Vel : in out Vector_Array) return Result`, in the child package `Units` of `R`. **Inputs:** `length`, `mass`, `time`: the sizes of the base units. Each is finite and above 0. `pos`, `vel`: the state, changed in place. **Result:** `pos` over `length`, and `vel` over `length / time`. **Errors:** A size is not finite or is not above 0, or a result is not finite. **Example:** see the other functions of the group.
### Version
**In plain words:** Gives the library version.
**Call:** `R.Version return String`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** none. **Example:** `R.Version`.
### Invalid
**In plain words:** Builds an error for a bad input.
**Call:** `Ricemath_Nbody.Invalid (Name, Reason : String) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** requires one-based strings shorter than 1000 characters. **Example:** `Ricemath_Nbody.Invalid ("mu", "negative")`.
### No_Value_Error
**In plain words:** Builds an error for a missing result.
**Call:** `Ricemath_Nbody.No_Value_Error (Reason : String) return Error`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** requires one-based strings shorter than 1000 characters. **Example:** `Ricemath_Nbody.No_Value_Error ("zero mass")`.
### Text
**In plain words:** Gives the error message.
**Call:** `Ricemath_Nbody.Text (E : Error) return String`. **Types:** those in the call, from `R` or its child. **Units:** none. **Result:** return value. **Errors:** none. **Example:** `Ricemath_Nbody.Text (G.Energy (Mu, Pos, Vel, 0.0).State)`.

## Checked example
<!-- example code -->
```ada
with Ada.Text_IO;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;
with Ricemath_Nbody.Generic_Real.Leapfrog;

procedure Nbody_Example is
   package R is new Ricemath_Nbody.Generic_Real (Long_Float);
   package G is new R.Gravity;
   package S is new R.Stages;
   package L is new R.Leapfrog;
   Mu  : constant R.Real_Array := [1.0, 0.0];
   Pos : R.Vector_Array := [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
   Vel : R.Vector_Array := [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
   Acc : R.Vector_Array (0 .. 1);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   use type Ricemath_Nbody.Status_Kind;
begin
   if G.Accelerations (Mu, Pos, 0.0, Acc).Kind /= Ricemath_Nbody.Ok then
      raise Program_Error;
   end if;
   S.Kick (Vel, Acc, 0.5);
   Ada.Text_IO.Put ("vx = ");
   Numbers.Put (Vel (1) (1), Fore => 1, Aft => 2, Exp => 0);
   Ada.Text_IO.New_Line;
   Ada.Text_IO.Put_Line
     ("energy: " & Ricemath_Nbody.Status_Kind'Image
        (G.Energy (Mu, Pos, Vel, 0.0).Kind));
   Ada.Text_IO.Put_Line
     ("step: " & Ricemath_Nbody.Status_Kind'Image
        (L.Leapfrog_Kdk (Mu, Pos, Vel, Acc, 0.0, 0.01, 1).Kind));
   Ada.Text_IO.Put_Line
     (Ricemath_Nbody.Text (G.Accelerations (Mu, Pos, -1.0, Acc).State));
end Nbody_Example;
```
<!-- example output -->
```text
vx = -0.50
energy: OK
step: OK
invalid input softening: must be at least 0
```
## Release notes

0.1.1: Native Ada 2022 vectors, stages, gravity, invariants, compositions,
encounters, Jacobi coordinates, Kepler drift, Wisdom-Holman, and leapfrog.
The Ada time-scale and pair-orbit measures (`Hill_Radius`, `Min_Free_Fall_Time`, `Min_Crossing_Time`, `Virial_Ratio`, `Pair_Semi_Major_Axis`, `Pair_Eccentricity`, `Min_Pair_Period`) are in the package `Timescales`.

## Numbers with an uncertainty

Read the [guide page on numbers with an uncertainty](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

This section is optional. Plain calls do not change: same arguments, same result, same errors.

A measured number is `(Value, Std_Dev)`. For an uncertain call, give one measured number for each input, in the order of the plain function. The functions `Changeover_Weight`, `Changeover_Weight_Derivative`, `Hill_Radius` (in `Timescales`), `Mutual_Hill_Radius` and `Henon_Units_Hm86` have an overload with the same name. A std_dev of 0 is an exact input. The std_dev has the unit of its input. The uncertain call needs the C library of this project at link time (`-lricemath_nbody_capi`).

```ada
package R is new Ricemath_Nbody.Generic_Real (Long_Float);
package E is new R.Encounter;

--  Plain call.
Plain : constant E.Result := E.Changeover_Weight (0.5, 1.0);

--  Uncertain call: r = 0.5 +/- 0.01, r_crit = 1.0 +/- 0.02.
Meas  : constant E.Result_U :=
  E.Changeover_Weight ((0.5, 0.01), (1.0, 0.02));
--  Meas.Output.Value, Meas.Output.Std_Dev, Meas.Output.Gradient (0 .. 1)
```

The value of the uncertain result has the same bits as the plain result. A std_dev that is negative, infinite or NaN gives `Invalid_Input` with the name `std_dev`. A nominal value out of range gives the same error as the plain call.

### How to read the note

`Meas.Output.Note` is `No_Note`, `Near_Limit` or `Unavailable`. `Near_Limit` means that an input is within 2 standard deviations of its limit: the result is complete and the status is `Ok`. `Meas.Output.Input` is the position of the input, counted from zero. `R.Image (Meas.Output)` gives the text of the note, empty when there is none. `R.Value_Of (Meas.Output)` gives the value and raises `R.Unavailable_Output` when the output is unavailable. Read the note after every call.

### Image

Call: `R.Image (Item)` returns a String.
Types: `Item` is a `Measured_Out`.
Units: none; the text has no unit.
Result: the text of the note, for example `near_limit: input 0`, or an empty string when there is no note.
Errors: none.
Example: `Ada.Text_IO.Put_Line (R.Image (Meas.Output));`

### Value_Of

Call: `R.Value_Of (Item)` returns a Real.
Types: `Item` is a `Measured_Out`.
Units: the unit of the output.
Result: the value of the output.
Errors: raises `R.Unavailable_Output` when the note is `Unavailable`.
Example: `V : constant Long_Float := R.Value_Of (Meas.Output);`

### Propagate

Call: `R.Propagate (Id, Values, Std_Devs, Corr, Outputs, Status)` calls the C function with the ending `_propagate`. The uncertain overloads use it; most programs do not call it.
Types: `Id` is a `Function_Id`; the other inputs are `Real_Array`; `Outputs` is a `Measured_Outs`.
Units: each std_dev has the unit of its input.
Result: `Outputs` and `Status` (0 is success, otherwise the status of the C library).
Errors: status 6 for a bad std_dev, 7 for a bad correlation matrix and 8 when the only output is unavailable.
Example: `R.Propagate (R.Changeover_Weight_Id, [0.5, 1.0], [0.01, 0.02], [], Outs, St);`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
