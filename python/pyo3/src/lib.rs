//! The pyo3 extension module `pyrmmie._native_pyo3` of ricemath-mie.
//!
//! This module holds the exception classes of `python/pyrmmie/_errors.py` (same names, bases,
//! fields and status numbers) and the one mapping from a Rust [`Error`] to the class that the
//! ctypes layer raises for the same C status.
//!
//! It also holds every public function of the ctypes package `pyrmmie`, grouped by source
//! module (`_basic`, `_series`), with the same names, parameter names and f64 and f32 forms.
//! The functions call the Rust core directly, with the argument names of the C interface, so
//! that an error has the class and code that the ctypes layer gives. The math runs with the
//! GIL released. No public function takes a slice, so no buffer input is read.

use core::ffi::c_char;

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyDict, PyFloat, PyList, PyTuple, PyType};
use ricemath_mie::{Complex, Error, Float};
use ricemath_mie_capi::{
    RM_MIE_INVALID_INPUT, RM_MIE_NO_VALUE, RM_MIE_NULL_POINTER, RM_MIE_OK, RM_MIE_PANIC,
    RM_MIE_UNKNOWN_ERROR, fault_of, rm_mie_error_kind,
};

/// The full name of this module.
const MODULE: &str = "pyrmmie._native_pyo3";

/// The name of the class that the ctypes layer (`pyrmmie._errors.check`) raises for a status.
fn class_name(status: i32) -> &'static str {
    match status {
        RM_MIE_INVALID_INPUT => "InvalidInputError",
        RM_MIE_NO_VALUE => "NoValueError",
        _ => "MieError",
    }
}

/// The name of the kind of a code: the same text as the C function `rm_mie_error_kind_name`.
fn kind_name(code: i32) -> &'static str {
    match rm_mie_error_kind(code) {
        RM_MIE_OK => "ok",
        RM_MIE_INVALID_INPUT => "invalid_input",
        RM_MIE_NO_VALUE => "no_value",
        RM_MIE_NULL_POINTER => "null_pointer",
        RM_MIE_PANIC => "panic",
        RM_MIE_UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The text of a 0-terminated C character array, up to the first 0.
fn text(chars: &[c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Builds the exception of a nonzero C return code with the field and reason of its detail.
///
/// The attributes are those of `pyrmmie._errors.MieError`: `code`, `status`, `kind_name`,
/// `position`, `field` and `reason`; the message is `"{kind_name}: {field}: {reason}"`.
///
/// # Errors
///
/// A Python error when the class lookup or the construction of the instance fails.
fn error_for_code(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let status = rm_mie_error_kind(code);
    let class = py.import(MODULE)?.getattr(class_name(status))?;
    let kind_name = kind_name(code);
    let position = if code >= 256 {
        Some((code >> 8) - 1)
    } else {
        None
    };
    let message = format!("{kind_name}: {field}: {reason}");
    let error = class.call1((message,))?;
    error.setattr("code", code)?;
    error.setattr("status", status)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("position", position)?;
    error.setattr("field", field)?;
    error.setattr("reason", reason)?;
    Ok(PyErr::from_value(error))
}

/// The Python exception of a Rust error: the class, code, field and reason that the ctypes
/// layer gives for the C status of the same error and argument names.
///
/// `inputs` are the argument names of the call, in order, as in the C interface.
#[must_use]
pub fn to_py_err(py: Python<'_>, error: &Error, inputs: &[&str]) -> PyErr {
    let detail = fault_of(error, inputs).detail();
    match error_for_code(py, detail.code, &text(&detail.field), &text(&detail.reason)) {
        Ok(e) | Err(e) => e,
    }
}

/// Raises the exception of a C return code, as `pyrmmie._errors.check` does; code 0 raises
/// nothing.
#[pyfunction]
fn raise_for_code(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    if code == 0 {
        return Ok(());
    }
    Err(error_for_code(py, code, field, reason)?)
}

/// Raises the exception of a sample Rust error through [`to_py_err`] with the inputs
/// `("x", "m")`: 0 is an invalid `x`, 1 an invalid `q` (not an input), 2 no value. Other
/// numbers raise nothing.
#[pyfunction]
fn raise_core_error(py: Python<'_>, sample: u32) -> PyResult<()> {
    let error = match sample {
        0 => Error::InvalidInput {
            name: "x",
            reason: "sample invalid x",
        },
        1 => Error::InvalidInput {
            name: "q",
            reason: "sample invalid q",
        },
        2 => Error::NoValue {
            reason: "sample no value",
        },
        _ => return Ok(()),
    };
    Err(to_py_err(py, &error, &["x", "m"]))
}

/// A float type of the C interface, made from a Python float as ctypes makes it (`c_double`
/// or `c_float`: the f64 value, rounded to the type).
trait Narrow: Float + Default + Send {
    /// The value of `v` in this type.
    fn narrow(v: f64) -> Self;
    /// The value as a Python float (f64).
    fn widen(self) -> f64;
}

impl Narrow for f64 {
    fn narrow(v: f64) -> Self {
        v
    }
    fn widen(self) -> f64 {
        self
    }
}

impl Narrow for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "ctypes c_float rounds the f64 value the same way"
    )]
    fn narrow(v: f64) -> Self {
        v as f32
    }
    fn widen(self) -> f64 {
        f64::from(self)
    }
}

