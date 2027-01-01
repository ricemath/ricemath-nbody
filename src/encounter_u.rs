// Uncertain forms of the functions of `encounter` (included by `encounter.rs`).

const CHANGEOVER_NAMES: [&str; 2] = ["r", "r_crit"];
const CHANGEOVER_REASONS: [&str; 2] = [
    "the slope in r is not finite",
    "the slope in r_crit is not finite",
];

/// Shape polynomial `10 y^3 - 15 y^4 + 6 y^5` of the inner branch of the weight.
fn weight_poly(y: f64) -> f64 {
    y * y * y * (10.0 + y * (6.0 * y - 15.0))
}

/// `30 y^2 (1 - y)^2`: the slope of the weight polynomial.
fn slope_poly(y: f64) -> f64 {
    30.0 * y * y * (1.0 - y) * (1.0 - y)
}

/// Slope of `slope_poly`.
fn slope2_poly(y: f64) -> f64 {
    60.0 * y * (1.0 - y) * (1.0 - 2.0 * y)
}

/// Full gradient `[d/dr, d/dr_crit]` of the inner branch (extended outside `0 < y < 1`).
fn changeover_inner_gradient(deriv: bool, r: f64, rc: f64, y: f64) -> [f64; 2] {
    let w = 0.9 * rc;
    let g = slope_poly(y);
    if deriv {
        let g1 = slope2_poly(y);
        [
            g1 / (w * w),
            -g1 * r / (0.81 * rc * rc * rc) - g / (0.9 * rc * rc),
        ]
    } else {
        [g / w, -g * r / (0.9 * rc * rc)]
    }
}

fn changeover_core<T: Float>(
    deriv: bool,
    values: [T; 2],
    u: [f64; 2],
    corr: Option<[[f64; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let value = if deriv {
        changeover_weight_derivative(values[0], values[1])?
    } else {
        changeover_weight(values[0], values[1])?
    };
    let r = values[0].to_f64();
    let rc = values[1].to_f64();
    let y = (r - rc / 10.0) / (rc * 0.9);
    let inner = changeover_inner_gradient(deriv, r, rc, y);
    let mut warning = None;
    if near_low(r, u[0], 0.0, false) {
        warning = Some(warn("r"));
    } else if near_low(rc, u[1], 0.0, true) {
        warning = Some(warn("r_crit"));
    }
    // Seams y = 0 and y = 1: the branch is decided by y; its std_dev comes from r and r_crit.
    let gy = [1.0 / (0.9 * rc), -r / (0.9 * rc * rc)];
    let sd_y = std_dev_of(&gy, &u, corr.as_ref());
    let near0 = y.abs() <= 2.0 * sd_y;
    let near1 = (y - 1.0).abs() <= 2.0 * sd_y;
    let mut g = if y > 0.0 && y < 1.0 {
        inner
    } else {
        [0.0, 0.0]
    };
    if sd_y > 0.0 && (near0 || near1) {
        // Sides: the outer branch (slope 0) and the inner branch at the nominal point.
        let u_side = std_dev_of(&inner, &u, corr.as_ref());
        let mut step = 0.0_f64;
        if near0 {
            let inner0 = if deriv {
                slope_poly(0.0) / (0.9 * rc)
            } else {
                weight_poly(0.0)
            };
            step = step.max(inner0.abs());
        }
        if near1 {
            let (inner1, outer) = if deriv {
                (slope_poly(1.0) / (0.9 * rc), 0.0)
            } else {
                (weight_poly(1.0), 1.0)
            };
            step = step.max((inner1 - outer).abs());
        }
        if warning.is_none() {
            warning = Some(warn("r"));
        }
        if step > 0.01 * u_side {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the output jumps across a branch limit of the changeover",
            }));
        }
        // Keep the nominal gradient zero on the clamped branches. A nearby seam
        // still warrants a warning, but extending the polynomial there changes
        // the first-order derivative of the function being propagated.
        if u_side > 0.0 && y > 0.0 && y < 1.0 {
            let k = (u_side + step) / u_side;
            g = [inner[0] * k, inner[1] * k];
        }
    }
    finish(
        value,
        g,
        &u,
        corr.as_ref(),
        warning,
        strict,
        &CHANGEOVER_REASONS,
    )
}

