//! The pyo3 module `pyrmnbody._native_pyo3`: the exception classes of the Python package.
//!
//! The classes have the names, bases, fields and C status numbers of the classes that the ctypes
//! layer (`python/pyrmnbody/_functions.py`) raises. A Rust [`Error`] maps to the class that the
//! ctypes layer raises for the C status of the same error (`capi/src/lib.rs`):
//!
//! | Status | Class | Rust error |
//! |---|---|---|
//! | 1 | `InvalidInputError(NbodyError, ValueError)` | `Error::InvalidInput` |
//! | 2 | `NoValueError(NbodyError)` | `Error::NoValue` |
//! | 3 | `NullPointerError(NbodyError)` | (C boundary only) |
//! | 4 | `PanicError(NbodyError)` | (C boundary only) |
//! | other | `UnknownError(NbodyError)` | a later error kind |
//!
//! The low 8 bits of a status are the kind; the higher bits are the 1-based argument position.

use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyTuple, PyType};
use ricemath_nbody::Error;

/// The module name that Python imports.
const MODULE: &str = "pyrmnbody._native_pyo3";

/// C status of `Error::InvalidInput` (`RM_NBODY_INVALID_INPUT`).
const INVALID_INPUT: i64 = 1;
/// C status of `Error::NoValue` (`RM_NBODY_NO_VALUE`).
const NO_VALUE: i64 = 2;
/// C status of a null pointer (`RM_NBODY_NULL_POINTER`).
const NULL_POINTER: i64 = 3;
/// C status of a caught panic (`RM_NBODY_PANIC`).
const PANIC: i64 = 4;
/// C status of an unknown failure (`RM_NBODY_UNKNOWN_ERROR`).
const UNKNOWN: i64 = 5;

/// The subclasses of `NbodyError`: name, C status, documentation, extra base.
const KINDS: [(&str, i64, &str, bool); 5] = [
    (
        "InvalidInputError",
        INVALID_INPUT,
        "The C library rejected an input.",
        true,
    ),
    (
        "NoValueError",
        NO_VALUE,
        "Valid inputs have no representable result.",
        false,
    ),
    ("NullPointerError", NULL_POINTER, "A C pointer was null.", false),
    (
        "PanicError",
        PANIC,
        "The C boundary caught an internal panic.",
        false,
    ),
    (
        "UnknownError",
        UNKNOWN,
        "The C library returned an unknown failure kind.",
        false,
    ),
];

/// The C status of a Rust error, as `capi/src/lib.rs` returns it (position bits not set).
fn error_status(error: &Error) -> i64 {
    match error {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN,
    }
}

/// The class name of a C status: the kind is the low 8 bits, an unknown kind is `UnknownError`.
fn status_class_name(status: i64) -> &'static str {
    let kind = status & 255;
    KINDS
        .iter()
        .find(|entry| entry.1 == kind && kind != UNKNOWN)
        .map_or("UnknownError", |entry| entry.0)
}

/// `NbodyError.__init__(self, status, detail, names)`: the fields of the ctypes class.
///
/// # Errors
///
/// Fails like the ctypes class: when `detail.reason` is not bytes that decode, or when the
/// position of `status` is not an index of `names`.
#[pyfunction]
fn nbody_error_init(
    slf: &Bound<'_, PyAny>,
    status: i64,
    detail: &Bound<'_, PyAny>,
    names: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let py = slf.py();
    slf.setattr("status", status)?;
    slf.setattr("detail", detail)?;
    let high = status >> 8;
    let (position, name) = if high == 0 {
        (py.None(), String::new())
    } else {
        let index = high - 1;
        let name: String = names.get_item(index)?.extract()?;
        (index.into_pyobject(py)?.into_any().unbind(), name)
    };
    slf.setattr("position", position)?;
    slf.setattr("name", &name)?;
    let reason: String = detail
        .getattr("reason")?
        .call_method0("decode")?
        .extract()?;
    slf.setattr("reason", &reason)?;
    let message = format!("{name}: {reason} (status {status})");
    py.get_type::<PyException>()
        .getattr("__init__")?
        .call1((slf, message))?;
    Ok(())
}

