<!-- example: plain-and-uncertain -->
```text
x
```
<!-- example: warning -->
```text
x
```
let plain = ricemath_nbody::hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
let measured = hill_radius_u(
Measured::new(1.0, 0.01)?,
Measured::exact(1e-3),
