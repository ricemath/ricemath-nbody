//! The public functions of the ctypes layer (`python/pyrmathnbody/_functions.py`), in f64 and f32
//! forms, grouped by the source module of the core crate.
//!
//! Each function has the name and the parameter names of the ctypes function. A slice input is a
//! float buffer (read through the buffer protocol) or a sequence like the ctypes layer takes. A
//! body buffer is flat: three values per body. A failure raises the class that the ctypes layer
//! raises for the C status of the same error, with the C argument names of `capi/src/lib.rs`.
//! The core call runs with the GIL released.

use pyo3::IntoPyObjectExt;
use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyInt, PySlice};
use ricemath_nbody::hybrid::Shells;
use ricemath_nbody::{Error, Float};

/// A failure of the core call: the C status, the core field and the reason.
type Fault = (i64, &'static str, &'static str);

/// Reads a float buffer as `f64` values, or `None` when `obj` is not a float buffer.
fn float_buffer(obj: &Bound<'_, PyAny>) -> PyResult<Option<(Vec<f64>, bool)>> {
    let py = obj.py();
    if let Ok(buffer) = PyBuffer::<f64>::get(obj) {
        return Ok(Some((buffer.to_vec(py)?, buffer.readonly())));
    }
    if let Ok(buffer) = PyBuffer::<f32>::get(obj) {
        let values = buffer.to_vec(py)?.into_iter().map(f64::from).collect();
        return Ok(Some((values, buffer.readonly())));
    }
    Ok(None)
}

/// The masses: one value per body. Fails when an item is not a number.
fn masses<T: Float>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Some((values, _)) = float_buffer(obj)? {
        return Ok(values.into_iter().map(T::from_f64).collect());
    }
    obj.try_iter()?.map(|item| Ok(T::from_f64(item?.extract::<f64>()?))).collect()
}

/// Three values of a sequence. Fails with `ValueError` when the length is not 3.
fn three<T: Float>(obj: &Bound<'_, PyAny>, msg: &str) -> PyResult<[T; 3]> {
    if obj.len()? != 3 {
        return Err(PyValueError::new_err(msg.to_owned()));
    }
    let mut out = [T::from_f64(0.0); 3];
    for (slot, item) in out.iter_mut().zip(obj.try_iter()?) {
        *slot = T::from_f64(item?.extract::<f64>()?);
    }
    Ok(out)
}

/// A fixed vector of three values. Fails with `ValueError` when the length is not 3.
fn fixed<T: Float>(obj: &Bound<'_, PyAny>) -> PyResult<[T; 3]> {
    let msg = "a fixed vector must contain exactly three values";
    if let Some((values, _)) = float_buffer(obj)? {
        return match values.as_slice() {
            &[a, b, c] => Ok([T::from_f64(a), T::from_f64(b), T::from_f64(c)]),
            _ => Err(PyValueError::new_err(msg)),
        };
    }
    three(obj, msg)
}

/// Body vectors: a flat float buffer or a sequence of three-value sequences. Fails with
/// `TypeError` for a flat buffer whose length is not a multiple of 3 (the ctypes layer fails
/// with `TypeError` for it too), with `ValueError` for a row whose length is not 3, and with
/// `TypeError` for a read-only buffer when `mutable`.
fn bodies<T: Float>(obj: &Bound<'_, PyAny>, mutable: bool) -> PyResult<Vec<[T; 3]>> {
    if let Some((values, readonly)) = float_buffer(obj)? {
        if mutable && readonly {
            return Err(PyTypeError::new_err("a mutable body buffer must be writable"));
        }
        if values.len() % 3 != 0 {
            return Err(PyTypeError::new_err("a flat body buffer must hold three values per body"));
        }
        return Ok(values
            .chunks_exact(3)
            .map(|c| match *c {
                [a, b, d] => [T::from_f64(a), T::from_f64(b), T::from_f64(d)],
                _ => [T::from_f64(0.0); 3],
            })
            .collect());
    }
    let msg = "each body vector must contain exactly three values";
    obj.try_iter()?.map(|row| three(&row?, msg)).collect()
}