/// Gives [`changeover_weight`] with the uncertainty of `r` and `r_crit`.
///
/// # Usage
///
/// Pass one [`Measured`] for each input, in the order of the plain function. The value has
/// the same bits as the plain result. The result has a near-limit warning when `r` or `r_crit`
/// is within 2 standard deviations of its range limit, or when `r` is within 2 standard
/// deviations of a branch limit `0.1 r_crit` or `r_crit` (a corner where the slope is 0 on both
/// sides).
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] when the plain call fails, and
/// [`UncertainError::Unavailable`] when no correct standard deviation exists.
///
/// # See also
/// [`changeover_weight`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::changeover_weight_u;
/// use ricemath_nbody::uncertain::Measured;
/// let r = Measured::new(0.5_f64, 0.01).unwrap();
/// let rc = Measured::exact(1.0_f64);
/// let w = changeover_weight_u(r, rc).unwrap();
/// assert!(w.std_dev > 0.0);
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
/// Same as `changeover_weight`; see its sources.
pub fn changeover_weight_u<T: Float>(
    r: Measured<T>,
    r_crit: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let u = [r.std_dev().to_f64(), r_crit.std_dev().to_f64()];
    changeover_core(false, [r.value(), r_crit.value()], u, None, false).map(|p| p.output)
}

/// Gives [`changeover_weight`] with its full gradient, from arrays.
///
/// # Usage
///
/// `values` and `std_devs` hold `r` and `r_crit`; `correlation` is the optional correlation
/// matrix (symmetric, diagonal 1, positive semidefinite). The gradient holds both partial
/// derivatives, also of an exact input.
///
/// # Errors
///
/// Returns [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`] for a bad
/// argument, and the errors of [`changeover_weight_u`].
///
/// # See also
/// [`changeover_weight`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::changeover_weight_propagate;
/// let p = changeover_weight_propagate([0.5_f64, 1.0], [0.01, 0.0], None).unwrap();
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
/// Same as `changeover_weight`; see its sources.
pub fn changeover_weight_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = check_sds(&std_devs, &CHANGEOVER_NAMES)?;
    let c = check_corr(correlation)?;
    changeover_core(false, values, u, c, true)
}

/// Gives [`changeover_weight_derivative`] with the uncertainty of `r` and `r_crit`.
///
/// # Usage
///
/// Same rules as [`changeover_weight_u`]: one [`Measured`] for each input, same order.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] when the plain call fails, and
/// [`UncertainError::Unavailable`] when no correct standard deviation exists.
///
/// # See also
/// [`changeover_weight_derivative`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::changeover_weight_derivative_u;
/// use ricemath_nbody::uncertain::Measured;
/// let r = Measured::new(0.5_f64, 0.01).unwrap();
/// let d = changeover_weight_derivative_u(r, Measured::exact(1.0)).unwrap();
/// assert!(d.std_dev >= 0.0);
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
/// Same as `changeover_weight_derivative`; see its sources.
pub fn changeover_weight_derivative_u<T: Float>(
    r: Measured<T>,
    r_crit: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let u = [r.std_dev().to_f64(), r_crit.std_dev().to_f64()];
    changeover_core(true, [r.value(), r_crit.value()], u, None, false).map(|p| p.output)
}

/// Gives [`changeover_weight_derivative`] with its full gradient, from arrays.
///
/// # Usage
///
/// Same arguments as [`changeover_weight_propagate`].
///
/// # Errors
///
/// Same errors as [`changeover_weight_propagate`].
///
/// # See also
/// [`changeover_weight_derivative`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::changeover_weight_derivative_propagate;
/// let p = changeover_weight_derivative_propagate([0.5_f64, 1.0], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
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
/// Same as `changeover_weight_derivative`; see its sources.
pub fn changeover_weight_derivative_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let u = check_sds(&std_devs, &CHANGEOVER_NAMES)?;
    let c = check_corr(correlation)?;
    changeover_core(true, values, u, c, true)
}

