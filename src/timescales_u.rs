// Uncertain forms of the functions of `timescales` (included by `timescales.rs`).

const HILL_NAMES: [&str; 4] = ["a", "e", "mu_body", "mu_central"];
const HILL_REASONS: [&str; 4] = [
    "a has no finite slope",
    "e has no finite slope",
    "the slope in mu_body is infinite where mu_body is 0",
    "mu_central has no finite slope",
];

fn hill_core<T: Float>(
    values: [T; 4],
    u: [f64; 4],
    corr: Option<[[f64; 4]; 4]>,
    strict: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let value = hill_radius(values[0], values[1], values[2], values[3])?;
    let [a, e, mb, mc] = values.map(Float::to_f64);
    let q = mb / (3.0 * mc);
    let cq = libm::cbrt(q);
    let g = [
        (1.0 - e) * cq,
        -a * cq,
        a * (1.0 - e) / (3.0 * mc * 3.0 * cq * cq),
        -(a * (1.0 - e) * cq) / (3.0 * mc),
    ];
    let mut warning = None;
    if near_low(a, u[0], 0.0, true) {
        warning = Some(warn("a"));
    } else if near_low(e, u[1], 0.0, false) || near_high(e, u[1], 1.0) {
        warning = Some(warn("e"));
    } else if near_low(mb, u[2], 0.0, false) {
        warning = Some(warn("mu_body"));
    } else if near_low(mc, u[3], 0.0, true) {
        warning = Some(warn("mu_central"));
    }
    finish(value, g, &u, corr.as_ref(), warning, strict, &HILL_REASONS)
}

/// Gives [`hill_radius`] with the uncertainty of its four inputs.
///
/// # Usage
///
/// Pass one [`Measured`] for each input, in the order of the plain function. The result has a
/// near-limit warning when an input is within 2 standard deviations of its range limit. At
/// `mu_body = 0` the slope in `mu_body` is infinite: with a standard deviation above 0 on
/// `mu_body` the result is an error with that reason.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] when the plain call fails, and
/// [`UncertainError::Unavailable`] when an input with a standard deviation above 0 has no finite
/// slope.
///
/// # See also
/// [`hill_radius`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::timescales::hill_radius_u;
/// use ricemath_nbody::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = hill_radius_u(m(1.0, 0.01), m(0.1, 0.01), m(3e-6, 1e-7), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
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
/// Same as `hill_radius`; see its sources.
pub fn hill_radius_u<T: Float>(
    a: Measured<T>,
    e: Measured<T>,
    mu_body: Measured<T>,
    mu_central: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [a, e, mu_body, mu_central];
    let u = all.map(|m| m.std_dev().to_f64());
    hill_core(all.map(|m| m.value()), u, None, false).map(|p| p.output)
}

/// Gives [`hill_radius`] with its full gradient, from arrays.
///
/// # Usage
///
/// `values` and `std_devs` hold the four inputs in the order of the plain function;
/// `correlation` is the optional correlation matrix. At `mu_body = 0` the call gives an error
/// also for exact inputs, as the gradient is infinite.
///
/// # Errors
///
/// Returns [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`] for a bad
/// argument, and the errors of [`hill_radius_u`].
///
/// # See also
/// [`hill_radius`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::timescales::hill_radius_propagate;
/// let p = hill_radius_propagate([1.0_f64, 0.1, 3e-6, 1.0], [0.01, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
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
/// Same as `hill_radius`; see its sources.
pub fn hill_radius_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let u = check_sds(&std_devs, &HILL_NAMES)?;
    let c = check_corr(correlation)?;
    hill_core(values, u, c, true)
}

