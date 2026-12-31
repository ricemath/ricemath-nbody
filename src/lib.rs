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
//! Every public function is re-exported at the crate root, for example
//! `ricemath_nbody::leapfrog_kdk`; it is also in its module, for example
//! `ricemath_nbody::leapfrog::leapfrog_kdk`.
//!
//! The crate is `no_std` without the default feature `std`, and then it allocates nothing. With
//! `std` (the default), each integrator copies the state once for each call; all other functions
//! allocate nothing. The crate depends on `libm` for elementary and transcendental functions, so
//! results are the same bits on every platform, and on `ricemath-core` for shared measured and
//! uncertain value types.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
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
//!
//! ```
//! use ricemath_nbody::{
//!     angular_momentum, center_of_mass, closest_pair, from_jacobi, hill_radius, leapfrog_dkd,
//!     leapfrog_kdk, linear_closest_approach, min_crossing_time, min_free_fall_time, momentum,
//!     to_center_of_mass_frame, to_jacobi, triple_jump6, triple_jump8, virial_ratio, yoshida4,
//! };
//! let mu = [1.0_f64, 1.0];
//! let pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
//! assert_eq!(momentum(&mu, &[[0.0; 3]; 2]), Ok([0.0; 3]));
//! assert_eq!(closest_pair(&pos).map(|(i, j, _)| (i, j)), Ok((0, 1)));
//! let _ = (angular_momentum::<f64>, center_of_mass::<f64>, to_center_of_mass_frame::<f64>);
//! let _ = (leapfrog_kdk::<f64>, leapfrog_dkd::<f64>, yoshida4::<f64>);
//! let _ = (triple_jump6::<f64>, triple_jump8::<f64>, linear_closest_approach::<f64>);
//! let _ = (to_jacobi::<f64>, from_jacobi::<f64>, min_free_fall_time::<f64>);
//! let _ = (min_crossing_time::<f64>, hill_radius::<f64>, virial_ratio::<f64>);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod composition;
pub mod encounter;
pub mod gravity;
pub mod gravity_tiled;
pub mod hybrid;
pub mod invariants;
pub mod jacobi;
pub mod leapfrog;
pub mod stages;
pub mod timescales;
pub mod tree;
pub mod uncertain;
pub mod units;
pub mod vector;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the functions of every module.
pub use composition::{suzuki4, suzuki6, triple_jump6, triple_jump8, yoshida4, yoshida6};
pub use encounter::{
    changeover_weight, changeover_weight_derivative, closest_pair, linear_closest_approach,
    linear_collision_time, merge_pair, mutual_hill_radius,
};
pub use gravity::{accelerations, energy};
pub use invariants::{
    angular_momentum, center_of_mass, inertia_tensor, moment_of_inertia, moment_of_inertia_rate,
    momentum, to_center_of_mass_frame,
};
pub use jacobi::{from_jacobi, kepler_drift, to_jacobi, wisdom_holman};
pub use leapfrog::{leapfrog_dkd, leapfrog_kdk, leapfrog_kdk_compensated};
pub use timescales::{
    hill_radius, min_crossing_time, min_free_fall_time, min_pair_period, pair_eccentricity,
    pair_semi_major_axis, virial_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