/// A real argument, converted as `ctypes.c_double(value)` converts it.
fn real<T: Narrow>(value: &Bound<'_, PyAny>) -> PyResult<T> {
    Ok(T::narrow(value.extract::<f64>()?))
}

/// A complex argument, converted as the ctypes layer converts it: `complex(value)`.
fn complex<T: Narrow>(value: &Bound<'_, PyAny>) -> PyResult<Complex<T>> {
    let z = value.py().get_type::<PyComplex>().call1((value,))?;
    let re: f64 = z.getattr("real")?.extract()?;
    let im: f64 = z.getattr("imag")?.extract()?;
    Ok(Complex {
        re: T::narrow(re),
        im: T::narrow(im),
    })
}

/// The Python value of a real result.
fn out_real<T: Narrow>(py: Python<'_>, v: T) -> PyResult<Bound<'_, PyAny>> {
    Ok(PyFloat::new(py, v.widen()).into_any())
}

/// The Python value of a complex result.
fn out_complex<T: Narrow>(py: Python<'_>, v: Complex<T>) -> PyResult<Bound<'_, PyAny>> {
    Ok(PyComplex::from_doubles(py, v.re.widen(), v.im.widen()).into_any())
}

/// The Python value of a count result.
fn out_count(py: Python<'_>, v: usize) -> PyResult<Bound<'_, PyAny>> {
    Ok(v.into_pyobject(py)?.into_any())
}

/// The Python value of the coefficient lists `(a, b)`.
fn out_pairs<T: Narrow>(
    py: Python<'_>,
    (a, b): (Vec<Complex<T>>, Vec<Complex<T>>),
) -> PyResult<Bound<'_, PyAny>> {
    let list = |v: Vec<Complex<T>>| -> PyResult<Bound<'_, PyList>> {
        let items = v
            .into_iter()
            .map(|z| out_complex(py, z))
            .collect::<PyResult<Vec<_>>>()?;
        PyList::new(py, items)
    };
    Ok(PyTuple::new(py, [list(a)?, list(b)?])?.into_any())
}

/// A work buffer of the length that `work_len(x)` gives, or of length 1 when `x` is invalid,
/// as the ctypes layer makes it (the requested function then reports its own input error).
fn work<T: Narrow>(x: T) -> Vec<Complex<T>> {
    vec![Complex::default(); ricemath_mie::work_len(x).unwrap_or(1)]
}

/// The Mie coefficients `(a, b)`, the first `n_max` values, as the ctypes layer gives them;
/// the buffers have the length `terms(x)`, or 1 when `x` is invalid.
///
/// # Errors
///
/// The core error of `coefficients`.
fn coefficients_of<T: Narrow>(
    x: T,
    m: Complex<T>,
) -> Result<(Vec<Complex<T>>, Vec<Complex<T>>), Error> {
    let n = ricemath_mie::terms(x).unwrap_or(1);
    let mut a = vec![Complex::default(); n];
    let mut b = vec![Complex::default(); n];
    let used = ricemath_mie::coefficients(x, m, &mut a, &mut b)?;
    a.truncate(used);
    b.truncate(used);
    Ok((a, b))
}

/// Defines one Python function: argument conversion, the core call with the GIL released,
/// and the error of the C argument names `$names`.
macro_rules! define {
    ($n:ident, $t:ty, ($($a:ident: $k:ident),+), $out:ident, $names:expr, $call:expr) => {
        #[doc = concat!("`", stringify!($n), "` of the ctypes layer, through the Rust core.")]
        #[pyfunction]
        #[pyo3(signature = ($($a),+))]
        fn $n<'py>(py: Python<'py>, $($a: &Bound<'py, PyAny>),+) -> PyResult<Bound<'py, PyAny>> {
            let args = ($($k::<$t>($a)?),+);
            match py.detach(move || ($call)(args)) {
                Ok(value) => $out(py, value),
                Err(e) => Err(to_py_err(py, &e, $names)),
            }
        }
    };
}

/// Defines the f64 and f32 forms of one function.
macro_rules! both {
    ($n:ident, $n32:ident, $($rest:tt)*) => {
        define!($n, f64, $($rest)*);
        define!($n32, f32, $($rest)*);
    };
}

// Source module `_basic` of the ctypes package.
both!(terms, terms_f32, (x: real), out_count, &["x", "out"], ricemath_mie::terms);
both!(work_len, work_len_f32, (x: real), out_count, &["x", "out"], ricemath_mie::work_len);
both!(
    size_parameter,
    size_parameter_f32,
    (radius: real, wavelength: real, n_medium: real),
    out_real,
    &["radius", "wavelength", "n_medium", "out"],
    |(r, w, n)| ricemath_mie::size_parameter(r, w, n)
);
both!(
    relative_index,
    relative_index_f32,
    (m: complex, n_medium: real),
    out_complex,
    &["m", "n_medium", "out"],
    |(m, n)| ricemath_mie::relative_index(m, n)
);
both!(
    cross_section,
    cross_section_f32,
    (q: real, radius: real),
    out_real,
    &["q", "radius", "out"],
    |(q, r)| ricemath_mie::cross_section(q, r)
);

/// Defines the f64 and f32 forms of one function of `x` and `m` without a work buffer.
macro_rules! plain_xm {
    ($n:ident, $n32:ident, $core:path) => {
        both!($n, $n32, (x: real, m: complex), out_real, &["x", "m", "out"], |(x, m)| $core(x, m));
    };
}
plain_xm!(rayleigh_q_sca, rayleigh_q_sca_f32, ricemath_mie::rayleigh_q_sca);
plain_xm!(rayleigh_q_abs, rayleigh_q_abs_f32, ricemath_mie::rayleigh_q_abs);
plain_xm!(rayleigh_q_ext, rayleigh_q_ext_f32, ricemath_mie::rayleigh_q_ext);

/// The C argument names of a series function without `mu`.
const XM: &[&str] = &["x", "m", "work", "work_len", "out"];
/// The C argument names of a series function with `mu`.
const XM_MU: &[&str] = &["x", "m", "mu", "work", "work_len", "out"];

/// Defines the f64 and f32 forms of one series function of `x` and `m`.
macro_rules! series_xm {
    ($n:ident, $n32:ident, $out:ident, $core:path) => {
        both!($n, $n32, (x: real, m: complex), $out, XM, |(x, m)| $core(x, m, &mut work(x)));
    };
}
/// Defines the f64 and f32 forms of one series function of `x`, `m` and `mu`.
macro_rules! series_mu {
    ($n:ident, $n32:ident, $out:ident, $core:path) => {
        both!($n, $n32, (x: real, m: complex, mu: real), $out, XM_MU, |(x, m, mu)| $core(
            x,
            m,
            mu,
            &mut work(x)
        ));
    };
}

// Source module `_series` of the ctypes package.
series_xm!(q_ext, q_ext_f32, out_real, ricemath_mie::q_ext);
series_xm!(q_sca, q_sca_f32, out_real, ricemath_mie::q_sca);
series_xm!(q_abs, q_abs_f32, out_real, ricemath_mie::q_abs);
series_xm!(asymmetry, asymmetry_f32, out_real, ricemath_mie::asymmetry);
series_xm!(q_pr, q_pr_f32, out_real, ricemath_mie::q_pr);
series_xm!(q_back, q_back_f32, out_real, ricemath_mie::q_back);
series_mu!(amplitude_s1, amplitude_s1_f32, out_complex, ricemath_mie::amplitude_s1);
series_mu!(amplitude_s2, amplitude_s2_f32, out_complex, ricemath_mie::amplitude_s2);
series_mu!(mueller_s11, mueller_s11_f32, out_real, ricemath_mie::mueller_s11);
series_mu!(mueller_s12, mueller_s12_f32, out_real, ricemath_mie::mueller_s12);
series_mu!(mueller_s33, mueller_s33_f32, out_real, ricemath_mie::mueller_s33);
series_mu!(mueller_s34, mueller_s34_f32, out_real, ricemath_mie::mueller_s34);
series_mu!(phase_function, phase_function_f32, out_real, ricemath_mie::phase_function);
series_mu!(
    linear_polarization,
    linear_polarization_f32,
    out_real,
    ricemath_mie::linear_polarization
);
both!(
    coefficients,
    coefficients_f32,
    (x: real, m: complex),
    out_pairs,
    &["x", "m", "a", "a_len", "b", "b_len", "out"],
    |(x, m)| coefficients_of(x, m)
);

/// Makes one exception class with `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
    status: Option<i32>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("STATUS", status)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// Adds the listed functions to a module.
macro_rules! add_public {
    ($m:ident; $($f:ident),+ $(,)?) => {
        $($m.add_function(wrap_pyfunction!($f, $m)?)?;)+
    };
}

/// The module `pyrmmie._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = make_class(
        py,
        "MieError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A C error code and the detail of its failed call.",
        None,
    )?;
    let invalid = make_class(
        py,
        "InvalidInputError",
        &PyTuple::new(
            py,
            [base.clone(), py.get_type::<PyValueError>().into_any()],
        )?,
        "An argument violates the core input rules.",
        Some(RM_MIE_INVALID_INPUT),
    )?;
    let no_value = make_class(
        py,
        "NoValueError",
        &PyTuple::new(
            py,
            [base.clone(), py.get_type::<PyArithmeticError>().into_any()],
        )?,
        "Valid inputs have no finite result.",
        Some(RM_MIE_NO_VALUE),
    )?;
    m.add("MieError", base)?;
    m.add("InvalidInputError", invalid)?;
    m.add("NoValueError", no_value)?;
    m.add("__version__", ricemath_mie::VERSION)?;
    m.add_function(wrap_pyfunction!(raise_for_code, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    // Source module `_basic`.
    add_public!(m; terms, terms_f32, work_len, work_len_f32, size_parameter,
        size_parameter_f32, relative_index, relative_index_f32, cross_section,
        cross_section_f32, rayleigh_q_sca, rayleigh_q_sca_f32, rayleigh_q_abs,
        rayleigh_q_abs_f32, rayleigh_q_ext, rayleigh_q_ext_f32);
    // Source module `_series`.
    add_public!(m; q_ext, q_ext_f32, q_sca, q_sca_f32, q_abs, q_abs_f32, asymmetry,
        asymmetry_f32, q_pr, q_pr_f32, q_back, q_back_f32, amplitude_s1, amplitude_s1_f32,
        amplitude_s2, amplitude_s2_f32, mueller_s11, mueller_s11_f32, mueller_s12,
        mueller_s12_f32, mueller_s33, mueller_s33_f32, mueller_s34, mueller_s34_f32,
        phase_function, phase_function_f32, linear_polarization, linear_polarization_f32,
        coefficients, coefficients_f32);
    Ok(())
}