/// Writes the body vectors back into the caller array, like the ctypes layer does.
/// Fails when the caller array refuses the write.
fn write_back<T: Float>(obj: &Bound<'_, PyAny>, data: &[[T; 3]]) -> PyResult<()> {
    let py = obj.py();
    let flat: Vec<f64> = data.iter().flatten().map(|x| x.to_f64()).collect();
    if let Ok(buffer) = PyBuffer::<f64>::get(obj) {
        return buffer.copy_from_slice(py, &flat);
    }
    if let Ok(buffer) = PyBuffer::<f32>::get(obj) {
        let narrow: Vec<f32> = flat.into_iter().map(f32::from_f64).collect();
        return buffer.copy_from_slice(py, &narrow);
    }
    let rows: Vec<Vec<f64>> = data.iter().map(|r| r.iter().map(|x| x.to_f64()).collect()).collect();
    obj.set_item(PySlice::full(py), rows)
}

/// The step count: an int in `0..2**32`. Fails with `ValueError` otherwise.
fn steps(obj: &Bound<'_, PyAny>) -> PyResult<u32> {
    let msg = "steps must be an integer in 0..2**32-1";
    if !obj.is_instance_of::<PyInt>() {
        return Err(PyValueError::new_err(msg));
    }
    obj.extract::<u32>().map_err(|_| PyValueError::new_err(msg))
}

/// The work arrays `(q, v, close)`. Fails with `ValueError` when there are not three items.
fn triple<'py>(obj: &Bound<'py, PyAny>) -> PyResult<[Bound<'py, PyAny>; 3]> {
    let items: Vec<Bound<'py, PyAny>> = obj.try_iter()?.collect::<PyResult<_>>()?;
    <[Bound<'py, PyAny>; 3]>::try_from(items)
        .map_err(|_| PyValueError::new_err("work must hold q, v and close"))
}

/// A level or sub-step count: an int in `0..=255`. Fails with `ValueError` otherwise.
fn small(obj: &Bound<'_, PyAny>) -> PyResult<u8> {
    let msg = "levels and substeps must be integers in 0..255";
    if !obj.is_instance_of::<PyInt>() {
        return Err(PyValueError::new_err(msg));
    }
    obj.extract::<u8>().map_err(|_| PyValueError::new_err(msg))
}

/// The settings `(levels, substeps, ratio)`. Fails with `ValueError` for another form.
fn shells<T: Float>(obj: &Bound<'_, PyAny>) -> PyResult<Shells<T>> {
    let [levels, substeps, ratio] = triple(obj)?;
    let ratio = T::from_f64(ratio.extract::<f64>()?);
    Ok(Shells { levels: small(&levels)?, substeps: small(&substeps)?, ratio })
}

/// The pair `(pos_c, vel_c)` of `corr`. Fails with `ValueError` when it has not two items.
fn pair<'py>(obj: &Bound<'py, PyAny>) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
    let items: Vec<Bound<'py, PyAny>> = obj.try_iter()?.collect::<PyResult<_>>()?;
    match <[Bound<'py, PyAny>; 2]>::try_from(items) {
        Ok([a, b]) => Ok((a, b)),
        Err(_) => Err(PyValueError::new_err("corr must hold two body arrays")),
    }
}

/// Runs the core call and catches a panic, as the C boundary does.
fn guarded<X>(f: impl FnOnce() -> Result<X, Error>, names: &[&str]) -> Result<X, Fault> {
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f))
        .map_err(|_| (4, "", "the library had an internal error"))?;
    result.map_err(|e| match e {
        Error::InvalidInput { name, reason } => {
            let at = names.iter().position(|n| *n == name).and_then(|p| i64::try_from(p).ok());
            (at.map_or(1, |p| 1 + 256 * (p + 1)), name, reason)
        }
        Error::NoValue { reason } => (2, "", reason),
        _ => (5, "", ""),
    })
}

