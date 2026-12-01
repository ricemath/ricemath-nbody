//! The error type of every function, and the shared input checks.
//!
//! Design point N3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. A row module writes a check that is not here with
//! [`invalid`], for example
//! `if !(dt.is_finite() && dt >= T::ZERO) { return Err(invalid("dt", "must be finite and at least 0")); }`.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, outside its domain (for example a negative
    /// gravitational parameter), or a slice with the wrong length.
    InvalidInput {
        /// The name of the argument (for example `"mu"`, `"pos"`, `"acc"`, `"softening"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example two
    /// bodies at the same position with softening 0, or a result above the largest value of
    /// the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of the input `name`: [`Error::InvalidInput`] with `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error of valid inputs without a value: [`Error::NoValue`] with `reason`.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite (name `name`).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks the gravitational parameters: not empty, each finite and at least 0 (name `"mu"`).
pub(crate) fn check_mu<T: Float>(mu: &[T]) -> Result<(), Error> {
    if mu.is_empty() {
        return Err(invalid("mu", "must hold at least one body"));
    }
    if mu.iter().all(|&m| m.is_finite() && m >= T::ZERO) {
        Ok(())
    } else {
        Err(invalid("mu", "each value must be finite and at least 0"))
    }
}

/// Checks a slice of 3-vectors of an input: length `n`, each part finite (name `name`).
pub(crate) fn check_vectors<T: Float>(
    name: &'static str,
    v: &[[T; 3]],
    n: usize,
) -> Result<(), Error> {
    if v.len() != n {
        return Err(invalid(name, "must have one entry for each body"));
    }
    if v.iter().flatten().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each part must be finite"))
    }
}

/// Checks the length `n` of an output or work slice (name `name`).
pub(crate) fn check_len(name: &'static str, len: usize, n: usize) -> Result<(), Error> {
    if len == n {
        Ok(())
    } else {
        Err(invalid(name, "must have one entry for each body"))
    }
}

/// Checks the Plummer softening length: finite and at least 0 (name `"softening"`).
pub(crate) fn check_softening<T: Float>(softening: T) -> Result<(), Error> {
    check_finite("softening", softening)?;
    if softening >= T::ZERO {
        Ok(())
    } else {
        Err(invalid("softening", "must be at least 0"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_finite, check_len, check_mu, check_softening, check_vectors, invalid, no_value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_finite("dt", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("dt", f32::NAN),
            Err(Error::InvalidInput { name: "dt", .. })
        ));
        assert_eq!(check_mu(&[0.0_f64, 1.0]), Ok(()));
        for bad in [
            &[][..],
            &[-1e-300_f64][..],
            &[f64::NAN][..],
            &[f64::INFINITY][..],
        ] {
            assert!(matches!(
                check_mu(bad),
                Err(Error::InvalidInput { name: "mu", .. })
            ));
        }
        assert_eq!(check_vectors("pos", &[[1.0_f32; 3]; 2], 2), Ok(()));
        assert!(check_vectors("pos", &[[1.0_f32; 3]; 2], 3).is_err());
        assert!(check_vectors("vel", &[[1.0_f32, f32::NAN, 0.0]], 1).is_err());
        assert_eq!(check_len("acc", 2, 2), Ok(()));
        assert!(matches!(
            check_len("acc", 1, 2),
            Err(Error::InvalidInput { name: "acc", .. })
        ));
        assert_eq!(check_softening(0.0_f64), Ok(()));
        assert!(check_softening(-1.0_f64).is_err());
        assert!(check_softening(f64::NAN).is_err());
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
        assert_eq!(no_value("c"), Error::NoValue { reason: "c" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "mu",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input mu: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