/// The class of the module that the ctypes layer raises for `status`.
///
/// # Errors
///
/// Fails when the module has no class of that name.
#[pyfunction]
#[pyo3(pass_module)]
fn status_class<'py>(module: &Bound<'py, PyModule>, status: i64) -> PyResult<Bound<'py, PyAny>> {
    module.getattr(status_class_name(status))
}

/// The C status of a Rust error kind named `kind` (`"invalid_input"`, `"no_value"`).
///
/// # Errors
///
/// Raises `ValueError` for another kind name.
fn rust_error(kind: &str) -> PyResult<Error> {
    match kind {
        "invalid_input" => Ok(Error::InvalidInput {
            name: "mu",
            reason: "not finite",
        }),
        "no_value" => Ok(Error::NoValue {
            reason: "bodies at the same position",
        }),
        _ => Err(PyValueError::new_err(format!("unknown kind {kind}"))),
    }
}

/// The Python exception of a Rust error: the class for its C status, a detail record with
/// `field` and `reason`, and no argument position.
///
/// # Errors
///
/// Fails when the class or the detail record cannot be made.
fn error_to_pyerr(module: &Bound<'_, PyModule>, error: &Error) -> PyResult<PyErr> {
    let py = module.py();
    let (field, reason) = match error {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", "unknown failure"),
    };
    let status = error_status(error);
    let namespace = PyModule::import(py, "types")?.getattr("SimpleNamespace")?;
    let fields = PyDict::new(py);
    fields.set_item("code", status)?;
    fields.set_item("field", PyBytes::new(py, field.as_bytes()))?;
    fields.set_item("reason", PyBytes::new(py, reason.as_bytes()))?;
    let detail = namespace.call((), Some(&fields))?;
    let names: Vec<String> = Vec::new();
    let class = module.getattr(status_class_name(status))?;
    let value = class.call1((status, detail, names))?;
    Ok(PyErr::from_value(value))
}

/// Raises the exception of a Rust error kind (`"invalid_input"` or `"no_value"`).
///
/// # Errors
///
/// Always: the mapped exception, or `ValueError` for an unknown kind name.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_rust_error(module: &Bound<'_, PyModule>, kind: &str) -> PyResult<()> {
    let error = rust_error(kind)?;
    Err(error_to_pyerr(module, &error)?)
}

/// Makes the class `name(*bases)` with the documentation `doc` in this module.
///
/// # Errors
///
/// Fails when `type` refuses the bases.
fn make_class<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
    init: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = module.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    if let Some(init) = init {
        namespace.set_item("__init__", init)?;
    }
    let class = py
        .get_type::<PyType>()
        .call1((name, bases, namespace))?;
    module.add(name, &class)?;
    Ok(class)
}

/// The module `pyrmnbody._native_pyo3`.
///
/// # Errors
///
/// Fails when a class or a function cannot be added.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let partialmethod = PyModule::import(py, "functools")?.getattr("partialmethod")?;
    let init = partialmethod.call1((wrap_pyfunction!(nbody_error_init, module)?,))?;
    let exception = py.get_type::<PyException>();
    let base = make_class(
        module,
        "NbodyError",
        &PyTuple::new(py, [exception.as_any()])?,
        "C failure with the status, argument name, position and per-call detail.",
        Some(&init),
    )?;
    let value_error = py.get_type::<PyValueError>();
    let statuses = PyDict::new(py);
    for (name, status, doc, is_value_error) in KINDS {
        let bases = if is_value_error {
            PyTuple::new(py, [base.clone(), value_error.clone().into_any()])?
        } else {
            PyTuple::new(py, [base.clone()])?
        };
        let class = make_class(module, name, &bases, doc, None)?;
        statuses.set_item(status, class)?;
    }
    module.add("STATUS_CLASSES", statuses)?;
    module.add_function(wrap_pyfunction!(status_class, module)?)?;
    module.add_function(wrap_pyfunction!(raise_rust_error, module)?)?;
    Ok(())
}