const MUTUAL_NAMES: [&str; 5] = ["a1", "a2", "mu1", "mu2", "mu_central"];
const MUTUAL_REASONS: [&str; 5] = [
    "a1 has no finite slope",
    "a2 has no finite slope",
    "the slope in mu1 is infinite where mu1 + mu2 is 0",
    "the slope in mu2 is infinite where mu1 + mu2 is 0",
    "mu_central has no finite slope",
];

fn mutual_core<T: Float>(
    values: [T; 5],
    u: [f64; 5],
    corr: Option<[[f64; 5]; 5]>,
    strict: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let value = mutual_hill_radius(values[0], values[1], values[2], values[3], values[4])?;
    let [a1, a2, m1, m2, mc] = values.map(Float::to_f64);
    let q = (m1 + m2) / (3.0 * mc);
    let cq = libm::cbrt(q);
    let half_sum = f64::midpoint(a1, a2);
    let dm = half_sum / (3.0 * mc * 3.0 * cq * cq);
    let g = [cq / 2.0, cq / 2.0, dm, dm, -(half_sum * cq) / (3.0 * mc)];
    let mut warning = None;
    let limits = [
        ("a1", true),
        ("a2", true),
        ("mu1", false),
        ("mu2", false),
        ("mu_central", true),
    ];
    for (i, (name, strict_low)) in limits.into_iter().enumerate() {
        if near_low(crate::uncertain::at1(&values, i, T::ZERO).to_f64(), crate::uncertain::at1(&u, i, 0.0), 0.0, strict_low) {
            warning = Some(warn(name));
            break;
        }
    }
    finish(value, g, &u, corr.as_ref(), warning, strict, &MUTUAL_REASONS)
}

/// Gives [`mutual_hill_radius`] with the uncertainty of its five inputs.
///
/// # Usage
///
/// Pass one [`Measured`] for each input, in the order of the plain function. The result has a
/// near-limit warning when an input is within 2 standard deviations of its range limit. When
/// `mu1 + mu2` is 0 the slope in `mu1` and `mu2` is infinite: with a standard deviation above 0
/// on one of them the result is an error with that reason.
///
/// # Errors
///
/// Returns [`UncertainError::Plain`] when the plain call fails, and
/// [`UncertainError::Unavailable`] when an input with a standard deviation above 0 has no finite
/// slope.
///
/// # See also
/// [`mutual_hill_radius`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::mutual_hill_radius_u;
/// use ricemath_nbody::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = mutual_hill_radius_u(m(1.0, 0.01), m(1.1, 0.01), m(3e-6, 1e-7), m(3e-6, 1e-7), m(1.0, 0.0)).unwrap();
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
/// Same as `mutual_hill_radius`; see its sources.
pub fn mutual_hill_radius_u<T: Float>(
    a1: Measured<T>,
    a2: Measured<T>,
    mu1: Measured<T>,
    mu2: Measured<T>,
    mu_central: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [a1, a2, mu1, mu2, mu_central];
    let u = all.map(|m| m.std_dev().to_f64());
    mutual_core(all.map(|m| m.value()), u, None, false).map(|p| p.output)
}

/// Gives [`mutual_hill_radius`] with its full gradient, from arrays.
///
/// # Usage
///
/// `values` and `std_devs` hold the five inputs in the order of the plain function;
/// `correlation` is the optional correlation matrix. When `mu1 + mu2` is 0 the call gives an
/// error also for exact inputs, as the gradient is infinite.
///
/// # Errors
///
/// Returns [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`] for a bad
/// argument, and the errors of [`mutual_hill_radius_u`].
///
/// # See also
/// [`mutual_hill_radius`]: the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::encounter::mutual_hill_radius_propagate;
/// let p = mutual_hill_radius_propagate([1.0_f64, 1.1, 3e-6, 3e-6, 1.0], [0.01, 0.01, 0.0, 0.0, 0.0], None).unwrap();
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
/// Same as `mutual_hill_radius`; see its sources.
pub fn mutual_hill_radius_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let u = check_sds(&std_devs, &MUTUAL_NAMES)?;
    let c = check_corr(correlation)?;
    mutual_core(values, u, c, true)
}

