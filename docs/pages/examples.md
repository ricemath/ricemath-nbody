# Worked examples

These short programs show calculations that come up when you set up, move, and check a small system.

## Find a body's pull and the system energy

Two bodies have gravitational parameters `1 L³/t²` and `0.001 L³/t²`. They are one length unit apart; the second body moves at `1 L/t`.

```rust
use ricemath_nbody::{Error, accelerations, energy};

fn main() -> Result<(), Error> {
    let mu = [1.0_f64, 1e-3];
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut acc)?;
    println!("acceleration x = {:.6} L/t²", acc[1][0]);
    println!("scaled energy = {:.6} L⁵/t⁴", energy(&mu, &pos, &vel, 0.0)?);
    Ok(())
}
```

```python
import pyrmathnbody as nb

mu = [1.0, 1e-3]
pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.accelerations(mu, pos, 0.0, acc)
print(f"acceleration x = {acc[1][0]:.6f} L/t²")
print(f"scaled energy = {nb.energy(mu, pos, vel, 0.0):.6f} L⁵/t⁴")
```

```text
acceleration x = -1.000000 L/t²
scaled energy = -0.000500 L⁵/t⁴
```

The negative acceleration points toward the first body, and the negative energy means the pair is bound in this model.

## Advance an orbit for one time unit

A body starts one length unit from a central body with a sideways speed of `1 L/t`. One hundred leapfrog steps of `0.01 t` advance the system by `1 t`.

```rust
use ricemath_nbody::{Error, leapfrog_kdk};

fn main() -> Result<(), Error> {
    let mu = [1.0_f64, 1e-3];
    let mut pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let mut vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    leapfrog_kdk(&mu, &mut pos, &mut vel, &mut acc, 0.0, 0.01, 100)?;
    println!("planet position = ({:.6}, {:.6}) L", pos[1][0], pos[1][1]);
    Ok(())
}
```

```python
import pyrmathnbody as nb

mu = [1.0, 1e-3]
pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
vel = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
acc = [[0.0, 0.0, 0.0] for _ in mu]
nb.leapfrog_kdk(mu, pos, vel, acc, 0.0, 0.01, 100)
print(f"planet position = ({pos[1][0]:.6f}, {pos[1][1]:.6f}) L")
```

```text
planet position = (0.540246, 0.841428) L
```

The position gives the body's location after the one unit of simulated time.

## Check a close pass

Two bodies start `2 m` apart horizontally and `1 m` apart vertically. The second moves toward the first at `1 m/s`; inspect the next `4 s` as straight paths.

```rust
use ricemath_nbody::{Error, linear_closest_approach};

fn main() -> Result<(), Error> {
    let r1 = [0.0_f64, 0.0, 0.0];
    let r2 = [2.0, 1.0, 0.0];
    let v1 = [0.0, 0.0, 0.0];
    let v2 = [-1.0, 0.0, 0.0];
    let [time, distance] = linear_closest_approach(r1, v1, r2, v2, 4.0)?;
    println!("closest pass = {:.6} s, distance = {:.6} m", time, distance);
    Ok(())
}
```

```python
import pyrmathnbody as nb

r1, r2 = [0.0, 0.0, 0.0], [2.0, 1.0, 0.0]
v1, v2 = [0.0, 0.0, 0.0], [-1.0, 0.0, 0.0]
time, distance = nb.linear_closest_approach(r1, v1, r2, v2, 4.0)
print(f"closest pass = {time:.6f} s, distance = {distance:.6f} m")
```

```text
closest pass = 2.000000 s, distance = 1.000000 m
```

The bodies pass one metre apart after two seconds, so this straight-path check finds no collision.
