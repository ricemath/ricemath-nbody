//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A plain call takes plain numbers and does not use this module. A `_u` call takes one
//! [`Measured`] (value and standard deviation) for each real input and returns an
//! [`Uncertain`] result: the plain value, the propagated standard deviation and an optional
//! near-limit warning. The standard deviation is the first-order propagation
//! `sum_ij g_i g_j u_i u_j r_ij` with exact partial derivatives `g`, standard deviations `u`
//! and correlation matrix `r` (identity when none is given).

use crate::Error;
use crate::float::Float;
use core::fmt;

/// A measured number: a value and its standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The value is not checked here: the function that receives it
    /// checks the range, as the plain call does.
    ///
    /// # Usage
    ///
    /// Make one for each real input of a `_u` function.
    ///
    /// # Errors
    ///
    /// Returns [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # See also
    /// [`Measured::exact`]: an input with no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_nbody::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(1.0_f64, -0.1).is_err());
    /// ```
    ///
    /// # References
    ///
    /// Kind: definition. Method: docs/methods/uncertain.md#measurednew
    /// - No outside source is named; the section of the method file holds the derivation.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes a measured number with standard deviation 0 (an exact input).
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # See also
    /// [`Measured::new`]: the checked constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_nbody::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # References
    ///
    /// Kind: definition. Method: docs/methods/uncertain.md#measuredexact
    /// - No outside source is named; the section of the method file holds the derivation.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Reads the value back.
    ///
    /// # See also
    /// [`Measured::new`]: the checked constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_nbody::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # References
    ///
    /// Kind: definition. Method: docs/methods/uncertain.md#measuredvalue
    /// - No outside source is named; the section of the method file holds the derivation.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation back.
    ///
    /// # See also
    /// [`Measured::new`]: the checked constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_nbody::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # References
    ///
    /// Kind: definition. Method: docs/methods/uncertain.md#measuredstd_dev
    /// - No outside source is named; the section of the method file holds the derivation.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input,
    /// or comes near a corner of the function.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// A warning, or none.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when unknown).
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output with its standard deviation.
    pub output: Uncertain<T>,
    /// The full partial derivatives, one for each input (also of an exact input).
    pub gradient: [T; N],
}

/// Reads `a[i]`; the index is always below `N`, so the fallback `d` is never used.
pub(crate) fn at1<T: Copy, const N: usize>(a: &[T; N], i: usize, d: T) -> T {
    a.get(i).copied().unwrap_or(d)
}

/// Reads `m[i][j]`; the indices are always below `N`, so the fallback `d` is never used.
pub(crate) fn at2<T: Copy, const N: usize>(m: &[[T; N]; N], i: usize, j: usize, d: T) -> T {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(d)
}

/// Writes `m[i][j]`; the indices are always below `N`.
fn put2<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(cell) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *cell = v;
    }
}

/// Checks the standard deviations and converts them to `f64`.
pub(crate) fn check_sds<T: Float, const N: usize>(
    sds: &[T; N],
    names: &[&'static str; N],
) -> Result<[f64; N], UncertainError> {
    let mut out = [0.0; N];
    for ((sd, name), o) in sds.iter().zip(names).zip(out.iter_mut()) {
        if !(sd.is_finite() && *sd >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *o = sd.to_f64();
    }
    Ok(out)
}

/// Checks a correlation matrix (symmetric, unit diagonal, positive semidefinite).
pub(crate) fn check_corr<T: Float, const N: usize>(
    corr: Option<&[[T; N]; N]>,
) -> Result<Option<[[f64; N]; N]>, UncertainError> {
    let Some(c) = corr else { return Ok(None) };
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let mut a = [[0.0; N]; N];
    for (arow, crow) in a.iter_mut().zip(c) {
        for (cell, x) in arow.iter_mut().zip(crow) {
            if !x.is_finite() {
                return bad("is not finite");
            }
            *cell = x.to_f64();
        }
    }
    let tol = 1e-12;
    for i in 0..N {
        if (at2(&a, i, i, 0.0) - 1.0).abs() > tol {
            return bad("must have 1 on the diagonal");
        }
        for j in 0..i {
            if (at2(&a, i, j, 0.0) - at2(&a, j, i, 0.0)).abs() > tol {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky with tolerance: a zero pivot needs a zero rest of its column.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at2(&a, j, j, 0.0);
        for k in 0..j {
            let lk = at2(&l, j, k, 0.0);
            d -= lk * lk;
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        if d <= tol {
            for i in j + 1..N {
                if chol_rest(&a, &l, i, j).abs() > 1e-9 {
                    return bad("is not positive semidefinite");
                }
            }
        } else {
            let root = d.sqrt();
            put2(&mut l, j, j, root);
            for i in j + 1..N {
                let s = chol_rest(&a, &l, i, j);
                put2(&mut l, i, j, s / root);
            }
        }
    }
    Ok(Some(a))
}

/// `a[i][j]` minus the products `l[i][k] * l[j][k]` for `k < j`, taken in order.
fn chol_rest<const N: usize>(a: &[[f64; N]; N], l: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    let mut s = at2(a, i, j, 0.0);
    for k in 0..j {
        s -= at2(l, i, k, 0.0) * at2(l, j, k, 0.0);
    }
    s
}

/// Standard deviation `sqrt(sum g_i g_j u_i u_j r_ij)`; exact inputs add nothing.
pub(crate) fn std_dev_of<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        if at1(u, i, 0.0) == 0.0 {
            continue;
        }
        for j in 0..N {
            if at1(u, j, 0.0) == 0.0 {
                continue;
            }
            let rij = match r {
                Some(m) => at2(m, i, j, 0.0),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += at1(g, i, 0.0) * at1(g, j, 0.0) * at1(u, i, 0.0) * at1(u, j, 0.0) * rij;
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// Finishes a one-output call: finds an input without a single finite slope, then builds the
/// result. `strict` is the `_propagate` rule (an exact input counts too).
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
    strict: bool,
    reasons: &[&'static str; N],
) -> Result<Propagated<T, N>, UncertainError> {
    for i in 0..N {
        if !at1(&g, i, 0.0).is_finite() && (strict || at1(u, i, 0.0) > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: at1(reasons, i, ""),
            }));
        }
    }
    let sd = std_dev_of(&g, u, r);
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the std_dev is not finite",
        }));
    }
    let mut gradient = [T::ZERO; N];
    for (slot, gi) in gradient.iter_mut().zip(g) {
        *slot = T::from_f64(if gi.is_finite() { gi } else { 0.0 });
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        gradient,
    })
}

/// True when `v - 2 sd` leaves a lower bound (`strict`: the bound itself is outside).
pub(crate) fn near_low(v: f64, sd: f64, bound: f64, strict: bool) -> bool {
    let low = v - 2.0 * sd;
    if strict { low <= bound } else { low < bound }
}

/// True when `v + 2 sd` reaches an upper bound that is not in the range.
pub(crate) fn near_high(v: f64, sd: f64, bound: f64) -> bool {
    v + 2.0 * sd >= bound
}

pub(crate) fn warn(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}