/// Gives [`linear_closest_approach`] with first-order independent standard deviations.
///
/// # Usage
/// Supply measured components in the plain argument order. Outputs: time, then distance.
/// Exact components are not varied. Nominal results retain the plain bits.
/// # Errors
/// Returns the plain error, or an unavailable error for a nonfinite or inconsistent slope.
/// # Examples
/// ```
/// use ricemath_nbody::{encounter::linear_closest_approach_u, uncertain::Measured};
/// let z = [Measured::exact(0.0_f64); 3];
/// let r = [Measured::exact(3.0), Measured::new(2.0, 0.01).unwrap(), Measured::exact(0.0)];
/// let v = [-1.0, 0.0, 0.0].map(Measured::exact);
/// let result = linear_closest_approach_u(z, z, r, v, Measured::exact(5.0)).unwrap();
/// assert!(result[1].std_dev > 0.0);
/// ```
/// # See also
/// [`linear_closest_approach`] is the plain form.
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
/// Same as `linear_closest_approach`; see its sources.
pub fn linear_closest_approach_u<T: Float>(
    r1: [Measured<T>; 3],
    v1: [Measured<T>; 3],
    r2: [Measured<T>; 3],
    v2: [Measured<T>; 3],
    dt: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let plain = linear_closest_approach(
        r1.map(|v| v.value()),
        v1.map(|v| v.value()),
        r2.map(|v| v.value()),
        v2.map(|v| v.value()),
        dt.value(),
    )?;
    let value = plain;
    let [r10, r11, r12] = r1;
    let [v10, v11, v12] = v1;
    let [r20, r21, r22] = r2;
    let [v20, v21, v22] = v2;
    let result = crate::numeric_slope::outputs(
        value,
        [
            r10, r11, r12, v10, v11, v12, r20, r21, r22, v20, v21, v22, dt,
        ],
        [
            "r1[0]", "r1[1]", "r1[2]", "v1[0]", "v1[1]", "v1[2]", "r2[0]", "r2[1]", "r2[2]",
            "v2[0]", "v2[1]", "v2[2]", "dt",
        ],
        |x| {
            let [
                r10,
                r11,
                r12,
                v10,
                v11,
                v12,
                r20,
                r21,
                r22,
                v20,
                v21,
                v22,
                dt,
            ] = *x;
            let result = linear_closest_approach(
                [r10, r11, r12],
                [v10, v11, v12],
                [r20, r21, r22],
                [v20, v21, v22],
                dt,
            )
            .ok()?;
            Some(result)
        },
    )?;
    Ok(result)
}

/// Gives [`linear_collision_time`] with first-order independent standard deviations.
///
/// # Usage
/// Supply measured components in the plain argument order. Outputs: the contact time; no contact returns `None`.
/// Exact components are not varied. Nominal results retain the plain bits.
/// # Errors
/// Returns the plain error, or an unavailable error for a nonfinite or inconsistent slope.
/// # Examples
/// ```
/// use ricemath_nbody::{encounter::linear_collision_time_u, uncertain::Measured};
/// let z = [Measured::exact(0.0_f64); 3];
/// let r = [3.0, 0.0, 0.0].map(Measured::exact);
/// let v = [-1.0, 0.0, 0.0].map(Measured::exact);
/// let result = linear_collision_time_u(z, z, r, v, Measured::new(1.0, 0.01).unwrap(), Measured::exact(5.0)).unwrap().unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`linear_collision_time`] is the plain form.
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
/// Same as `linear_collision_time`; see its sources.
pub fn linear_collision_time_u<T: Float>(
    r1: [Measured<T>; 3],
    v1: [Measured<T>; 3],
    r2: [Measured<T>; 3],
    v2: [Measured<T>; 3],
    radius_sum: Measured<T>,
    dt: Measured<T>,
) -> Result<Option<Uncertain<T>>, UncertainError> {
    let plain = linear_collision_time(
        r1.map(|v| v.value()),
        v1.map(|v| v.value()),
        r2.map(|v| v.value()),
        v2.map(|v| v.value()),
        radius_sum.value(),
        dt.value(),
    )?;
    let Some(plain) = plain else {
        return Ok(None);
    };
    let value = [plain];
    let [r10, r11, r12] = r1;
    let [v10, v11, v12] = v1;
    let [r20, r21, r22] = r2;
    let [v20, v21, v22] = v2;
    let result = crate::numeric_slope::outputs(
        value,
        [
            r10, r11, r12, v10, v11, v12, r20, r21, r22, v20, v21, v22, radius_sum, dt,
        ],
        [
            "r1[0]",
            "r1[1]",
            "r1[2]",
            "v1[0]",
            "v1[1]",
            "v1[2]",
            "r2[0]",
            "r2[1]",
            "r2[2]",
            "v2[0]",
            "v2[1]",
            "v2[2]",
            "radius_sum",
            "dt",
        ],
        |x| {
            let [
                r10,
                r11,
                r12,
                v10,
                v11,
                v12,
                r20,
                r21,
                r22,
                v20,
                v21,
                v22,
                radius_sum,
                dt,
            ] = *x;
            let result = linear_collision_time(
                [r10, r11, r12],
                [v10, v11, v12],
                [r20, r21, r22],
                [v20, v21, v22],
                radius_sum,
                dt,
            )
            .ok()?;
            result.map(|v| [v])
        },
    )?;
    let [result] = result;
    Ok(Some(result))
}

