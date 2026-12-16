//! The submodule `_native_pyo3.hybrid`: the hybrid encounter-switching integrators, with the
//! names and parameters of `python/pyrmathnbody/_hybrid.py`.

use super::{
    Bound, Float, Py, PyAny, PyResult, PySlice, PyValueError, Python, bodies, guarded, masses,
    none, raise, shells, steps, triple, write_back,
};
use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use ricemath_nbody::hybrid::{HybridWork, hybrid_c99, hybrid_dll98};

export!(c99, c99_f32,
    (mu: m, pos: w, vel: w, r_crit: m, work: h, dt: s, steps: i, substeps: i),
    hybrid_c99(&mu, &mut pos, &mut vel, &r_crit,
        HybridWork { q: &mut work.0, v: &mut work.1, close: &mut work.2 }, dt, steps, substeps),
    |r| none(r));
export!(dll98, dll98_f32,
    (mu: m, pos: w, vel: w, r_crit: m, work: h, dt: s, steps: i, shells: g),
    hybrid_dll98(&mu, &mut pos, &mut vel, &r_crit,
        HybridWork { q: &mut work.0, v: &mut work.1, close: &mut work.2 }, dt, steps, shells),
    |r| none(r));

/// Adds the submodule `hybrid` to the module.
/// Fails when the submodule or a function cannot be added.
pub(super) fn add(parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let module = PyModule::new(parent.py(), "hybrid")?;
    module.add_function(wrap_pyfunction!(c99, &module)?)?;
    module.add_function(wrap_pyfunction!(c99_f32, &module)?)?;
    module.add_function(wrap_pyfunction!(dll98, &module)?)?;
    module.add_function(wrap_pyfunction!(dll98_f32, &module)?)?;
    parent.add_submodule(&module)
}
