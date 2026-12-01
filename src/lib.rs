//! Gravitational N-body integration for `f32` and `f64`.
//!
//! The Newtonian field of point masses by the direct pair sum (with Plummer softening), the
//! total energy, momentum, angular momentum and center of mass; the symplectic leapfrog
//! integrators (kick-drift-kick and drift-kick-drift), the fourth-order composition of Yoshida
//! and the sixth- and eighth-order triple-jump compositions; Jacobi coordinates; checks for
//! close encounters and the time scales of a system. Every function returns a value or an
//! [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! The caller owns all memory: the system is three slices of the same length, `mu` (the
//! gravitational parameter `G m` of each body, 0 for a test particle), `pos` and `vel`
//! (`[T; 3]` per body), and an integrator gets a work slice `acc` of the same length. The crate
//! is unit-neutral: give lengths in one unit `L` and times in one unit `t`; `mu` is then in
//! `L^3 / t^2`. An energy or momentum function gives `G` times the quantity.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`gravity`], [`stages`] and [`vector`] are written. Each other module holds
//! the description of the functions that a row writes; functions are called by their module
//! path, for example `ricemath_nbody::gravity::accelerations`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_nbody::{accelerations, energy};
//! let mu = [1.0_f64, 1.0];
//! let pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
//! let mut acc = [[0.0; 3]; 2];
//! accelerations(&mu, &pos, 0.0, &mut acc).unwrap();
//! assert_eq!(acc, [[0.25, 0.0, 0.0], [-0.25, 0.0, 0.0]]);
//! assert_eq!(energy(&mu, &pos, &[[0.0; 3]; 2], 0.0), Ok(-0.5));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;

pub mod composition;
pub mod encounter;
pub mod gravity;
pub mod invariants;
pub mod jacobi;
pub mod leapfrog;
pub mod stages;
pub mod timescales;
pub mod vector;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use gravity::{accelerations, energy};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
