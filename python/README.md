# pyrmathnbody

Python package of the `ricemath-nbody` Rust crate: gravitational N-body functions
(Plummer-softened forces, leapfrog and Yoshida symplectic integrators, Jacobi coordinates,
encounter checks) in f64 and f32.

The platform wheel holds the C library of the crate and loads it with `ctypes`, so every
result has the bits of the Rust core. The package has no runtime dependency.

```sh
pip install pyrmathnbody
```

```python
import pyrmathnbody
```

Repository and documentation: <https://github.com/ricemath/ricemath-nbody-rust>
(see `docs/python.md`). Licence: MIT OR Apache-2.0.
