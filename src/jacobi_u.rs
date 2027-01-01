// Independent uncertainty forms, included by the plain module.
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// Gives [`kepler_drift`] with first-order independent standard deviations.
///
/// # Usage
/// Supply measured components in the plain argument order. Outputs: position xyz, then velocity xyz.
/// Exact components are not varied. Nominal results retain the plain bits.
/// # Errors
/// Returns the plain error, or an unavailable error for a nonfinite or inconsistent slope.
/// # Examples
/// ```
/// use ricemath_nbody::{jacobi::kepler_drift_u, uncertain::Measured};
/// let r = [1.0_f64, 0.0, 0.0].map(Measured::exact);
/// let v = [0.0, 1.0, 0.0].map(Measured::exact);
/// let result = kepler_drift_u(Measured::exact(1.0), r, v, Measured::new(0.3, 0.001).unwrap()).unwrap();
/// assert!(result[0].std_dev > 0.0);
/// ```
/// # See also
/// [`kepler_drift`] is the plain form.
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
/// Kind: derived. Method: `docs/methods/uncertain-rest.md#kepler_drift_u`
/// - No outside source is named; the method file holds the derivation.
pub fn kepler_drift_u<T: Float>(
    gm: Measured<T>,
    pos: [Measured<T>; 3],
    vel: [Measured<T>; 3],
    dt: Measured<T>,
) -> Result<[Uncertain<T>; 6], UncertainError> {
    let plain = kepler_drift(
        gm.value(),
        pos.map(|v| v.value()),
        vel.map(|v| v.value()),
        dt.value(),
    )?;
    let [r, v] = plain;
    let [rx, ry, rz] = r;
    let [vx, vy, vz] = v;
    let value = [rx, ry, rz, vx, vy, vz];
    let [pos0, pos1, pos2] = pos;
    let [vel0, vel1, vel2] = vel;
    let result = crate::numeric_slope::outputs(
        value,
        [gm, pos0, pos1, pos2, vel0, vel1, vel2, dt],
        [
            "gm", "pos[0]", "pos[1]", "pos[2]", "vel[0]", "vel[1]", "vel[2]", "dt",
        ],
        |x| {
            let [gm, pos0, pos1, pos2, vel0, vel1, vel2, dt] = *x;
            let result = kepler_drift(gm, [pos0, pos1, pos2], [vel0, vel1, vel2], dt).ok()?;
            let [r, v] = result;
            let [rx, ry, rz] = r;
            let [vx, vy, vz] = v;
            Some([rx, ry, rz, vx, vy, vz])
        },
    )?;
    Ok(result)
}
