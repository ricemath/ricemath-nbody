//! Standard N-body (Henon) units: `G = 1`, total mass 1, total energy `-1/4`.
//!
//! Sources: M. Henon (1971), the origin of the units; D. C. Heggie and R. D. Mathieu,
//! "Standardised units and time scales" (1986), the convention. Read: none; locator missing.
//! The crate is unit-neutral (`mu = G m`); a [`UnitSystem`] only records the size of the three
//! base units, so the caller converts. No table of physical constants is used: the caller gives `g`.

use crate::error::{Error, check_len, check_mu, check_vectors, invalid, no_value};
use crate::float::Float;
use crate::gravity::energy;
use crate::invariants::to_center_of_mass_frame;
use crate::uncertain::{
    Field, Measured, Unavailable, Uncertain, UncertainError, check_corr, check_sds, near_low,
    std_dev_of, warn,
};

/// The physical size of one length unit, mass unit and time unit of a system.
///
/// Units: whatever the caller uses for `G`; `time = sqrt(length^3 / (g mass))`. Valid range:
/// every field finite and above 0 (the functions of this module check it).
/// Citation: Heggie and Mathieu 1986; read: none; locator missing.
/// ```
/// let u = ricemath_nbody::units::UnitSystem { length: 2.0_f64, mass: 3.0, time: 4.0 };
/// assert_eq!(u.length, 2.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitSystem<T> {
    /// One length unit in the caller's length unit.
    pub length: T,
    /// One mass unit in the caller's mass unit (in `to_henon_hm86`: in units of `G m`).
    pub mass: T,
    /// One time unit in the caller's time unit.
    pub time: T,
}

fn positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and above 0"))
    }
}

/// The Henon unit system from the physical total mass, virial radius and `G`.
///
/// Units: `total_mass` in `M`, `virial_radius` in `L`, `g` in `L^3 / (M t^2)`; the result has
/// `length = virial_radius`, `mass = total_mass` and `time = sqrt(length^3 / (g mass))`.
/// Valid range: all three finite and above 0.
/// Citation: Heggie and Mathieu 1986; read: none; locator missing.
///
/// # Usage
/// Convert a system to or from Henon units; see the first lines above.
/// # Errors
/// [`Error::InvalidInput`] for `total_mass`, `virial_radius` or `g` (in this order) that is not
/// finite and above 0; [`Error::NoValue`] if the time is not finite.
///
/// # Examples
/// ```
/// use ricemath_nbody::units::henon_units_hm86;
/// let u = henon_units_hm86(4.0_f64, 1.0, 1.0).unwrap();
/// assert_eq!(u.time, 0.5); // sqrt(1 / 4)
/// ```
/// # See also
/// [`crate::to_center_of_mass_frame`]: the frame shift used first.
/// # Units
/// `total_mass` in `M`; `virial_radius` in `L`; `g` in `L^3 / (M t^2)`.
/// # Domain
/// all three finite and above 0.
/// # Float types
/// `f32` and `f64`; rounding errors scale with `T::EPSILON`.
///
/// # References
///
/// Kind: definition. Method: `docs/methods/units.md#henon_units_hm86`
/// - Heggie, D. C. and Mathieu, R. D. (1986), Standardised units and time scales: locator missing; read: none; role: see-also.
pub fn henon_units_hm86<T: Float>(
    total_mass: T,
    virial_radius: T,
    g: T,
) -> Result<UnitSystem<T>, Error> {
    positive("total_mass", total_mass)?;
    positive("virial_radius", virial_radius)?;
    positive("g", g)?;
    let time = (virial_radius * virial_radius * virial_radius / (g * total_mass)).sqrt();
    if !(time.is_finite() && time > T::ZERO) {
        return Err(no_value("the time unit is not a finite positive value"));
    }
    Ok(UnitSystem {
        length: virial_radius,
        mass: total_mass,
        time,
    })
}

/// Shift to the center-of-mass frame and scale to total mass 1 and total energy `-1/4` (`G = 1`).
///
/// Units: `mu = G m` in `L^3/t^2`, `pos` in `L`, `vel` in `L/t`. On return `mu` sums to 1 and the
/// energy is `-1/4`. The result holds the old size of the units: `mass` is the old total `mu`,
/// `length = mass^2 / (4 |E|)` with `E` the energy (G times) before scaling, and
/// `time = sqrt(length^3 / mass)`. Valid range: `mu` finite, at least 0, total above 0;
/// bound system (energy below 0); bodies not coincident.
/// Citation: Heggie and Mathieu 1986; read: none; locator missing.
///
/// # Usage
/// Convert a system to or from Henon units; see the first lines above.
/// # Errors
/// [`Error::InvalidInput`] for invalid `mu`, `pos` or `vel` (in this order), or a total of `mu`
/// that is 0. [`Error::NoValue`] if the energy is not below 0 or a result is not finite. The
/// slices are not scaled on error; they may be shifted to the center-of-mass frame.
///
/// # Examples
/// ```
/// use ricemath_nbody::units::to_henon_hm86;
/// let (mut mu, mut pos, mut vel) = ([1.0_f64, 1.0], [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]], [[0.0; 3]; 2]);
/// let u = to_henon_hm86(&mut mu, &mut pos, &mut vel).unwrap();
/// assert_eq!(u.mass, 2.0);
/// assert_eq!(mu, [0.5, 0.5]);
/// ```
/// # See also
/// [`crate::to_center_of_mass_frame`]: the frame shift used first.
/// # Units
/// `mu = G m` in `L^3/t^2`; `pos` in `L`; `vel` in `L/t`.
/// # Domain
/// `mu` finite, at least 0, total above 0; bound system.
/// # Float types
/// `f32` and `f64`; rounding errors scale with `T::EPSILON`.
///
/// # References
///
/// Kind: derived. Method: `docs/methods/units.md#to_henon_hm86`
/// - Heggie, D. C. and Mathieu, R. D. (1986), Standardised units and time scales: locator missing; read: none; role: see-also.
pub fn to_henon_hm86<T: Float>(
    mu: &mut [T],
    pos: &mut [[T; 3]],
    vel: &mut [[T; 3]],
) -> Result<UnitSystem<T>, Error> {
    check_mu(mu)?;
    check_vectors("pos", pos, mu.len())?;
    check_vectors("vel", vel, mu.len())?;
    let mass = mu.iter().fold(T::ZERO, |s, &m| s + m);
    positive("mu", mass)?;
    to_center_of_mass_frame(mu, pos, vel)?;
    let e = energy(mu, pos, vel, T::ZERO)?;
    if e >= T::ZERO {
        return Err(no_value("the system is not bound (energy at least 0)"));
    }
    let length = -(mass * mass) / (T::from_f64(4.0) * e);
    let time = (length * length * length / mass).sqrt();
    if !(length.is_finite() && length > T::ZERO && time.is_finite() && time > T::ZERO) {
        return Err(no_value("a unit size is not a finite positive value"));
    }
    let unit = UnitSystem { length, mass, time };
    unit.from_physical(pos, vel)?;
    for m in mu.iter_mut() {
        *m = *m / mass;
    }
    Ok(unit)
}

