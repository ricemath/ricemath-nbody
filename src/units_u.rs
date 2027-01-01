// Uncertain forms of the functions of `units` (included by `units.rs`).

/// The result of [`henon_units_hm86_u`]: each unit with its uncertainty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitSystemU<T> {
    /// The length unit (the virial radius).
    pub length: Field<T>,
    /// The mass unit (the total mass).
    pub mass: Field<T>,
    /// The time unit.
    pub time: Field<T>,
}

const HENON_NAMES: [&str; 3] = ["total_mass", "virial_radius", "g"];

fn henon_core<T: Float>(
    values: [T; 3],
    u: [f64; 3],
    corr: Option<[[f64; 3]; 3]>,
) -> Result<UnitSystemU<T>, UncertainError> {
    let system = henon_units_hm86(values[0], values[1], values[2])?;
    let [m, r, g] = values.map(Float::to_f64);
    let t = system.time.to_f64();
    let mut warning = None;
    for (i, name) in HENON_NAMES.into_iter().enumerate() {
        if near_low(crate::uncertain::at1(&values, i, T::ZERO).to_f64(), crate::uncertain::at1(&u, i, 0.0), 0.0, true) {
            warning = Some(warn(name));
            break;
        }
    }
    let field = |value: T, grad: [f64; 3]| -> Field<T> {
        let sd = std_dev_of(&grad, &u, corr.as_ref());
        let rounded_sd = T::from_f64(sd);
        if sd.is_finite() && rounded_sd.is_finite() {
            Ok(Uncertain {
                value,
                std_dev: rounded_sd,
                warning,
            })
        } else {
            Err(Unavailable {
                reason: "the std_dev is not finite",
            })
        }
    };
    Ok(UnitSystemU {
        length: field(system.length, [0.0, 1.0, 0.0]),
        mass: field(system.mass, [1.0, 0.0, 0.0]),
        time: field(
            system.time,
            [-t / (2.0 * m), 3.0 * t / (2.0 * r), -t / (2.0 * g)],
        ),
    })
}

/// Gives [`henon_units_hm86`] with the uncertainty of its three inputs.
///
/// # Usage
///
/// Pass one [`Measured`] for each input, in the order of the plain function. Each unit is a
/// [`Field`]. The values have the same bits as the plain result. An input within 2 standard
/// deviations of 0 gives a near-limit warning.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] when the plain call fails.
///
/// # See also
/// [`henon_units_hm86`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::units::henon_units_hm86_u;
/// use ricemath_nbody::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let u = henon_units_hm86_u(m(1.0, 0.01), m(1.0, 0.02), Measured::exact(1.0)).unwrap();
/// assert!(u.time.unwrap().std_dev > 0.0);
/// ```
///
/// # Units
///
/// Each `std_dev` has the unit of its input (for a temperature a difference); the value and its
/// `std_dev` have the unit of the plain result.
///
/// # Domain
///
/// The same as the plain function: a nominal value outside its range is an error. Each `std_dev`
/// is finite and not negative.
///
/// # Float types
///
/// `f32` and `f64`; the derivatives use `f64` and round once at the end.
///
/// # References
///
/// Same as `henon_units_hm86`; see its sources.
pub fn henon_units_hm86_u<T: Float>(
    total_mass: Measured<T>,
    virial_radius: Measured<T>,
    g: Measured<T>,
) -> Result<UnitSystemU<T>, UncertainError> {
    let all = [total_mass, virial_radius, g];
    let u = all.map(|m| m.std_dev().to_f64());
    henon_core(all.map(|m| m.value()), u, None)
}

/// Gives [`henon_units_hm86`] from arrays, with an optional correlation matrix.
///
/// # Usage
///
/// `values` and `std_devs` hold the three inputs in the order of the plain function.
/// The function has three outputs, so each unit carries its own standard deviation.
///
/// # Errors
///
/// Returns [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`] for a bad
/// argument, and the errors of [`henon_units_hm86_u`].
///
/// # See also
/// [`henon_units_hm86`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::units::henon_units_hm86_propagate;
/// let u = henon_units_hm86_propagate([1.0_f64, 1.0, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(u.time.unwrap().std_dev > 0.0);
/// ```
///
/// # Units
///
/// Each `std_dev` has the unit of its input (for a temperature a difference); the value and its
/// `std_dev` have the unit of the plain result.
///
/// # Domain
///
/// The same as the plain function: a nominal value outside its range is an error. Each `std_dev`
/// is finite and not negative.
///
/// # Float types
///
/// `f32` and `f64`.
///
/// # References
///
/// Same as `henon_units_hm86`; see its sources.
pub fn henon_units_hm86_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<UnitSystemU<T>, UncertainError> {
    let u = check_sds(&std_devs, &HENON_NAMES)?;
    let c = check_corr(correlation)?;
    henon_core(values, u, c)
}