/// Gives [`pair_semi_major_axis`] with first-order independent standard deviations.
///
/// # Usage
/// Supply measured components in the plain argument order. Outputs: the scalar output.
/// Exact components are not varied. Nominal results retain the plain bits.
/// # Errors
/// Returns the plain error, or an unavailable error for a nonfinite or inconsistent slope.
/// # Examples
/// ```
/// use ricemath_nbody::{timescales::pair_semi_major_axis_u, uncertain::Measured};
/// let r = [2.0_f64, 0.0, 0.0].map(Measured::exact);
/// let v = [0.0, 0.5, 0.0].map(Measured::exact);
/// let result = pair_semi_major_axis_u(Measured::new(1.0, 0.001).unwrap(), r, v).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`pair_semi_major_axis`] is the plain form.
/// # Units
/// Values and standard deviations use the units of the corresponding plain fields.
/// # Domain
/// The nominal domain is that of the plain call; standard deviations are finite and nonnegative.
/// # Float types
/// `f32` and `f64`. Slopes use `f64` and standard deviations round once.
///
/// Precision: central differences must agree from both sides and at two step widths.
/// A near-domain-limit warning uses two input standard deviations. Correlations are not represented.
///
/// # References
///
/// Same as `pair_semi_major_axis`; see its sources.
pub fn pair_semi_major_axis_u<T: Float>(
    mu_pair: Measured<T>,
    dr: [Measured<T>; 3],
    dv: [Measured<T>; 3],
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pair_semi_major_axis(
        mu_pair.value(),
        dr.map(|v| v.value()),
        dv.map(|v| v.value()),
    )?;
    let value = [plain];
    let [dr0, dr1, dr2] = dr;
    let [dv0, dv1, dv2] = dv;
    let result = crate::numeric_slope::outputs(
        value,
        [mu_pair, dr0, dr1, dr2, dv0, dv1, dv2],
        [
            "mu_pair", "dr[0]", "dr[1]", "dr[2]", "dv[0]", "dv[1]", "dv[2]",
        ],
        |x| {
            let [mu_pair, dr0, dr1, dr2, dv0, dv1, dv2] = *x;
            let result = pair_semi_major_axis(mu_pair, [dr0, dr1, dr2], [dv0, dv1, dv2]).ok()?;
            Some([result])
        },
    )?;
    let [result] = result;
    Ok(result)
}

/// Gives [`pair_eccentricity`] with first-order independent standard deviations.
///
/// # Usage
/// Supply measured components in the plain argument order. Outputs: the scalar output.
/// Exact components are not varied. Nominal results retain the plain bits.
/// # Errors
/// Returns the plain error, or an unavailable error for a nonfinite or inconsistent slope.
/// # Examples
/// ```
/// use ricemath_nbody::{timescales::pair_eccentricity_u, uncertain::Measured};
/// let r = [2.0_f64, 0.0, 0.0].map(Measured::exact);
/// let v = [0.0, 0.5, 0.0].map(Measured::exact);
/// let result = pair_eccentricity_u(Measured::new(1.0, 0.001).unwrap(), r, v).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`pair_eccentricity`] is the plain form.
/// # Units
/// Values and standard deviations use the units of the corresponding plain fields.
/// # Domain
/// The nominal domain is that of the plain call; standard deviations are finite and nonnegative.
/// # Float types
/// `f32` and `f64`. Slopes use `f64` and standard deviations round once.
///
/// Precision: central differences must agree from both sides and at two step widths.
/// A near-domain-limit warning uses two input standard deviations. Correlations are not represented.
///
/// # References
///
/// Same as `pair_eccentricity`; see its sources.
pub fn pair_eccentricity_u<T: Float>(
    mu_pair: Measured<T>,
    dr: [Measured<T>; 3],
    dv: [Measured<T>; 3],
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pair_eccentricity(
        mu_pair.value(),
        dr.map(|v| v.value()),
        dv.map(|v| v.value()),
    )?;
    let value = [plain];
    let [dr0, dr1, dr2] = dr;
    let [dv0, dv1, dv2] = dv;
    let result = crate::numeric_slope::outputs(
        value,
        [mu_pair, dr0, dr1, dr2, dv0, dv1, dv2],
        [
            "mu_pair", "dr[0]", "dr[1]", "dr[2]", "dv[0]", "dv[1]", "dv[2]",
        ],
        |x| {
            let [mu_pair, dr0, dr1, dr2, dv0, dv1, dv2] = *x;
            let result = pair_eccentricity(mu_pair, [dr0, dr1, dr2], [dv0, dv1, dv2]).ok()?;
            Some([result])
        },
    )?;
    let [result] = result;
    Ok(result)
}