impl<T: Float> UnitSystem<T> {
    fn check(&self, pos: &[[T; 3]], vel: &[[T; 3]]) -> Result<(), Error> {
        positive("length", self.length)?;
        positive("mass", self.mass)?;
        positive("time", self.time)?;
        check_vectors("pos", pos, pos.len())?;
        check_len("vel", vel.len(), pos.len())?;
        check_vectors("vel", vel, pos.len())
    }

    /// Unit system to the caller's units: `pos *= length`, `vel *= length / time`.
    ///
    /// Units: `pos` and `vel` in system units on entry, in `L` and `L/t` on return.
    /// Valid range: the fields of `self` finite and above 0; `pos` and `vel` finite, same length.
    /// Citation: Heggie and Mathieu 1986; read: none; locator missing.
    ///
    /// # Usage
    /// Convert a system to or from Henon units; see the first lines above.
    /// # Errors
    /// [`Error::InvalidInput`] for a field (`length`, `mass`, `time`), then `pos`, then `vel`.
    /// [`Error::NoValue`] if a result is not finite (slices unchanged).
    ///
    /// # Examples
    /// ```
    /// use ricemath_nbody::units::UnitSystem;
    /// let u = UnitSystem { length: 2.0_f64, mass: 1.0, time: 4.0 };
    /// let (mut pos, mut vel) = ([[1.0, 0.0, 0.0]], [[1.0, 0.0, 0.0]]);
    /// u.to_physical(&mut pos, &mut vel).unwrap();
    /// assert_eq!((pos[0][0], vel[0][0]), (2.0, 0.5));
    /// ```
    /// # See also
    /// [`crate::to_center_of_mass_frame`]: the frame shift used first.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/units.md#unitsystemto_physical`
    /// - No outside source is named; the method file holds the derivation.
    pub fn to_physical(&self, pos: &mut [[T; 3]], vel: &mut [[T; 3]]) -> Result<(), Error> {
        self.check(pos, vel)?;
        Self::apply(pos, vel, self.length, self.length / self.time)
    }

    /// The inverse of [`UnitSystem::to_physical`]: `pos /= length`, `vel /= length / time`.
    ///
    /// Units: `pos` in `L` and `vel` in `L/t` on entry, in system units on return.
    /// Valid range and errors: as for [`UnitSystem::to_physical`].
    /// Citation: Heggie and Mathieu 1986; read: none; locator missing.
    ///
    /// # Usage
    /// Convert a system to or from Henon units; see the first lines above.
    /// # Errors
    /// As [`UnitSystem::to_physical`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_nbody::units::UnitSystem;
    /// let u = UnitSystem { length: 2.0_f64, mass: 1.0, time: 4.0 };
    /// let (mut pos, mut vel) = ([[2.0, 0.0, 0.0]], [[0.5, 0.0, 0.0]]);
    /// u.from_physical(&mut pos, &mut vel).unwrap();
    /// assert_eq!((pos[0][0], vel[0][0]), (1.0, 1.0));
    /// ```
    /// # See also
    /// [`crate::to_center_of_mass_frame`]: the frame shift used first.
    ///
    /// # References
    ///
    /// Kind: definition. Method: `docs/methods/units.md#unitsystemfrom_physical`
    /// - No outside source is named; the method file holds the derivation.
    pub fn from_physical(&self, pos: &mut [[T; 3]], vel: &mut [[T; 3]]) -> Result<(), Error> {
        self.check(pos, vel)?;
        Self::apply(pos, vel, T::ONE / self.length, self.time / self.length)
    }

    fn apply(pos: &mut [[T; 3]], vel: &mut [[T; 3]], fp: T, fv: T) -> Result<(), Error> {
        let ok = pos.iter().flatten().all(|&x| (x * fp).is_finite())
            && vel.iter().flatten().all(|&x| (x * fv).is_finite());
        if !(ok && fp.is_finite() && fv.is_finite()) {
            return Err(no_value("a converted value is not finite"));
        }
        for x in pos.iter_mut().flatten() {
            *x = *x * fp;
        }
        for x in vel.iter_mut().flatten() {
            *x = *x * fv;
        }
        Ok(())
    }
}
include!("units_u.rs");

#[rustfmt::skip]
#[path = "generated/units.rs"]
mod forms;
pub use forms::*;