/// The exception of a fault: the class of the module for the status, with a detail record
/// that has the fields of the C detail record.
fn raise(py: Python<'_>, fault: Fault, names: &[&str]) -> PyErr {
    let (status, field, reason) = fault;
    let build = || -> PyResult<PyErr> {
        let module = PyModule::import(py, "pyrmathnbody._native_pyo3")?;
        let module = &module;
        let fields = PyDict::new(py);
        fields.set_item("code", status)?;
        fields.set_item("set", 0)?;
        for key in ["expected", "found", "index"] {
            fields.set_item(key, 0)?;
        }
        for key in ["expected_value", "found_value"] {
            fields.set_item(key, 0.0)?;
        }
        fields.set_item("field", PyBytes::new(py, field.as_bytes()))?;
        fields.set_item("reason", PyBytes::new(py, reason.as_bytes()))?;
        let namespace = PyModule::import(py, "types")?.getattr("SimpleNamespace")?;
        let detail = namespace.call((), Some(&fields))?;
        let class = crate::status_class(module, status)?;
        Ok(PyErr::from_value(class.call1((status, detail, names.to_vec()))?))
    };
    build().unwrap_or_else(|e| e)
}

/// A unit result as Python `None` (the unit type converts to an empty tuple).
fn none(_: ()) -> Option<()> {
    None
}

/// One value as a Python float.
fn f<T: Float>(x: T) -> f64 {
    x.to_f64()
}

/// A vector as a list of Python floats.
fn v<T: Float, const N: usize>(a: [T; N]) -> Vec<f64> {
    a.iter().map(|x| x.to_f64()).collect()
}

/// Rows of vectors as a list of lists.
fn rows<T: Float, const N: usize>(a: [[T; 3]; N]) -> Vec<Vec<f64>> {
    a.into_iter().map(v).collect()
}

