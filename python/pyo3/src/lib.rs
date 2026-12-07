//! The pyo3 extension module `pyrmmie._native_pyo3` of ricemath-mie.
//!
//! This module holds the exception classes of `python/pyrmmie/_errors.py` (same names, bases,
//! fields and status numbers) and the one mapping from a Rust [`Error`] to the class that the
//! ctypes layer raises for the same C status.

use core::ffi::{CStr, c_char};

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_mie::Error;
use ricemath_mie_capi::{
    RM_MIE_INVALID_INPUT, RM_MIE_NO_VALUE, fault_of, rm_mie_error_kind, rm_mie_error_kind_name,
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
    // SAFETY: rm_mie_error_kind_name returns a pointer to a static, 0-terminated C string.
    let kind = unsafe { CStr::from_ptr(rm_mie_error_kind_name(code)) };
    let kind_name = kind.to_string_lossy().into_owned();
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
    m.add_function(wrap_pyfunction!(raise_for_code, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    Ok(())
}
