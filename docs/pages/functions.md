# ricemath-nbody

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

## In plain words

`ricemath-nbody` works out how bodies move when gravity pulls them together. You give it the mass, position and speed of each body, and it tells you where they go next.

**What you can do with it:**
- Find the pull of [gravity](https://en.wikipedia.org/wiki/Gravity) on each body with [accelerations](#accelerations), and the total energy with [energy](#energy).
- Move a system forward in time with the [leapfrog](https://en.wikipedia.org/wiki/Leapfrog_integration) method ([leapfrog_kdk](#leapfrog_kdk)), or with a more exact method such as [yoshida4](#yoshida4), [triple_jump6](#triple_jump6) or [suzuki4](#suzuki4).
- Follow planets around a star with big <abbr title="a step is one small jump forward in time; a run is many steps">time steps</abbr>, with [wisdom_holman](#wisdom_holman).
- Check that a run stays honest: the total [energy](https://en.wikipedia.org/wiki/Conservation_of_energy), [momentum](https://en.wikipedia.org/wiki/Momentum) and [angular momentum](https://en.wikipedia.org/wiki/Angular_momentum) must not drift ([energy](#energy), [momentum](#momentum), [angular_momentum](#angular_momentum)).
- Move a system so that its <abbr title="the average place of all the mass, also called the centre of mass">balance point</abbr> sits at the origin, with [to_center_of_mass_frame](#to_center_of_mass_frame).
- Find close meetings: [closest_pair](#closest_pair), [linear_collision_time](#linear_collision_time), and join two bodies with [merge_pair](#merge_pair).
- Choose a safe time step from the shortest time scale: [min_free_fall_time](#min_free_fall_time), [min_crossing_time](#min_crossing_time) or [min_pair_period](#min_pair_period).
- Describe an orbit: its [semi-major axis](https://en.wikipedia.org/wiki/Semi-major_axis) ([pair_semi_major_axis](#pair_semi_major_axis)), its [eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity) ([pair_eccentricity](#pair_eccentricity)), its [Hill radius](https://en.wikipedia.org/wiki/Hill_sphere) ([hill_radius](#hill_radius)) and the [virial ratio](https://en.wikipedia.org/wiki/Virial_theorem) of a system ([virial_ratio](#virial_ratio)).

**Who uses it:**
- Astronomers who follow planets, moons or stars for millions of orbits and need the orbits to stay stable in the model.
- Researchers of star clusters, who follow thousands of stars that all pull on each other.
- Physics teachers and students who want to see energy and momentum stay constant in a three-body system.
- Developers of games and simulations who need orbits that look right.
- Students of numerical methods who compare methods of order 2, 4, 6 and 8 on the same problem.

**Main topics:**
- [N-body problem](https://en.wikipedia.org/wiki/N-body_problem): find the motion of many bodies that pull on each other. This is the aim of the whole library.
- [Newton's law of universal gravitation](https://en.wikipedia.org/wiki/Newton%27s_law_of_universal_gravitation): every pair of bodies pulls with a force that falls with the square of the distance.
- [Symplectic integrator](https://en.wikipedia.org/wiki/Symplectic_integrator): a time-stepping method that keeps the energy error small over very long runs. The leapfrog, Yoshida, triple-jump and Suzuki methods are of this kind.
- [Leapfrog integration](https://en.wikipedia.org/wiki/Leapfrog_integration): the simple second-order method that the other methods build on.
- [Conservation of energy](https://en.wikipedia.org/wiki/Conservation_of_energy), [momentum](https://en.wikipedia.org/wiki/Momentum) and [angular momentum](https://en.wikipedia.org/wiki/Angular_momentum): three totals that stay constant in a closed system. You use them to check a run.
- [Jacobi coordinates](https://en.wikipedia.org/wiki/Jacobi_coordinates): positions measured from the balance point of the bodies before each one. They suit a star with planets.
- [Two-body problem](https://en.wikipedia.org/wiki/Two-body_problem): the orbit of one pair has an exact solution, and [kepler_drift](#kepler_drift) uses it.
- [Hill sphere](https://en.wikipedia.org/wiki/Hill_sphere): the zone in which a body's own pull wins over the pull of the central body.
- [Virial theorem](https://en.wikipedia.org/wiki/Virial_theorem): a relation between the motion energy and the pull energy of a system in balance.

The library takes `mu = G m`, the <abbr title="the mass of a body times the gravity constant G; the library uses it in place of the plain mass">gravitational parameter</abbr>, in place of the plain mass. A <abbr title="a small length added to each distance, so that the pull does not grow without limit when two bodies come very close">softening</abbr> of 0 gives the exact pull.

**A small example.** A heavy body (`mu = 1`) sits at the origin. A light <abbr title="a body with mu = 0: it feels the pull of the others and pulls on none of them">test particle</abbr> (`mu = 0`) sits 2 length units away. The pull on the test particle is 1 / 2² = 0.25, toward the heavy body:

```rust
use ricemath_nbody::accelerations;
let mu = [1.0_f64, 0.0];                       // mass times the gravity constant G
let pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]];  // positions: 2 apart on the x axis
let mut acc = [[0.0; 3]; 2];
accelerations(&mu, &pos, 0.0, &mut acc).unwrap();
assert_eq!(acc[1], [-0.25, 0.0, 0.0]);         // pull of 1 / 2², toward the heavy body
```

The Fortran module has every function on this page as `rm_<name>` (for example `rm_suzuki4`), with the arguments in the same order and a last argument `status`. The [Fortran page](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) gives the units, the errors and an example with its output for each of them.

For scalar numeric inputs, `name` takes `f64`; `name_f32` takes `f32` and rounds its result one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when its listed formula uses only exact arithmetic and fits the supported range. A 64-bit integer that `f64` cannot hold is an error. For example, `hill_radius(2.0, 0.5, 3.0, 1000.0)` returns an `f64`, `hill_radius_f32(2.0, 0.5, 3.0, 1000.0)` returns an `f32`, `hill_radius_u(2.0, 0.5, 3.0, 1000.0)` returns the measured-number form, and `hill_radius_ratio(2, (1, 2), 3, 1000)` returns the exact ratio `Fraction(1, 2)`. The full list of available forms is `docs/number-forms.tsv`.

## Words to know

- **Body**: one object in the system, such as a star or a planet.
- **[`mu`](https://en.wikipedia.org/wiki/Standard_gravitational_parameter)**: the mass of a body times the [gravity constant](https://en.wikipedia.org/wiki/Gravitational_constant) `G`. The library uses `mu` and not the plain mass.
- **Test particle**: a body with `mu = 0`. It feels the pull of the others and pulls on none of them.
- **Softening**: a small length added to each distance. It stops the pull from growing without limit when two bodies come very close. The library uses the Plummer form `sqrt(r² + softening²)`.
- **Step**: one small jump forward in time. A run is many steps.
- **[Order](https://en.wikipedia.org/wiki/Order_of_accuracy)**: how fast the error falls when you use smaller steps. A higher order is more exact.
- **[Leapfrog](https://en.wikipedia.org/wiki/Leapfrog_integration)**: a simple method to move bodies in time. It kicks the speed, then drifts the position.
- **Kick**: a change of velocity from the pull of the other bodies.
- **Drift**: a change of position from the present velocity.
- **[Balance point (centre of mass)](https://en.wikipedia.org/wiki/Center_of_mass)**: the average place of all the mass.
- **[Momentum](https://en.wikipedia.org/wiki/Momentum)**: mass times velocity. The total stays the same in a closed system.
- **[Angular momentum](https://en.wikipedia.org/wiki/Angular_momentum)**: the amount of spin. The total stays the same in a closed system.
- **[Energy](https://en.wikipedia.org/wiki/Conservation_of_energy)**: the sum of the motion energy and the pull energy. It stays the same in a closed system.
- **[Jacobi coordinates](https://en.wikipedia.org/wiki/Jacobi_coordinates)**: a way to describe each body relative to the balance point of the bodies before it.
- **[Semi-major axis](https://en.wikipedia.org/wiki/Semi-major_axis)**: the size of an orbit. It is half of the long width of the ellipse.
- **[Eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity)**: how stretched an orbit is. 0 is a circle. Near 1 is a long thin shape.
- **[Hill radius](https://en.wikipedia.org/wiki/Hill_sphere)**: the size of the zone around a body in which its pull wins over the central body.
- **[Virial ratio](https://en.wikipedia.org/wiki/Virial_theorem)**: a number that tells if a system is in balance.
- **[Symplectic](https://en.wikipedia.org/wiki/Symplectic_integrator)**: a kind of method that keeps the energy error small over very long runs.

## How the parts fit together

A run has four jobs. The drawing shows the usual order.

![The usual order of calls: set up the system, choose a step size, advance with an integrator, then check the totals. Close-encounter functions run beside the advance step.](../images/nbody-call-map.svg)

- **Set up.** Shift the system with [to_center_of_mass_frame](#to_center_of_mass_frame). It uses [center_of_mass](#center_of_mass). For a star with planets, [to_jacobi](#to_jacobi) and [from_jacobi](#from_jacobi) change the coordinates.
- **Choose a step.** Take a small part of the shortest time from [min_free_fall_time](#min_free_fall_time), [min_crossing_time](#min_crossing_time) or [min_pair_period](#min_pair_period).
- **Advance.** Every integrator calls [accelerations](#accelerations) for the forces. Use [leapfrog_kdk](#leapfrog_kdk) or [leapfrog_dkd](#leapfrog_dkd) for a simple run. Use [leapfrog_kdk_compensated](#leapfrog_kdk_compensated) for a very long run. Use [yoshida4](#yoshida4) or [suzuki4](#suzuki4) for order 4, [triple_jump6](#triple_jump6) or [suzuki6](#suzuki6) for order 6, and [triple_jump8](#triple_jump8) for order 8. Use [wisdom_holman](#wisdom_holman) for planets around one heavy star. It calls [kepler_drift](#kepler_drift).
- **Check.** Compare [energy](#energy), [momentum](#momentum) and [angular_momentum](#angular_momentum) before and after. [virial_ratio](#virial_ratio) tests the start state. [moment_of_inertia](#moment_of_inertia), [moment_of_inertia_rate](#moment_of_inertia_rate) and [inertia_tensor](#inertia_tensor) show the size and shape of the cloud.
- **Close encounters.** [closest_pair](#closest_pair) finds the nearest pair. [linear_closest_approach](#linear_closest_approach) and [linear_collision_time](#linear_collision_time) look ahead for that pair. [merge_pair](#merge_pair) joins two bodies. [changeover_weight](#changeover_weight) and [changeover_weight_derivative](#changeover_weight_derivative) split a force into a close part and a far part. [mutual_hill_radius](#mutual_hill_radius) gives a length scale for two planets.
- **Describe an orbit.** [pair_semi_major_axis](#pair_semi_major_axis), [pair_eccentricity](#pair_eccentricity), [hill_radius](#hill_radius) and [min_pair_period](#min_pair_period) turn a position and a velocity into the size, shape and period of an orbit.

## Forces and energy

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

**More detail:** The result is the acceleration of each body: how fast its velocity changes. For one pair, body *i* feels `mu_j * d / (r² + softening²)^(3/2)`, where `d` is the offset from *i* to *j* and `r` is its length. This is [Newton's law of universal gravitation](https://en.wikipedia.org/wiki/Newton%27s_law_of_universal_gravitation) with the mass of the pulled body cancelled, which is why the library keeps `mu = G m`. A body with `mu = 0` (a test particle) feels the pull of the others and pulls on none of them. The function visits each pair once, so the work grows with the square of the number of bodies.

**How it fits:** Every integrator of this library calls it for you. Call it alone when you only want to look at the forces. Use [energy](#energy) to check the same system.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/gravity.md#accelerations.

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

**More detail:** The total energy is the motion energy `sum mu_i |v_i|² / 2` minus the pull energy `sum mu_i mu_j / sqrt(r_ij² + softening²)` over all pairs. Both parts carry the factor `G`. Two bodies with `mu = 1`, at rest and 2 apart, give -1/2. A negative total means that the pull energy is larger than the motion energy. In a closed system the [total energy stays constant](https://en.wikipedia.org/wiki/Conservation_of_energy), so a drift in this number measures the error of your integrator. Use the same `softening` as in the run, and do not compare energies made with different softening.

**How it fits:** Call it before and after a run and compare the two numbers. [virial_ratio](#virial_ratio) is a quick balance check, and [accelerations](#accelerations) gives the forces of the same system.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/gravity.md#energy.

## Conserved quantities and the centre-of-mass frame

### momentum

**In plain words:** Tells you the total push of the system in each direction. You need it to check that a run does not drift.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Three numbers `[x, y, z]`: the total momentum times `G`, in length⁴ per time³.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit.

**Method:** Adds the mass times the velocity of every body.

**More detail:** The [momentum](https://en.wikipedia.org/wiki/Momentum) of a body is its mass times its velocity. This function adds `mu_i * v_i` over all bodies, so the result is `G` times the total momentum. The pulls inside the system come in equal and opposite pairs, so the total should stay constant up to rounding. A change over a run points to an error in the method or to a force from outside. Divide the result by the total `mu` to get the velocity of the balance point.

**How it fits:** Check it next to [energy](#energy) and [angular_momentum](#angular_momentum). [center_of_mass](#center_of_mass) gives the same sum as a velocity. [to_center_of_mass_frame](#to_center_of_mass_frame) makes it zero.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#momentum.

### angular_momentum

**In plain words:** Tells you how much the system spins about the origin. You need it to check that a run keeps its spin.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Three numbers `[x, y, z]`: the spin times `G`, in length⁵ per time³.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit.

**Method:** Adds the mass times the cross product of position and velocity of every body.

**More detail:** The [angular momentum](https://en.wikipedia.org/wiki/Angular_momentum) of a body measures how much it turns about the origin. For one body it is the [cross product](https://en.wikipedia.org/wiki/Cross_product) of position and velocity, times the mass. The function adds `mu_i * (r_i × v_i)`, so the result is `G` times the total. The total stays constant in a closed system. It depends on where the origin is, so shift the system first when you want the spin about the balance point.

**How it fits:** Check it next to [momentum](#momentum) and [energy](#energy). Call [to_center_of_mass_frame](#to_center_of_mass_frame) first to measure the spin about the balance point.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#angular_momentum.

### center_of_mass

**In plain words:** Tells you the balance point of the system and how fast it moves. You need it to know where the system is as a whole.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** Two triples: the balance point, then its velocity.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. There is no balance point when the total mass is 0.

**Method:** Takes the mass-weighted average of the positions and of the velocities.

**More detail:** The [center of mass](https://en.wikipedia.org/wiki/Center_of_mass) is the average position of the bodies, where a heavier body counts more: `sum mu_i r_i / sum mu_i`. The second triple is the same average of the velocities, which is the velocity of that point. These values have no factor `G`, because `G` cancels in the ratio. A system of test particles only (all `mu = 0`) has no center of mass and gives an error.

**How it fits:** [to_center_of_mass_frame](#to_center_of_mass_frame) uses it to shift a system. [momentum](#momentum) is the same sum without the division. [to_jacobi](#to_jacobi) also gives the center of mass, as entry 0.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#center_of_mass.

### to_center_of_mass_frame

**In plain words:** Moves the system so that its balance point sits at the origin and does not move. You need it before you compare runs.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`. The function updates it.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`. The function updates it.

**Result:** Nothing is returned. `pos` and `vel` hold the shifted values.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Subtracts the balance point from each position and its velocity from each velocity.

**More detail:** After the call the center of mass sits at the origin and does not move. Every body gets the same shift, so the distances and the relative velocities do not change. This is the [center-of-momentum frame](https://en.wikipedia.org/wiki/Center-of-momentum_frame). If the call fails, the lists keep their old values.

**How it fits:** Call it once before the first step of a run. It uses [center_of_mass](#center_of_mass) inside. Afterwards [momentum](#momentum) is zero up to rounding.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#to_center_of_mass_frame.

### moment_of_inertia

**In plain words:** Tells you how spread out the mass is around the balance point. You need it to see if the system grows or shrinks.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** One number, in length⁵ per time².

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Adds the mass times the squared distance from the balance point.

**More detail:** The [moment of inertia](https://en.wikipedia.org/wiki/Moment_of_inertia) here is `sum mu_i |r_i - R|²`, where `R` is the center of mass. A large value means that the bodies sit far from their balance point. The result is one number and has the factor `G`. In the [virial theorem](https://en.wikipedia.org/wiki/Virial_theorem) this number links the size of a system to its energy.

**How it fits:** [moment_of_inertia_rate](#moment_of_inertia_rate) is its rate of change. [inertia_tensor](#inertia_tensor) is the same idea as a 3 by 3 table. Both use [center_of_mass](#center_of_mass) inside.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#moment_of_inertia.

### moment_of_inertia_rate

**In plain words:** Tells you how fast the spread of the mass changes. You need it to see if the system expands or falls in.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** One number, in length⁵ per time³.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Adds twice the mass times the dot product of position and velocity, both about the balance point.

**More detail:** This is the time derivative of [moment_of_inertia](#moment_of_inertia). With `d = r - R` and `u = v - V` (position and velocity about the center of mass), it is `2 sum mu_i (d · u)`, using the [dot product](https://en.wikipedia.org/wiki/Dot_product). A positive value means that the system grows. A negative value means that it falls in. The result has the factor `G`.

**How it fits:** Use it with [moment_of_inertia](#moment_of_inertia) and [virial_ratio](#virial_ratio) to see if a system expands or collapses.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#moment_of_inertia_rate.

### inertia_tensor

**In plain words:** Tells you the shape of the mass cloud as a 3 by 3 table. You need it to see which way the system is stretched.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** A 3 by 3 table, in length⁵ per time².

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. The total mass is 0.

**Method:** Builds the table from the offsets of the bodies from the balance point.

**More detail:** The [inertia tensor](https://en.wikipedia.org/wiki/Moment_of_inertia) is a symmetric 3 by 3 table. Entry (a, b) is `sum mu_i (delta_ab |d_i|² - d_a d_b)`, where `d_i` is the offset of body *i* from the center of mass. The sum of its diagonal is twice [moment_of_inertia](#moment_of_inertia). The table shows in which direction the cloud is long and in which it is flat.

**How it fits:** Use it instead of [moment_of_inertia](#moment_of_inertia) when the direction matters. Both use [center_of_mass](#center_of_mass) inside.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/invariants.md#inertia_tensor.

## Moving bodies forward in time

One leapfrog step has four parts. The other methods in this group repeat such steps with different step sizes.

![One kick-drift-kick leapfrog step: a half kick of the velocity, a full drift of the position, a new force calculation, and a second half kick.](../images/nbody-leapfrog-step.svg)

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

**More detail:** One step has four parts: a half kick `v += (dt/2) a`, a full drift `x += dt v`, a new force calculation, and a second half kick. This is [leapfrog integration](https://en.wikipedia.org/wiki/Leapfrog_integration), also known as [velocity Verlet](https://en.wikipedia.org/wiki/Velocity_Verlet). It has second [order of accuracy](https://en.wikipedia.org/wiki/Order_of_accuracy): half the step cuts the error by about four. It is also a [symplectic integrator](https://en.wikipedia.org/wiki/Symplectic_integrator), so the energy error stays small over very long runs. It first calculates the force once, so a run of `steps` steps makes `steps + 1` force calculations. A negative `dt` runs the system back in time.

**How it fits:** Use [leapfrog_dkd](#leapfrog_dkd) for the other order of work, [leapfrog_kdk_compensated](#leapfrog_kdk_compensated) for very long runs, or [yoshida4](#yoshida4) for a higher order. Each force calculation is one call of [accelerations](#accelerations).

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/leapfrog.md#leapfrog_kdk.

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

**More detail:** One step has these parts: a half drift `x += (dt/2) v`, a force calculation, a full kick `v += dt a`, and a second half drift. This is the other splitting of [leapfrog integration](https://en.wikipedia.org/wiki/Leapfrog_integration). It has second order and is [symplectic](https://en.wikipedia.org/wiki/Symplectic_integrator), like [leapfrog_kdk](#leapfrog_kdk). It makes one force calculation for each step. With `steps = 0` it only checks the inputs. The higher-order methods of this library are built from this step.

**How it fits:** Use [leapfrog_kdk](#leapfrog_kdk) for the other order. [yoshida4](#yoshida4), [triple_jump6](#triple_jump6), [triple_jump8](#triple_jump8), [suzuki4](#suzuki4) and [suzuki6](#suzuki6) all combine steps of this kind.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/leapfrog.md#leapfrog_dkd.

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

**More detail:** The steps are the same as in [leapfrog_kdk](#leapfrog_kdk). Each addition to a position or a velocity keeps the part that rounding cut off, in `corr`, and adds it back at the next step. This is the idea of [Kahan summation](https://en.wikipedia.org/wiki/Kahan_summation_algorithm). It matters when `steps` is very large and each increment is tiny next to the value that it joins. Start the two `corr` lists at 0 and pass the same lists to the next call, so that a long run in several calls stays consistent.

**How it fits:** Use it in place of [leapfrog_kdk](#leapfrog_kdk) when the run is very long. Use [energy](#energy) to see whether the rounding loss mattered.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Open gap: no source was read for the compensated summation. Method notes: docs/methods/leapfrog.md#leapfrog_kdk_compensated.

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

**More detail:** One step is three drift-kick-drift leapfrog sub-steps of sizes `w * dt`, with `w` = 1.3512071919596575, -1.7024143839193153 and 1.3512071919596575. The middle weight is negative, so that sub-step runs back in time. The weights add to 1 and are chosen so that the lower-order error terms cancel, so the method has fourth order. This is the triple jump of Yoshida, a [symplectic integrator](https://en.wikipedia.org/wiki/Symplectic_integrator). It makes 3 force calculations for each step. Sub-steps can leave the interval `dt`, so do not assume that they stay inside it.

**How it fits:** It builds on [leapfrog_dkd](#leapfrog_dkd). [triple_jump6](#triple_jump6) and [triple_jump8](#triple_jump8) apply the same trick again. [suzuki4](#suzuki4) is another method of fourth order.

**Sources:** Yoshida, H. (1990), see-also, not read. Method notes: docs/methods/composition.md#yoshida4.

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

**More detail:** One step is three sub-steps of [yoshida4](#yoshida4), with the triple-jump weights for order 4. That makes 9 force calculations for each step, and the method has sixth order. A higher order often allows a larger `dt` for the same error when the motion is smooth. The weights are fixed numbers, and some of them are negative.

**How it fits:** It builds on [yoshida4](#yoshida4). [triple_jump8](#triple_jump8) is the next step up. [suzuki6](#suzuki6) is another method of sixth order.

**Sources:** Yoshida, H. (1990), see-also, not read. Method notes: docs/methods/composition.md#triple_jump6.

### yoshida6

**In plain words:** Moves the bodies forward with the seven-stage sixth-order method of Yoshida, which takes fewer force calculations than the nine-stage `triple_jump6`.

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

**Method:** Seven-stage sixth-order composition of the leapfrog (Yoshida 1990, solution A), with the weights `w3, w2, w1, w0, w1, w2, w3`.

**More detail:** One step has seven sub-steps, so it makes 7 force calculations for each step, against 9 for [triple_jump6](#triple_jump6). The weight `w1` is negative, so some sub-steps run backward in time. The sum of the weights is 1. The measured error ratio when the step is halved is about 64 (order six), as the test `tests/yoshida6.rs` checks.

**How it fits:** It is the cheaper sixth-order method next to [triple_jump6](#triple_jump6). [yoshida4](#yoshida4) is the fourth-order method, and [triple_jump8](#triple_jump8) is the next step up.

**Sources:** Yoshida, H. (1990), constants, not read. Open gap: constants of a paper that nobody read; no derivation of the digits. Method notes: docs/methods/composition.md#yoshida6.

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

**More detail:** One step is three sub-steps of [triple_jump6](#triple_jump6), with the triple-jump weights for order 6. That makes 27 force calculations for each step, and the method has eighth order. Use it when you need very small errors with a step that is large for the orbit. Each step costs much more than a step of [leapfrog_kdk](#leapfrog_kdk), so it pays only when the accuracy goal is strict.

**How it fits:** It builds on [triple_jump6](#triple_jump6), which builds on [yoshida4](#yoshida4). Use a lower order when the accuracy goal is not strict.

**Sources:** Yoshida, H. (1990), see-also, not read. Method notes: docs/methods/composition.md#triple_jump8.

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

**More detail:** One step is five drift-kick-drift leapfrog sub-steps of sizes `p dt`, `p dt`, `(1 - 4p) dt`, `p dt` and `p dt`, with `p = 1 / (4 - 4^(1/3))`, about 0.4144907717943757. The middle size is negative: 1 - 4p is about -0.657963087177503. This choice cancels the error terms of the leapfrog, so the method has fourth order. This is a [fractal composition](https://en.wikipedia.org/wiki/Symplectic_integrator) of Suzuki. It makes 5 force calculations for each step, against 3 for [yoshida4](#yoshida4).

**How it fits:** Compare it with [yoshida4](#yoshida4), which also has fourth order. [suzuki6](#suzuki6) repeats the idea for sixth order. Both build on [leapfrog_dkd](#leapfrog_dkd).

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/composition.md#suzuki4.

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

**More detail:** The idea is the same as in [suzuki4](#suzuki4), with `p = 1 / (4 - 4^(1/5))`, about 0.373, but each of the five stages is a whole step of [suzuki4](#suzuki4). This raises the order to 6. One step makes 25 force calculations. The weights are fixed numbers, and some are negative.

**How it fits:** It builds on [suzuki4](#suzuki4). Compare it with [triple_jump6](#triple_jump6), which also has sixth order, with 9 force calculations for each step.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/composition.md#suzuki6.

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

**More detail:** In [Jacobi coordinates](https://en.wikipedia.org/wiki/Jacobi_coordinates) each body *k* (from 1 up) is measured from the center of mass of bodies 0 to *k* - 1: `rho_k = r_k - R_(k-1)`. Entry 0 is the center of mass of the whole system. The velocities map in the same way. The order of the bodies matters, because each body is measured from the bodies before it. The usual order is the heavy body first, then the others from the inside out. The first `mu` must be above 0, because the formulas divide by the mass sum.

**How it fits:** [from_jacobi](#from_jacobi) undoes it. [wisdom_holman](#wisdom_holman) uses these coordinates inside. [center_of_mass](#center_of_mass) gives only entry 0.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/jacobi.md#to_jacobi.

### from_jacobi

**In plain words:** Turns the Jacobi coordinates back into the position and velocity of each body.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body. The first value is above 0.
- `pos`: the Jacobi positions from `to_jacobi`. `vel`: the Jacobi velocities.
- `out_pos`: a work list for the result, one triple for each body. `out_vel`: the same for velocity.

**Result:** Nothing is returned. `out_pos` and `out_vel` hold the body coordinates.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value, or its first value is not above 0. The result is not finite.

**Method:** Rebuilds the bodies one by one with the balance point of the earlier bodies.

**More detail:** This is the inverse of [to_jacobi](#to_jacobi). You pass the Jacobi positions and velocities in `pos` and `vel`, and you get the body coordinates in `out_pos` and `out_vel`. The function adds up the center of mass from the first body to the last, so it never divides one large number by another that is almost equal. A round trip with [to_jacobi](#to_jacobi) gives the start values back, up to rounding.

**How it fits:** Use it after [to_jacobi](#to_jacobi) or after your own work in Jacobi coordinates. [wisdom_holman](#wisdom_holman) calls it at the end of a run.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/jacobi.md#from_jacobi.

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

**More detail:** This function solves the [two-body problem](https://en.wikipedia.org/wiki/Two-body_problem) exactly, for a time step of any size. It uses the [universal variable formulation](https://en.wikipedia.org/wiki/Universal_variable_formulation) of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation), which handles closed and open orbits with one formula. A [Newton iteration](https://en.wikipedia.org/wiki/Newton%27s_method) finds the universal anomaly; the limit is 50 updates. Then the f and g functions give the new position and velocity from the old ones. A zero `dt` returns the input unchanged. For `gm = 1`, `pos = [1, 0, 0]`, `vel = [0, 1, 0]` and `dt = 0.1`, the new position is `[cos 0.1, sin 0.1, 0]`.

**How it fits:** [wisdom_holman](#wisdom_holman) calls it for every body, in Jacobi coordinates from [to_jacobi](#to_jacobi). Use [pair_semi_major_axis](#pair_semi_major_axis) and [pair_eccentricity](#pair_eccentricity) to describe the same orbit.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Open gap: no source was read; no full derivation in the method notes. Method notes: docs/methods/jacobi.md#kepler_drift.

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

**More detail:** Planets move on nearly perfect [Kepler orbits](https://en.wikipedia.org/wiki/Kepler_orbit) around a heavy star, and the pulls between planets are small. This method uses that fact. It converts to [Jacobi coordinates](#to_jacobi), then in each step it kicks with the pulls that [kepler_drift](#kepler_drift) does not cover, drifts every body along its own Kepler orbit, and kicks again. It is a [symplectic integrator](https://en.wikipedia.org/wiki/Symplectic_integrator) of the kick-drift-kick kind, known as the Wisdom-Holman method. So it can take larger steps than a plain leapfrog. It has no softening, and the first body must have mass.

**How it fits:** It builds on [to_jacobi](#to_jacobi), [kepler_drift](#kepler_drift) and [from_jacobi](#from_jacobi). Use [leapfrog_kdk](#leapfrog_kdk) when the bodies are not one heavy body with light ones.

**Sources:** Wisdom, J. and Holman, M. (1991), algorithm, not read. Open gap: the paper was not read (read none, locator missing). Method notes: docs/methods/jacobi.md#wisdom_holman.

## Close encounters

[changeover_weight](#changeover_weight) gives a smooth switch from a close force to a far force.

![A curve of the changeover weight against the distance: 0 up to 0.1 times r_crit, a smooth S-shaped rise, and 1 from r_crit on.](../images/nbody-changeover-weight.svg)

### closest_pair

**In plain words:** Tells you which two bodies are nearest to each other. You need it to find a close meeting.

**Inputs:**
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least two bodies.

**Result:** The two body numbers `(i, j)` with `i` below `j`, and their distance. The first pair wins a tie.

**It fails when:** A value is not finite, or there are fewer than two bodies, or the distance is not finite.

**Method:** Compares the squared distance of every pair.

**More detail:** The function compares the squared distance of every pair and keeps the smallest. It returns the two body numbers, with the smaller one first, and the [distance](https://en.wikipedia.org/wiki/Euclidean_distance) (not squared). When two pairs have the same distance, the first pair in body order wins. Bodies at the same place are allowed and give distance 0. For example, bodies at `[0, 0, 0]` and `[3, 4, 0]` give `(0, 1)` and 5.

**How it fits:** Use it before each step to see if a close meeting is near. [linear_closest_approach](#linear_closest_approach) looks ahead in time for a chosen pair. [min_free_fall_time](#min_free_fall_time) turns the distances into a time scale.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#closest_pair.

### linear_closest_approach

**In plain words:** Tells you when two bodies pass closest, when you let them fly straight. You need it to screen a pair for a close meeting.

**Inputs:**
- `r1`, `r2`: the positions of the two bodies. Each is finite.
- `v1`, `v2`: their velocities. Each is finite.
- `dt`: the length of time to look at. It is finite and at least 0.

**Result:** Two numbers: the time of the closest pass, and the distance then.

**It fails when:** A value is not finite, `dt` is below 0, or the result is not finite.

**Method:** Finds the minimum of the distance on a straight path, within the time window.

**More detail:** Both bodies fly straight at constant velocity during `dt`. The function finds the time at which the distance between them is smallest, from `t = -(dr · dv) / |dv|²`, and limits `t` to the window 0 to `dt`. It returns that time and the distance at that time. A near miss is measured with a [cross product](https://en.wikipedia.org/wiki/Cross_product), so a small distance keeps its accuracy. If the velocities are equal, the time is 0.

**How it fits:** Use it to screen a pair that [closest_pair](#closest_pair) found. [linear_collision_time](#linear_collision_time) answers the question for bodies with a size. Use [min_crossing_time](#min_crossing_time) to look at all pairs.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#linear_closest_approach.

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

**More detail:** Each body is a ball with a radius, and the balls fly straight. The function solves the [quadratic equation](https://en.wikipedia.org/wiki/Quadratic_equation) `|dr + dv t| = radius_sum` and takes the first root. If the balls already overlap, the answer is 0. If they move apart, or they miss, or they touch only after `dt`, it returns `None`. For example, balls 3 apart that close at a relative speed of 1, with `radius_sum = 1`, touch at time 2.

**How it fits:** Use it after [closest_pair](#closest_pair) has found a close pair. [merge_pair](#merge_pair) joins the two bodies after contact. [linear_closest_approach](#linear_closest_approach) gives the smallest distance when the bodies are points.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#linear_collision_time.

### merge_pair

**In plain words:** Joins two bodies into one and keeps the total mass and the total push. You need it when two bodies collide.

**Inputs:**
- `mu1`, `mu2`: the mass of each body times `G`. Each is finite and at least 0. At least one is above 0.
- `r1`, `r2`: the positions. Each is finite.
- `v1`, `v2`: the velocities. Each is finite.

**Result:** Three values: the joined mass times `G`, the new position and the new velocity.

**It fails when:** A value is not finite, a mass is below 0, or both masses are 0.

**Method:** Takes the mass-weighted average of the positions and of the velocities.

**More detail:** The new body gets `mu = mu1 + mu2`. Its position and velocity are the mass-weighted averages, `r1 + w (r2 - r1)` with `w = mu2 / (mu1 + mu2)`, and the same for velocity. The total mass and the total momentum stay the same. The kinetic energy does not stay the same: this is a perfectly [inelastic collision](https://en.wikipedia.org/wiki/Inelastic_collision). At least one `mu` must be above 0.

**How it fits:** Call it when [linear_collision_time](#linear_collision_time) reports a contact. Then remove the two old bodies from your lists and add the new one. [center_of_mass](#center_of_mass) uses the same averages.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#merge_pair.

### changeover_weight

**In plain words:** Tells you how much of a force to treat as a close force and how much as a far force. It rises smoothly from 0 to 1 as the distance grows.

**Inputs:**
- `r`: the distance between the bodies. It is finite and at least 0.
- `r_crit`: the distance where the weight reaches 1. It is finite and above 0.

**Result:** One number from 0 to 1. It is 0 up to `0.1 * r_crit` and 1 from `r_crit`.

**It fails when:** A value is not finite, `r` is below 0, or `r_crit` is not above 0.

**Method:** Uses a smooth polynomial of the fifth degree between the two distances.

**More detail:** Some methods split each pair force into a close part and a far part. This function gives the weight of one part: 0 up to `0.1 * r_crit`, 1 from `r_crit`, and a smooth rise between. With `y = (r - 0.1 r_crit) / (0.9 r_crit)`, the rise is `10y³ - 15y⁴ + 6y⁵`, the [smootherstep](https://en.wikipedia.org/wiki/Smoothstep) polynomial of degree 5. The first and second slopes are 0 at both ends, so the force has no jump or kink. The weight of the other part is 1 minus this value.

**How it fits:** [changeover_weight_derivative](#changeover_weight_derivative) gives its slope. Use it with [mutual_hill_radius](#mutual_hill_radius) or your own choice of `r_crit`. The drawing in this section shows the curve.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#changeover_weight.

### changeover_weight_derivative

**In plain words:** Tells you how fast `changeover_weight` changes with distance. You need it when a force must stay consistent across the changeover.

**Inputs:**
- `r`: the distance between the bodies. It is finite and at least 0.
- `r_crit`: the distance where the weight reaches 1. It is finite and above 0.

**Result:** One number: the slope, per length unit.

**It fails when:** A value is not finite, `r` is below 0, `r_crit` is not above 0, or the result is not finite.

**Method:** Takes the exact slope of the same polynomial.

**More detail:** This is the slope of [changeover_weight](#changeover_weight) with respect to the distance `r`. With the same `y`, the slope is `30 (y² - 2y³ + y⁴) / (0.9 r_crit)`. It is 0 up to `0.1 * r_crit` and from `r_crit`, and it has its peak halfway between. The unit is 1 over the length unit.

**How it fits:** It belongs to [changeover_weight](#changeover_weight). Use both when the force and its change with distance must agree.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#changeover_weight_derivative.

### mutual_hill_radius

**In plain words:** Tells you how close two planets must be before their pull on each other matters more than the star. You need it to judge if two orbits are safe.

**Inputs:**
- `a1`, `a2`: the orbit sizes (semi-major axes) of the two bodies. Each is finite and above 0.
- `mu1`, `mu2`: the mass of each body times `G`. Each is finite and at least 0.
- `mu_central`: the mass of the central body times `G`. It is finite and above 0.

**Result:** One length.

**It fails when:** A value is not finite, an orbit size is not above 0, a mass is below 0, `mu_central` is not above 0, or the result is not finite.

**Method:** Takes the mean orbit size times the cube root of the summed masses over three times the central mass.

**More detail:** The [Hill sphere](https://en.wikipedia.org/wiki/Hill_sphere) is the zone around a body where its pull wins over the pull of the central body. For two bodies the mutual radius is `((a1 + a2) / 2) * cbrt((mu1 + mu2) / (3 mu_central))`. Two orbits that are close to each other in this unit disturb each other strongly. With two test particles (both masses 0) the result is 0.

**How it fits:** Use [hill_radius](#hill_radius) for one body. Use this result to choose `r_crit` for [changeover_weight](#changeover_weight), or to judge an orbit pair before [wisdom_holman](#wisdom_holman).

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/encounter.md#mutual_hill_radius.

## Time scales and orbit measures

The orbit functions describe a pair of bodies with the size `a` and the eccentricity `e` of its ellipse.

![An orbit ellipse with the central body at one focus, the semi-major axis a, and the closest point at the distance a times 1 minus e.](../images/nbody-orbit-parts.svg)

### min_free_fall_time

**In plain words:** Tells you the shortest time in which two bodies would fall together. You need it to choose a safe step size.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.

**Result:** One time. It is 0 when two bodies sit at the same place.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. No pair has a positive total mass, or a pair time is not finite.

**Method:** Takes the smallest pair time over all pairs with mass.

**More detail:** For each pair with a positive total `mu`, the time scale is `sqrt(r³ / (mu_i + mu_j))`, where `r` is the distance. This is the [free-fall time](https://en.wikipedia.org/wiki/Free-fall_time) scale: how long gravity needs to bring the pair together. The function returns the smallest value. For two bodies with `mu = 1`, 2 apart, it is 2. The result is 0 when two bodies sit at the same place.

**How it fits:** Choose `dt` as a small fraction of this time. [min_crossing_time](#min_crossing_time) and [min_pair_period](#min_pair_period) give other time scales. Run [closest_pair](#closest_pair) when you also want to know which pair it is.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#min_free_fall_time.

### min_crossing_time

**In plain words:** Tells you the shortest time in which two bodies would reach each other at their present speeds. You need it to choose a safe step size.

**Inputs:**
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list holds at least one body.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `pos`.

**Result:** One time.

**It fails when:** A list is empty, has the wrong length, or holds a value that is not finite. No pair has a speed difference.

**Method:** Divides the distance of each pair by its relative speed and keeps the smallest.

**More detail:** For each pair the time scale is the distance divided by the relative speed. The function returns the smallest value. Pairs with the same velocity never come closer, so they do not count. For bodies 2 apart with a relative speed of 1, the result is 2. It does not look at the direction of the motion, so treat it as a time scale and not as a forecast. This function needs no `mu`.

**How it fits:** Use it with [min_free_fall_time](#min_free_fall_time) to choose `dt`. [linear_closest_approach](#linear_closest_approach) gives more detail for one pair.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#min_crossing_time.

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

**More detail:** The [Hill sphere](https://en.wikipedia.org/wiki/Hill_sphere) is the zone in which the body's own pull wins over the pull of the central body. The formula is `a (1 - e) * cbrt(mu_body / (3 mu_central))`. The factor `a (1 - e)` is the distance at the closest point of the orbit (the [periapsis](https://en.wikipedia.org/wiki/Apsis)), so the result is the smallest radius over the orbit. With `a = 2`, `e = 0.5`, `mu_body = 3` and `mu_central = 1000`, it is 0.1. The result is 0 for a body without mass.

**How it fits:** [mutual_hill_radius](#mutual_hill_radius) is the version for two bodies. [pair_semi_major_axis](#pair_semi_major_axis) and [pair_eccentricity](#pair_eccentricity) give `a` and `e` from a state.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#hill_radius.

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

**More detail:** The ratio is `2K / |W|`, where `K` is the motion energy and `W` is the pull energy. The [virial theorem](https://en.wikipedia.org/wiki/Virial_theorem) says that a system in balance has a ratio of 1 on average. A value above 1 means much motion for the pull, so the system tends to expand. A value below 1 means little motion, so it tends to collapse. Two bodies on a circle, 2 apart, give 1.

**How it fits:** Use it to check a start state. [energy](#energy) gives the two parts as one sum, and [moment_of_inertia_rate](#moment_of_inertia_rate) shows if the system grows.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#virial_ratio.

### pair_semi_major_axis

**In plain words:** Tells you the size of the orbit of two bodies. It is negative when the pair is not bound.

**Inputs:**
- `mu_pair`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `dr`: the relative position of the two bodies. It is finite and not all zero.
- `dv`: the relative velocity. It is finite.

**Result:** One length. It is positive for a bound pair and negative for a free pair.

**It fails when:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero. The result is not finite.

**Method:** Uses the energy of the pair: one over two over r minus speed squared over `mu_pair`.

**More detail:** The [semi-major axis](https://en.wikipedia.org/wiki/Semi-major_axis) is half the long width of the orbit ellipse. The function uses the energy of the pair: `a = 1 / (2/r - v²/mu_pair)`, the [vis-viva equation](https://en.wikipedia.org/wiki/Vis-viva_equation) turned around. The result is positive when the pair is bound and negative when it is free. With `mu_pair = 1`, `dr = [1, 0, 0]` and `dv = [0, 1, 0]` it is 1. It gives an error when the energy is exactly 0, a parabolic path, because `a` would be infinite.

**How it fits:** [pair_eccentricity](#pair_eccentricity) gives the shape of the same orbit. [min_pair_period](#min_pair_period) turns `a` into a time. [hill_radius](#hill_radius) takes `a` as input.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#pair_semi_major_axis.

### pair_eccentricity

**In plain words:** Tells you how stretched the orbit of two bodies is. 0 is a circle.

**Inputs:**
- `mu_pair`: the gravity constant times the sum of the two masses. It is finite and above 0.
- `dr`: the relative position of the two bodies. It is finite and not all zero.
- `dv`: the relative velocity. It is finite.

**Result:** One number without unit.

**It fails when:** A value is not finite, `mu_pair` is not above 0, or `dr` is zero.

**Method:** Takes the length of the eccentricity vector of the pair.

**More detail:** The [eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity) tells how stretched the orbit is: 0 is a circle, values near 1 are long thin ellipses, and values above 1 are open paths. The function takes the length of the [eccentricity vector](https://en.wikipedia.org/wiki/Eccentricity_vector), `((v² - mu_pair/r) dr - (dr · dv) dv) / mu_pair`. With `mu_pair = 1`, `dr = [1, 0, 0]` and `dv = [0, 1, 0]` it is 0, a circle.

**How it fits:** [pair_semi_major_axis](#pair_semi_major_axis) gives the size of the same orbit. [hill_radius](#hill_radius) takes `e` as input. [kepler_drift](#kepler_drift) moves the pair along the orbit.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#pair_eccentricity.

### min_pair_period

**In plain words:** Tells you the shortest orbit time among the bound pairs. You need it to choose a step size.

**Inputs:**
- `mu`: the mass of each body times the gravity constant `G`, in length³ per time². Each value is finite and at least 0. The list holds at least one body.
- `pos`: the position of each body, one `[x, y, z]` triple for each body, in length units. Each part is finite. The list is as long as `mu`.
- `vel`: the velocity of each body, one `[x, y, z]` triple for each body, in length units per time unit. Each part is finite. The list is as long as `mu`.

**Result:** One time.

**It fails when:** Wrong list length, or a value that is not finite or is below its limit. No bound pair has a positive total mass.

**Method:** Computes the Kepler period of each bound pair and keeps the smallest.

**More detail:** For each bound pair with a positive total `mu`, the [orbital period](https://en.wikipedia.org/wiki/Orbital_period) is `2 pi a sqrt(a / mu_pair)`, with `a` from [pair_semi_major_axis](#pair_semi_major_axis). The function returns the smallest period. Pairs that are not bound do not count. A pair on a unit circle with `mu = 1` has the period 2 pi. It treats each pair alone, as if the other bodies were not there.

**How it fits:** Choose `dt` as a small fraction of this period. [min_free_fall_time](#min_free_fall_time) and [min_crossing_time](#min_crossing_time) give other time scales.

Every function takes `f32` or `f64` numbers. A failure returns an `Error`.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/timescales.md#min_pair_period.

## Vector helpers and single stages

These small functions work on three numbers or on a list of bodies. They check nothing: they are the pieces of a step that you write yourself.

### add

**In plain words:** Adds two vectors of three numbers. You need it for your own step code, when you want the same rounding as the library.

**Inputs:**
- `a`, `b`: two vectors of three numbers.

**Result:** One vector of three numbers, `a + b`.

**It fails when:** It does not check its input. A value that is not finite gives a result that is not finite.

**Method:** Adds the three parts one by one.

**More detail:** The vector helpers give the same result as the plain sum of the parts. They do not allocate and do not fail.

**How it fits:** [dot](#dot) and [norm](#norm) read vectors of the same kind. [kick](#kick) and [drift](#drift) apply the same sum to a list of bodies.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/vector.md#add.

### dot

**In plain words:** Gives the dot product of two vectors. You need it to find the angle between two directions, or the part of one vector along another.

**Inputs:**
- `a`, `b`: two vectors of three numbers.

**Result:** One number, `a.x b.x + a.y b.y + a.z b.z`.

**It fails when:** It does not check its input. A value that is not finite gives a result that is not finite.

**Method:** Multiplies the parts in pairs and adds them.

**More detail:** The result is 0 when the two vectors are at a right angle.

**How it fits:** [norm](#norm) is the dot product of a vector with itself, as a square root. [add](#add) adds two vectors.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/vector.md#dot.

### norm

**In plain words:** Gives the length of a vector. You need it for a distance or a speed.

**Inputs:**
- `a`: a vector of three numbers.

**Result:** One number, the length of `a`, never below 0.

**It fails when:** It does not check its input. A value that is not finite gives a result that is not finite.

**Method:** Takes the square root of the dot product of the vector with itself.

**More detail:** A part larger than about 1e154 (f64) makes the square overflow, and the result is then infinite.

**How it fits:** [dot](#dot) gives the dot product. [closest_pair](#closest_pair) uses lengths of this kind.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/vector.md#norm.

### kick

**In plain words:** Changes the velocities of all bodies by their pulls over a short time. It is one half of a step of your own method.

**Inputs:**
- `vel`: the velocity of each body, changed in place, in length per time.
- `acc`: the pull on each body, in length per time². The list is as long as `vel`.
- `h`: the time, in time units. It may be negative.

**Result:** `vel` holds `vel + h acc` for each body.

**It fails when:** It does not check its input. A value that is not finite gives a value that is not finite. Only the first bodies of the shorter list are used.

**Method:** Adds `h` times the pull to the velocity of each body.

**More detail:** A leapfrog step is a kick of half a step, a [drift](#drift) of a whole step and a kick of half a step. The time `h` may be 0 or negative.

**How it fits:** Use [accelerations](#accelerations) to get `acc`. [leapfrog_kdk](#leapfrog_kdk) does the whole step for you.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/stages.md#kick.

### drift

**In plain words:** Moves all bodies along their velocities for a short time. It is the other half of a step of your own method.

**Inputs:**
- `pos`: the position of each body, changed in place, in length units.
- `vel`: the velocity of each body, in length per time. The list is as long as `pos`.
- `h`: the time, in time units. It may be negative.

**Result:** `pos` holds `pos + h vel` for each body.

**It fails when:** It does not check its input. A value that is not finite gives a value that is not finite. Only the first bodies of the shorter list are used.

**Method:** Adds `h` times the velocity to the position of each body.

**More detail:** The bodies move in straight lines, with no pull between them.

**How it fits:** Use it with [kick](#kick). [kepler_drift](#kepler_drift) moves one body on its orbit instead.

**Sources:** no outside source; the method is a definition or is derived in the method notes. Method notes: docs/methods/stages.md#drift.

## Faster forces, hybrid steps and units

### accelerations_tiled_nhp07

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but works through the pairs in small blocks. You need it for many bodies, when the blocks make better use of the memory of the processor.

**Inputs:**
- `mu`: the mass of each body times `G`. Each is finite and at least 0.
- `pos`: the position of each body.
- `softening`: a length, finite and at least 0.
- `tile`: the number of bodies in one block. It is at least 1.
- `acc`: the result, one triple for each body.

**Result:** The pull on each body, in length per time². It agrees with [accelerations](#accelerations) to the rounding of the sums.

**It fails when:** A list has the wrong length. A value is not finite. `mu` or `softening` is negative. `tile` is 0. Two bodies sit at the same place and `softening` is 0.

**Method:** Adds up the pull of every body on every other body, one block of `tile` bodies at a time.

**More detail:** Every block size gives the same pull, up to the order of the additions. A block of 16 to 64 bodies is usual.

**How it fits:** [accelerations_tree_bh86](#accelerations_tree_bh86) trades some accuracy for speed.

**Sources:** Nyland, L. and others (2007), algorithm, not read. Open gap: the paper was not read (read none, locator missing). Method notes: docs/methods/gravity_tiled.md#accelerations_tiled_nhp07.

### accelerations_tree_bh86

**In plain words:** Tells you how hard gravity pulls on each body, as [accelerations](#accelerations) does, but groups far bodies into one lump. You need it for thousands of bodies, when you accept a small error.

**Inputs:**
- `mu`: the mass of each body times `G`. Each is finite and at least 0.
- `pos`: the position of each body.
- `softening`: a length, finite and at least 0.
- `theta`: the opening angle. It is finite and at least 0. With 0 no lump is used and the result is the exact sum.
- `acc`: the result, one triple for each body.

**Result:** The pull on each body, in length per time².

**It fails when:** A list has the wrong length. A value is not finite. `mu` or `softening` is negative. `theta` is not finite or is negative. Two bodies sit at the same place and `softening` is 0.

**Method:** Builds a tree of cubes around the bodies. A cube that is far enough away counts as one body at its centre of mass.

**More detail:** A larger `theta` gives a faster call and a larger error. The error is about 1e-2 of the pull at `theta` 0.3 for a cloud of bodies, and 1e-12 at `theta` 0. The tree is made inside the call.

**How it fits:** [accelerations_tiled_nhp07](#accelerations_tiled_nhp07) is exact for every block size.

**Sources:** Barnes, J. and Hut, P. (1986), algorithm, not read. Open gap: the paper was not read (read none, locator missing). Method notes: docs/methods/tree.md#accelerations_tree_bh86.

### hybrid_c99

**In plain words:** Moves a star with its planets forward in time, and switches to a fine method when two planets pass close to each other. You need it for planets with close meetings.

**Inputs:**
- `mu`: the mass of each body times `G`. Body 1 is the central body and is above 0.
- `pos`, `vel`: the state of each body, changed in place.
- `r_crit`: one radius for each body: a pair that comes closer than this is treated with fine steps. A few Hill radii is usual.
- `dt`: the step, in time units. It may be negative.
- `steps`: the number of steps, from 0 up.
- `substeps`: the number of fine steps for a close pair, from 1 to 65535.

**Result:** `pos` and `vel` hold the state after `steps` steps.

**It fails when:** A list has the wrong length. A value is not finite. `mu` has a negative value, or the central mass is not above 0. `r_crit` is not above 0. `substeps` is out of range. A Kepler step does not converge.

**Method:** Each step is a pair kick, a Kepler step for each body around the centre, and a pair kick. A smooth changeover function shares the close pair force between the two parts.

**More detail:** The method is of the kind of Chambers (1999). The work arrays that the C library needs are made inside the call.

**How it fits:** [hybrid_dll98](#hybrid_dll98) uses nested time steps. [wisdom_holman](#wisdom_holman) does no switching. [changeover_weight](#changeover_weight) is the changeover function.

**Sources:** Chambers, J. E. (1999), algorithm, not read. Open gap: the paper was not read (read none, locator missing). Method notes: docs/methods/hybrid.md#hybrid_c99.

### hybrid_dll98

**In plain words:** Moves a star with its planets forward in time, and uses finer and finer steps for a pair as it comes closer. You need it for planets with close meetings of different depth.

**Inputs:**
- `mu`, `pos`, `vel`, `r_crit`, `dt`, `steps`: as for [hybrid_c99](#hybrid_c99).
- `levels`: the number of shells, from 0 to 8.
- `substeps`: the number of finer steps in each level, at least 1.
- `ratio`: the ratio of the radii of two shells, above 0 and below 1.

**Result:** `pos` and `vel` hold the state after `steps` steps.

**It fails when:** The same as for [hybrid_c99](#hybrid_c99). Also `levels` above 8, `substeps` below 1, or `ratio` outside the range.

**Method:** A pair in the shell of level `k` is moved with `substeps` steps of level `k + 1`.

**More detail:** The method is of the kind of Duncan, Levison and Lee (1998). With `levels` 0 the call does no switching.

**How it fits:** [hybrid_c99](#hybrid_c99) has one switch only.

**Sources:** Duncan, M. J. and others (1998), algorithm, not read. Open gap: the paper was not read (read none, locator missing). Method notes: docs/methods/hybrid.md#hybrid_dll98.

### henon_units_hm86

**In plain words:** Tells you the size of the Henon units of a system: the length, mass and time that make the total mass 1, the constant `G` equal to 1 and the energy -1/4. You need it to read results of a run in physical units.

**Inputs:**
- `total_mass`: the total mass. It is finite and above 0.
- `virial_radius`: the length of one length unit. It is finite and above 0.
- `g`: the gravity constant in your units. It is finite and above 0.

**Result:** Three numbers: the length unit, the mass unit and the time unit. The time is `sqrt(length³ / (g mass))`.

**It fails when:** A value is not finite or is not above 0, or the time is not finite.

**Method:** Takes the length and the mass as given and works out the time from them.

**More detail:** The convention is that of Heggie and Mathieu (1986).

**How it fits:** [to_henon_hm86](#to_henon_hm86) scales a system. [to_physical](#to_physical) and [from_physical](#from_physical) change the units of a state.

**Sources:** Heggie, D. C. and Mathieu, R. D. (1986), see-also, not read. Method notes: docs/methods/units.md#henon_units_hm86.

### to_henon_hm86

**In plain words:** Moves a system to its centre-of-mass frame and scales it to Henon units. You need it to compare systems of very different size.

**Inputs:**
- `mu`, `pos`, `vel`: the system, changed in place. The total of `mu` is above 0 and the system is bound (its energy is below 0).

**Result:** The scaled state, and three numbers: the old length unit, the old mass unit and the old time unit.

**It fails when:** A value is not finite, `mu` has a negative value or its total is 0, two bodies sit at the same place, or the energy is not below 0.

**Method:** Shifts the system to the centre-of-mass frame, then scales mass, length and time.

**More detail:** After the call the masses sum to 1 and the energy is -1/4. On an error the lists are not scaled; they may be shifted.

**How it fits:** [henon_units_hm86](#henon_units_hm86) works out the unit sizes alone. [to_physical](#to_physical) scales back.

**Sources:** Heggie, D. C. and Mathieu, R. D. (1986), see-also, not read. Method notes: docs/methods/units.md#to_henon_hm86.

### to_physical

**In plain words:** Changes a state from system units into your units, with the sizes of the three base units. You need it to read a result in metres and seconds.

**Inputs:**
- `length`, `mass`, `time`: the sizes of the base units. Each is finite and above 0.
- `pos`, `vel`: the state, changed in place.

**Result:** `pos` times `length`, and `vel` times `length / time`.

**It fails when:** A size is not finite or is not above 0, or a result is not finite.

**Method:** Multiplies positions by the length unit and velocities by the length unit over the time unit.

**More detail:** Use the sizes that [to_henon_hm86](#to_henon_hm86) or [henon_units_hm86](#henon_units_hm86) gave. The `mass` size is checked and does not change a position or a velocity.

**How it fits:** [from_physical](#from_physical) is the inverse.

### from_physical

**In plain words:** Changes a state from your units into system units, with the sizes of the three base units. You need it before a run, when you start with metres and seconds.

**Inputs:**
- `length`, `mass`, `time`: the sizes of the base units. Each is finite and above 0.
- `pos`, `vel`: the state, changed in place.

**Result:** `pos` over `length`, and `vel` over `length / time`.

**It fails when:** A size is not finite or is not above 0, or a result is not finite.

**Method:** Divides positions by the length unit and velocities by the length unit over the time unit.

**More detail:** Use the same sizes as for [to_physical](#to_physical). The two calls undo each other up to rounding.

**How it fits:** [to_physical](#to_physical) is the inverse.

## Numbers with an uncertainty

The calls above stay as they are. If you measured an input, you can give it with its standard deviation: pass one `Measured` (value, `std_dev`) for each input, in the same order, to the function with the suffix `_u`. The result holds the same value as the plain call, its `std_dev`, and a `warning` when the nominal value is within 2 standard deviations of the edge of an input range or of a corner. Use `exact(value)` for an input with no uncertainty. The `_propagate` form takes arrays and an optional correlation matrix, and also gives the full gradient.

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they come from `ricemath-core` (`ricemath_core::measured`), so a measured value goes from one library into another with no conversion. This is a Rust API change for release 0.2.0; `UncertainError` stays in this library.

| Plain call | Uncertain call | Limits and corners that give a `near_limit` warning | Where an output is unavailable or an error |
|---|---|---|---|
| [changeover_weight](#changeover_weight) | `changeover_weight_u(r, r_crit)` | `r` near 0, `r_crit` near 0; the seams at `0.1 r_crit` and `r_crit` are corners | a step across a seam that is larger than 1% of the `std_dev` gives an error |
| [changeover_weight_derivative](#changeover_weight_derivative) | `changeover_weight_derivative_u(r, r_crit)` | the same limits and corners | the same |
| [mutual_hill_radius](#mutual_hill_radius) | `mutual_hill_radius_u(a1, a2, mu1, mu2, mu_central)` | `a1`, `a2`, `mu_central`, `mu1`, `mu2` near 0 | at `mu1 = mu2 = 0` with an uncertain mass the slope is infinite: error |
| [hill_radius](#hill_radius) | `hill_radius_u(a, e, mu_body, mu_central)` | `a`, `mu_central` near 0; `e` near 0 or 1; `mu_body` near 0 | at `mu_body = 0` with an uncertain `mu_body` the slope is infinite: error |
| [henon_units_hm86](#henon_units_hm86) | `henon_units_hm86_u(total_mass, virial_radius, g)` | each input near 0 | a unit whose `std_dev` is not finite is unavailable, with a reason |

Every other function takes plain numbers only. The [guide page](https://github.com/ricemath/ricemath-nbody/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side in each language.

Example: `hill_radius_u(Measured::new(1.0, 0.01)?, Measured::new(0.1, 0.01)?, Measured::new(3e-6, 1e-7)?, Measured::exact(1.0))` gives the Hill radius and its `std_dev`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Added in the language folders

The functions `accelerations_tiled_nhp07`, `accelerations_tree_bh86`, `to_henon_hm86`, `to_physical`, `from_physical`, `hybrid_c99` and `hybrid_dll98` (and `henon_units_hm86` in R) now exist in R, C#, the Excel add-in and the Excel XLL, with the same units and errors as the C library. Example: `to_physical` with length 2, mass 1, time 4, position (1, 0, 0) and velocity (1, 0, 0) gives position x = 2 and velocity x = 0.5.

In Ada, `hill_radius` is `Hill_Radius` in the package `Timescales`, with an overload for numbers with an uncertainty. In JavaScript, `accelerations_tiled_nhp07`, `accelerations_tree_bh86`, `henon_units_hm86` and `to_henon_hm86` are `tree.f64.accelerationsTiled`, `tree.f64.accelerationsBarnesHut`, `units.f64.henon` and `units.f64.toHenon`.

## Fixed-field uncertainty forms in Rust

Each form takes independent `Measured<T>` fields and returns the plain value with a standard deviation in the same units. The nominal bits are unchanged.

| Form | Result fields and units |
|---|---|
| `encounter::linear_closest_approach_u` | time then distance; units follow `linear_closest_approach` |
| `encounter::linear_collision_time_u` | the contact time, or None when the nominal call reports no contact; units follow `linear_collision_time` |
| `encounter::merge_pair_u` | mass parameter, position xyz, velocity xyz; units follow `merge_pair` |
| `jacobi::kepler_drift_u` | position xyz then velocity xyz; units follow `kepler_drift` |
| `timescales::pair_semi_major_axis_u` | semi-major axis; units follow `pair_semi_major_axis` |
| `timescales::pair_eccentricity_u` | eccentricity; units follow `pair_eccentricity` |
| `vector::scale_u` | vector xyz; units follow `scale` |
| `vector::add_u` | vector xyz; units follow `add` |
| `vector::sub_u` | vector xyz; units follow `sub` |
| `vector::dot_u` | scalar; units follow `dot` |
| `vector::cross_u` | vector xyz; units follow `cross` |
| `vector::norm_u` | scalar; units follow `norm` |
| `invariants::momentum_u` | Marginal standard deviations; units follow `momentum` |
| `invariants::angular_momentum_u` | Marginal standard deviations; units follow `angular_momentum` |
| `invariants::center_of_mass_u` | Marginal standard deviations; units follow `center_of_mass` |
| `invariants::moment_of_inertia_u` | Marginal standard deviations; units follow `moment_of_inertia` |
| `invariants::moment_of_inertia_rate_u` | Marginal standard deviations; units follow `moment_of_inertia_rate` |

Precision: the vector and invariant forms use analytic derivatives; the other forms use checked f64 central differences. Output correlations are not returned. See [the uncertainty guide](../guide/numbers-with-an-uncertainty.md).
