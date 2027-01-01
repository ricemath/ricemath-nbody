//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A plain call takes plain numbers and does not use this module. A `_u` call takes one
//! [`Measured`] (value and standard deviation) for each real input and returns an
//! [`Uncertain`] result: the plain value, the propagated standard deviation and an optional
//! near-limit warning. The standard deviation is the first-order propagation
//! `sum_ij g_i g_j u_i u_j r_ij` with partial derivatives `g`, standard deviations `u`
//! and correlation matrix `r` (identity when none is given). The fixed-field forms use
//! independent inputs and checked numerical slopes, except for the analytic product rule
//! of vector scaling. They return marginal errors, without output correlations.
//!
//! The types [`Measured`], [`Uncertain`], [`Warning`], [`WarningKind`], [`Unavailable`] and
//! [`Field`] are shared by the ricemath libraries: they come from `ricemath-core`
//! (`ricemath_core::measured`). [`UncertainError`] stays local.

use crate::Error;
use crate::float::Float;
use core::fmt;

// The shared measured-value types of the number crate (alias `num_core`), at each present path.
pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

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

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            // The shared enum is non-exhaustive; a new variant has no text here yet.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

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
    if var.is_nan() {
        var
    } else if var > 0.0 {
        libm::sqrt(var)
    } else {
        0.0
    }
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
    let rounded_sd = T::from_f64(sd);
    if !sd.is_finite() || !rounded_sd.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the std_dev is not finite",
        }));
    }
    let mut gradient = [T::ZERO; N];
    for (i, (slot, gi)) in gradient.iter_mut().zip(g).enumerate() {
        let rounded = T::from_f64(gi);
        if !rounded.is_finite() && (strict || at1(u, i, 0.0) > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: at1(reasons, i, ""),
            }));
        }
        *slot = if rounded.is_finite() {
            rounded
        } else {
            T::ZERO
        };
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: rounded_sd,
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