/// Gives [`merge_pair`] with first-order independent standard deviations.
///
/// # Usage
/// Supply measured components in the plain argument order. Outputs: mass parameter, position xyz, then velocity xyz.
/// Exact components are not varied. Nominal results retain the plain bits.
/// # Errors
/// Returns the plain error, or an unavailable error for a nonfinite or inconsistent slope.
/// # Examples
/// ```
/// use ricemath_nbody::{encounter::merge_pair_u, uncertain::Measured};
/// let z = [Measured::exact(0.0_f64); 3];
/// let r = [Measured::new(2.0, 0.01).unwrap(), Measured::exact(0.0), Measured::exact(0.0)];
/// let result = merge_pair_u(Measured::exact(1.0), r, z, Measured::exact(2.0), z, z).unwrap();
/// assert!(result[1].std_dev > 0.0);
/// ```
/// # See also
/// [`merge_pair`] is the plain form.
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
/// Same as `merge_pair`; see its sources.
pub fn merge_pair_u<T: Float>(
    mu1: Measured<T>,
    r1: [Measured<T>; 3],
    v1: [Measured<T>; 3],
    mu2: Measured<T>,
    r2: [Measured<T>; 3],
    v2: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 7], UncertainError> {
    let plain = merge_pair(
        mu1.value(),
        r1.map(|v| v.value()),
        v1.map(|v| v.value()),
        mu2.value(),
        r2.map(|v| v.value()),
        v2.map(|v| v.value()),
    )?;
    let (mu, r, v) = plain;
    let [rx, ry, rz] = r;
    let [vx, vy, vz] = v;
    let value = [mu, rx, ry, rz, vx, vy, vz];
    let [r10, r11, r12] = r1;
    let [v10, v11, v12] = v1;
    let [r20, r21, r22] = r2;
    let [v20, v21, v22] = v2;
    let result = crate::numeric_slope::outputs(
        value,
        [
            mu1, r10, r11, r12, v10, v11, v12, mu2, r20, r21, r22, v20, v21, v22,
        ],
        [
            "mu1", "r1[0]", "r1[1]", "r1[2]", "v1[0]", "v1[1]", "v1[2]", "mu2", "r2[0]", "r2[1]",
            "r2[2]", "v2[0]", "v2[1]", "v2[2]",
        ],
        |x| {
            let [
                mu1,
                r10,
                r11,
                r12,
                v10,
                v11,
                v12,
                mu2,
                r20,
                r21,
                r22,
                v20,
                v21,
                v22,
            ] = *x;
            let result = merge_pair(
                mu1,
                [r10, r11, r12],
                [v10, v11, v12],
                mu2,
                [r20, r21, r22],
                [v20, v21, v22],
            )
            .ok()?;
            let (mu, r, v) = result;
            let [rx, ry, rz] = r;
            let [vx, vy, vz] = v;
            Some([mu, rx, ry, rz, vx, vy, vz])
        },
    )?;
    Ok(result)
}