/// The Python type of a parameter kind.
macro_rules! ty {
    (s) => { f64 };
    ($k:ident) => { &Bound<'_, PyAny> };
}

/// The C argument names of a parameter: the name, and its length for an array.
macro_rules! cname {
    ($names:ident, s, $p:ident) => { $names.push(stringify!($p)); };
    ($names:ident, x, $p:ident) => { $names.push(stringify!($p)); };
    ($names:ident, i, $p:ident) => { $names.push(stringify!($p)); };
    ($names:ident, h, $p:ident) => {
        $names.extend(["q", "q_len", "v", "v_len", "close", "close_len"]);
    };
    ($names:ident, g, $p:ident) => {
        $names.extend(["levels", "substeps", "ratio"]);
    };
    ($names:ident, c, $p:ident) => {
        $names.extend(["pos_c", "pos_c_len", "vel_c", "vel_c_len"]);
    };
    ($names:ident, $k:ident, $p:ident) => {
        $names.extend([stringify!($p), concat!(stringify!($p), "_len")]);
    };
}

/// Reads a parameter of a kind; `w` and `c` keep the caller objects for the write-back.
macro_rules! conv {
    ($t:ty, $objs:ident, s, $p:ident) => { <$t>::from_f64($p) };
    ($t:ty, $objs:ident, m, $p:ident) => { masses::<$t>($p)? };
    ($t:ty, $objs:ident, v, $p:ident) => { bodies::<$t>($p, false)? };
    ($t:ty, $objs:ident, x, $p:ident) => { fixed::<$t>($p)? };
    ($t:ty, $objs:ident, i, $p:ident) => { steps($p)? };
    ($t:ty, $objs:ident, g, $p:ident) => { shells::<$t>($p)? };
    ($t:ty, $objs:ident, h, $p:ident) => {{
        let [q, v, close] = triple($p)?;
        let data = (bodies::<$t>(&q, true)?, bodies::<$t>(&v, true)?, vec![false; close.len()?]);
        $objs.extend([q, v, close]);
        data
    }};
    ($t:ty, $objs:ident, w, $p:ident) => {{
        $objs.push($p.clone());
        bodies::<$t>($p, true)?
    }};
    ($t:ty, $objs:ident, c, $p:ident) => {{
        let (a, b) = pair($p)?;
        let data = (bodies::<$t>(&a, true)?, bodies::<$t>(&b, true)?);
        $objs.extend([a, b]);
        data
    }};
}

/// Binds a parameter; only the mutable kinds `w` and `c` are mutable bindings.
macro_rules! bind {
    ($t:ty, $objs:ident, w, $p:ident) => { let mut $p = conv!($t, $objs, w, $p); };
    ($t:ty, $objs:ident, c, $p:ident) => { let mut $p = conv!($t, $objs, c, $p); };
    ($t:ty, $objs:ident, h, $p:ident) => { let mut $p = conv!($t, $objs, h, $p); };
    ($t:ty, $objs:ident, $k:ident, $p:ident) => { let $p = conv!($t, $objs, $k, $p); };
}

/// Writes a mutable parameter back into its caller object.
macro_rules! back {
    ($it:ident, w, $p:ident) => {
        if let Some(obj) = $it.next() {
            write_back(obj, &$p)?;
        }
    };
    ($it:ident, h, $p:ident) => {
        if let Some(obj) = $it.next() {
            write_back(obj, &$p.0)?;
        }
        if let Some(obj) = $it.next() {
            write_back(obj, &$p.1)?;
        }
        if let Some(obj) = $it.next() {
            obj.set_item(PySlice::full(obj.py()), &$p.2)?;
        }
    };
    ($it:ident, c, $p:ident) => {
        if let Some(obj) = $it.next() {
            write_back(obj, &$p.0)?;
        }
        if let Some(obj) = $it.next() {
            write_back(obj, &$p.1)?;
        }
    };
    ($it:ident, $k:ident, $p:ident) => {};
}

/// One Python function of precision `$t`.
macro_rules! one {
    ($name:ident, $t:ty, ($($p:ident: $k:ident),*), $check:expr, $call:expr, |$r:ident| $out:expr) => {
        #[doc = concat!("`", stringify!($name), "` of the ctypes layer; mutable body arrays update in place.")]
        #[doc = ""]
        #[doc = "# Errors"]
        #[doc = "The class that the ctypes layer raises for the same failure."]
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        pub(crate) fn $name($($p: ty!($k)),*) -> PyResult<Py<PyAny>> {
            Python::attach(|py| body!(py, $t, ($($p: $k),*), $check, $call, |$r| $out))
        }
    };
}

/// The body of a function: read, check, call without the GIL, write back, convert.
macro_rules! body {
    ($py:ident, $t:ty, ($($p:ident: $k:ident),*), $check:expr, $call:expr, |$r:ident| $out:expr) => {{
            let py = $py;
            let mut names: Vec<&'static str> = Vec::new();
            $(cname!(names, $k, $p);)*
            let mut objs: Vec<Bound<'_, PyAny>> = Vec::new();
            $(bind!($t, objs, $k, $p);)*
            objs.shrink_to_fit();
            let check: bool = $check;
            if !check {
                return Err(PyValueError::new_err("stage arrays must have equal body counts"));
            }
            let result = py.detach(|| guarded(|| $call, &names));
            let mut it = objs.iter();
            $(back!(it, $k, $p);)*
            debug_assert!(it.next().is_none(), "every caller object is written back");
            result.map_err(|fault| raise(py, fault, &names)).and_then(|$r| ($out).into_py_any(py))
    }};
}

/// The f64 and f32 forms of a function.
macro_rules! export {
    ($name:ident, $name32:ident, ($($p:ident: $k:ident),*), $call:expr, |$r:ident| $out:expr) => {
        export!($name, $name32, ($($p: $k),*), true, $call, |$r| $out);
    };
    ($name:ident, $name32:ident, ($($p:ident: $k:ident),*), $check:expr, $call:expr, |$r:ident| $out:expr) => {
        one!($name, f64, ($($p: $k),*), $check, $call, |$r| $out);
        one!($name32, f32, ($($p: $k),*), $check, $call, |$r| $out);
    };
}

/// The integrators with the shape `(mu, pos, vel, acc, softening, dt, steps)`.
macro_rules! integrator {
    ($($name:ident, $name32:ident, $core:path;)*) => {$(
        export!($name, $name32, (mu: m, pos: w, vel: w, acc: w, softening: s, dt: s, steps: i),
            $core(&mu, &mut pos, &mut vel, &mut acc, softening, dt, steps), |r| none(r));
    )*};
}

// Module `gravity`.
export!(accelerations, accelerations_f32, (mu: m, pos: v, softening: s, acc: w),
    ricemath_nbody::accelerations(&mu, &pos, softening, &mut acc), |r| none(r));
export!(energy, energy_f32, (mu: m, pos: v, vel: v, softening: s),
    ricemath_nbody::energy(&mu, &pos, &vel, softening), |r| f(r));

// Module `stages`.
export!(kick, kick_f32, (vel: w, acc: v, h: s), vel.len() == acc.len(),
    { ricemath_nbody::stages::kick(&mut vel, &acc, h); Ok::<(), Error>(()) }, |r| none(r));
export!(drift, drift_f32, (pos: w, vel: v, h: s), pos.len() == vel.len(),
    { ricemath_nbody::stages::drift(&mut pos, &vel, h); Ok::<(), Error>(()) }, |r| none(r));

// Module `vector`.
export!(add, add_f32, (a: x, b: x), Ok::<_, Error>(ricemath_nbody::vector::add(a, b)), |r| v(r));
export!(sub, sub_f32, (a: x, b: x), Ok::<_, Error>(ricemath_nbody::vector::sub(a, b)), |r| v(r));
export!(scale, scale_f32, (s: s, a: x), Ok::<_, Error>(ricemath_nbody::vector::scale(s, a)), |r| v(r));
export!(dot, dot_f32, (a: x, b: x), Ok::<_, Error>(ricemath_nbody::vector::dot(a, b)), |r| f(r));
export!(cross, cross_f32, (a: x, b: x), Ok::<_, Error>(ricemath_nbody::vector::cross(a, b)), |r| v(r));
export!(norm, norm_f32, (a: x), Ok::<_, Error>(ricemath_nbody::vector::norm(a)), |r| f(r));

// Module `encounter`.
export!(closest_pair, closest_pair_f32, (pos: v),
    ricemath_nbody::encounter::closest_pair(&pos), |r| (r.0, r.1, f(r.2)));
export!(linear_closest_approach, linear_closest_approach_f32,
    (r1: x, v1: x, r2: x, v2: x, dt: s),
    ricemath_nbody::encounter::linear_closest_approach(r1, v1, r2, v2, dt), |r| v(r));
export!(linear_collision_time, linear_collision_time_f32,
    (r1: x, v1: x, r2: x, v2: x, radius_sum: s, dt: s),
    ricemath_nbody::encounter::linear_collision_time(r1, v1, r2, v2, radius_sum, dt),
    |r| r.map(f));
export!(merge_pair, merge_pair_f32, (mu1: s, r1: x, v1: x, mu2: s, r2: x, v2: x),
    ricemath_nbody::encounter::merge_pair(mu1, r1, v1, mu2, r2, v2),
    |r| (f(r.0), v(r.1), v(r.2)));
export!(changeover_weight, changeover_weight_f32, (r: s, r_crit: s),
    ricemath_nbody::encounter::changeover_weight(r, r_crit), |r| f(r));
export!(changeover_weight_derivative, changeover_weight_derivative_f32, (r: s, r_crit: s),
    ricemath_nbody::encounter::changeover_weight_derivative(r, r_crit), |r| f(r));
export!(mutual_hill_radius, mutual_hill_radius_f32,
    (a1: s, a2: s, mu1: s, mu2: s, mu_central: s),
    ricemath_nbody::encounter::mutual_hill_radius(a1, a2, mu1, mu2, mu_central), |r| f(r));

// Module `composition`.
integrator!(
    suzuki4, suzuki4_f32, ricemath_nbody::composition::suzuki4;
    suzuki6, suzuki6_f32, ricemath_nbody::composition::suzuki6;
    yoshida4, yoshida4_f32, ricemath_nbody::yoshida4;
    yoshida6, yoshida6_f32, ricemath_nbody::yoshida6;
    triple_jump6, triple_jump6_f32, ricemath_nbody::triple_jump6;
    triple_jump8, triple_jump8_f32, ricemath_nbody::triple_jump8;
);

// Module `invariants`.
export!(momentum, momentum_f32, (mu: m, vel: v),
    ricemath_nbody::invariants::momentum(&mu, &vel), |r| v(r));
export!(angular_momentum, angular_momentum_f32, (mu: m, pos: v, vel: v),
    ricemath_nbody::invariants::angular_momentum(&mu, &pos, &vel), |r| v(r));
export!(center_of_mass, center_of_mass_f32, (mu: m, pos: v, vel: v),
    ricemath_nbody::invariants::center_of_mass(&mu, &pos, &vel), |r| rows(r));
export!(to_center_of_mass_frame, to_center_of_mass_frame_f32, (mu: m, pos: w, vel: w),
    ricemath_nbody::invariants::to_center_of_mass_frame(&mu, &mut pos, &mut vel), |r| none(r));
export!(moment_of_inertia, moment_of_inertia_f32, (mu: m, pos: v),
    ricemath_nbody::invariants::moment_of_inertia(&mu, &pos), |r| f(r));
export!(moment_of_inertia_rate, moment_of_inertia_rate_f32, (mu: m, pos: v, vel: v),
    ricemath_nbody::invariants::moment_of_inertia_rate(&mu, &pos, &vel), |r| f(r));
export!(inertia_tensor, inertia_tensor_f32, (mu: m, pos: v),
    ricemath_nbody::invariants::inertia_tensor(&mu, &pos), |r| rows(r));

// Module `jacobi`.
export!(to_jacobi, to_jacobi_f32, (mu: m, pos: v, vel: v, out_pos: w, out_vel: w),
    ricemath_nbody::to_jacobi(&mu, &pos, &vel, &mut out_pos, &mut out_vel), |r| none(r));
export!(from_jacobi, from_jacobi_f32, (mu: m, pos: v, vel: v, out_pos: w, out_vel: w),
    ricemath_nbody::from_jacobi(&mu, &pos, &vel, &mut out_pos, &mut out_vel), |r| none(r));
export!(kepler_drift, kepler_drift_f32, (gm: s, pos: x, vel: x, dt: s),
    ricemath_nbody::kepler_drift(gm, pos, vel, dt), |r| rows(r));
export!(wisdom_holman, wisdom_holman_f32,
    (mu: m, pos: w, vel: w, acc: w, jpos: w, jvel: w, dt: s, steps: i),
    ricemath_nbody::wisdom_holman(&mu, &mut pos, &mut vel, &mut acc, &mut jpos, &mut jvel, dt, steps),
    |r| none(r));

// Module `leapfrog`.
integrator!(
    leapfrog_kdk, leapfrog_kdk_f32, ricemath_nbody::leapfrog_kdk;
    leapfrog_dkd, leapfrog_dkd_f32, ricemath_nbody::leapfrog_dkd;
);
export!(leapfrog_kdk_compensated, leapfrog_kdk_compensated_f32,
    (mu: m, pos: w, vel: w, acc: w, corr: c, softening: s, dt: s, steps: i),
    ricemath_nbody::leapfrog_kdk_compensated(
        &mu, &mut pos, &mut vel, &mut acc, (&mut corr.0, &mut corr.1), softening, dt, steps),
    |r| none(r));

// Module `hybrid`: a submodule, outside the flat function list.
mod hybrid;

// Module `timescales`.
export!(min_free_fall_time, min_free_fall_time_f32, (mu: m, pos: v),
    ricemath_nbody::timescales::min_free_fall_time(&mu, &pos), |r| f(r));
export!(min_crossing_time, min_crossing_time_f32, (pos: v, vel: v),
    ricemath_nbody::timescales::min_crossing_time(&pos, &vel), |r| f(r));
export!(hill_radius, hill_radius_f32, (a: s, e: s, mu_body: s, mu_central: s),
    ricemath_nbody::timescales::hill_radius(a, e, mu_body, mu_central), |r| f(r));
export!(virial_ratio, virial_ratio_f32, (mu: m, pos: v, vel: v, softening: s),
    ricemath_nbody::timescales::virial_ratio(&mu, &pos, &vel, softening), |r| f(r));
export!(pair_semi_major_axis, pair_semi_major_axis_f32, (mu_pair: s, dr: x, dv: x),
    ricemath_nbody::timescales::pair_semi_major_axis(mu_pair, dr, dv), |r| f(r));
export!(pair_eccentricity, pair_eccentricity_f32, (mu_pair: s, dr: x, dv: x),
    ricemath_nbody::timescales::pair_eccentricity(mu_pair, dr, dv), |r| f(r));
export!(min_pair_period, min_pair_period_f32, (mu: m, pos: v, vel: v),
    ricemath_nbody::timescales::min_pair_period(&mu, &pos, &vel), |r| f(r));

/// Adds every function of this file to the module.
/// Fails when a function cannot be added.
pub(crate) fn add_all(module: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! reg {
        ($($name:ident),* $(,)?) => {$(
            module.add_function(wrap_pyfunction!($name, module)?)?;
        )*};
    }
    reg!(
        accelerations, accelerations_f32, energy, energy_f32, kick, kick_f32, drift, drift_f32,
        add, add_f32, sub, sub_f32, scale, scale_f32, dot, dot_f32, cross, cross_f32, norm,
        norm_f32, closest_pair, closest_pair_f32, linear_closest_approach,
        linear_closest_approach_f32, linear_collision_time, linear_collision_time_f32,
        merge_pair, merge_pair_f32, changeover_weight, changeover_weight_f32,
        changeover_weight_derivative, changeover_weight_derivative_f32, mutual_hill_radius,
        mutual_hill_radius_f32, suzuki4, suzuki4_f32, suzuki6, suzuki6_f32, yoshida4,
        yoshida4_f32, yoshida6, yoshida6_f32, triple_jump6, triple_jump6_f32, triple_jump8, triple_jump8_f32, momentum,
        momentum_f32, angular_momentum, angular_momentum_f32, center_of_mass, center_of_mass_f32,
        to_center_of_mass_frame, to_center_of_mass_frame_f32, moment_of_inertia,
        moment_of_inertia_f32, moment_of_inertia_rate, moment_of_inertia_rate_f32,
        inertia_tensor, inertia_tensor_f32, to_jacobi, to_jacobi_f32, from_jacobi,
        from_jacobi_f32, kepler_drift, kepler_drift_f32, wisdom_holman, wisdom_holman_f32,
        leapfrog_kdk, leapfrog_kdk_f32, leapfrog_dkd, leapfrog_dkd_f32, leapfrog_kdk_compensated,
        leapfrog_kdk_compensated_f32, min_free_fall_time, min_free_fall_time_f32,
        min_crossing_time, min_crossing_time_f32, hill_radius, hill_radius_f32, virial_ratio,
        virial_ratio_f32, pair_semi_major_axis, pair_semi_major_axis_f32, pair_eccentricity,
        pair_eccentricity_f32, min_pair_period, min_pair_period_f32,
    );
    hybrid::add(module)
}
