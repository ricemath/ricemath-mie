//! The `_propagate` exports: measured inputs as `double` arrays, outputs as arrays.
//!
//! Arguments of every export, in order (0-based position for the code): `values` (0),
//! `std_devs` (1), `correlation` (2, row-major, null for independent inputs), `out_value` (3),
//! `out_std_dev` (4), `out_note` (5), `out_grad` (6, null to omit; row-major, one row per
//! output) and `detail` (7). A note is 0, or `kind + 256 * (input + 1)`; kind 1 is `near_limit`.
//! Outputs are written only when the call returns 0.
use core::ffi::{CStr, c_char};

use ricemath_mie::uncertain::{Propagated, UncertainError};
use ricemath_mie::{efficiency as ef, phase as ph, physical as py, rayleigh as ry};

use crate::{
    Fault, RM_MIE_INVALID_INPUT, RM_MIE_UNKNOWN_ERROR, RmMieErrorDetail, fault_of, finish,
    null_code, run,
};

/// A standard deviation is negative, infinite or NaN.
pub const RM_MIE_BAD_STD_DEV: i32 = 6;
/// The correlation matrix is not valid.
pub const RM_MIE_BAD_CORRELATION: i32 = 7;
/// Every output is unavailable.
pub const RM_MIE_UNAVAILABLE: i32 = 8;
/// Note kind: an input is near a limit or a seam.
pub const RM_MIE_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable.
pub const RM_MIE_NOTE_UNAVAILABLE: i32 = 2;

/// The text of a note, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_note_text(note: i32) -> *const c_char {
    let s: &'static CStr = match (note & 255, note >> 8) {
        (0, _) => c"",
        (1, 0) => c"near_limit",
        (1, 1) => c"near_limit: input 1",
        (1, 2) => c"near_limit: input 2",
        (1, 3) => c"near_limit: input 3",
        (1, _) => c"near_limit: a later input",
        (2, 0) => c"unavailable",
        (2, 1) => c"unavailable: input 1",
        (2, 2) => c"unavailable: input 2",
        (2, 3) => c"unavailable: input 3",
        (2, _) => c"unavailable: a later input",
        _ => c"unknown note",
    };
    s.as_ptr()
}

fn ufault(e: &UncertainError) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: RM_MIE_BAD_STD_DEV + 256 * 2,
            field: "std_dev",
            reason: if input.is_empty() {
                "std_dev is negative, infinite or NaN"
            } else {
                "the std_dev of an input is negative, infinite or NaN"
            },
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_MIE_BAD_CORRELATION + 256 * 3,
            field: "correlation",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_MIE_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => {
            let mut f = fault_of(p, &[]);
            if f.code & 255 == RM_MIE_INVALID_INPUT {
                f.code += 256;
            }
            f
        }
        _ => Fault {
            code: RM_MIE_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

fn write_rows<const N: usize>(
    rows: &[&Propagated<f64, N>],
    names: &[&str; N],
    out_value: *mut f64,
    out_std_dev: *mut f64,
    out_note: *mut i32,
    out_grad: *mut f64,
) {
    for (r, p) in rows.iter().enumerate() {
        let note = p.output.warning.map_or(0, |w| {
            let pos = names
                .iter()
                .position(|n| *n == w.input)
                .map_or(0, |k| k + 1);
            RM_MIE_NOTE_NEAR_LIMIT + 256 * i32::try_from(pos).unwrap_or(0)
        });
        let (pv, ps, pn) = (
            out_value.wrapping_add(r),
            out_std_dev.wrapping_add(r),
            out_note.wrapping_add(r),
        );
        // SAFETY: the caller guarantees each output holds one element per output row.
        unsafe { pv.write(p.output.value) };
        // SAFETY: as above.
        unsafe { ps.write(p.output.std_dev) };
        // SAFETY: as above.
        unsafe { pn.write(note) };
        if !out_grad.is_null() {
            let pg = out_grad.wrapping_add(r * N);
            // SAFETY: the caller guarantees `out_grad` holds one row of N per output row.
            let row = unsafe { core::slice::from_raw_parts_mut(pg, N) };
            row.copy_from_slice(&p.gradient);
        }
    }
}

macro_rules! propagate {
    ($doc:literal, $n:ident, $core:path, $rows:literal, $nin:literal, [$($name:literal),+], $p:ident => $pack:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `values`, `std_devs` and `correlation` (or null) are readable for the input count
        /// (`correlation`: its square); each output is writable for the output count, and
        /// `out_grad` (or null) for count times input count. `detail` is null or valid for one
        /// struct write. Outputs are written only on code 0. Overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            values: *const f64,
            std_devs: *const f64,
            correlation: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmMieErrorDetail,
        ) -> i32 {
            const NAMES: [&str; $nin] = [$($name),+];
            let result = run(|| {
                null_check!(values => 0, std_devs => 1, out_value => 3, out_std_dev => 4, out_note => 5);
                let mut v = [0.0_f64; $nin];
                let mut s = [0.0_f64; $nin];
                // SAFETY: both are non-null; the caller guarantees the input count of elements.
                unsafe {
                    v.copy_from_slice(core::slice::from_raw_parts(values, $nin));
                    s.copy_from_slice(core::slice::from_raw_parts(std_devs, $nin));
                }
                let mut r = [[0.0_f64; $nin]; $nin];
                if !correlation.is_null() {
                    // SAFETY: non-null; the caller guarantees the square of the input count.
                    let flat = unsafe { core::slice::from_raw_parts(correlation, $nin * $nin) };
                    for (row, src) in r.iter_mut().zip(flat.chunks($nin)) {
                        row.copy_from_slice(src);
                    }
                }
                let corr = if correlation.is_null() { None } else { Some(&r) };
                let p = $core(v, s, corr).map_err(|e| ufault(&e))?;
                let $p = &p;
                let rows: [&Propagated<f64, $nin>; $rows] = $pack;
                write_rows(&rows, &NAMES, out_value, out_std_dev, out_note, out_grad);
                Ok(())
            });
            finish(result, detail)
        }
    };
}

macro_rules! one {
    ($doc:literal, $n:ident, $core:path, $nin:literal, [$($name:literal),+]) => {
        propagate!($doc, $n, $core, 1, $nin, [$($name),+], p => [p]);
    };
}

one!(
    "Anomalous diffraction extinction efficiency with uncertainty.",
    rm_mie_anomalous_diffraction_q_ext_propagate,
    ef::anomalous_diffraction_q_ext_propagate,
    3,
    ["x", "m_re", "m_im"]
);
one!(
    "Anomalous diffraction absorption efficiency with uncertainty.",
    rm_mie_anomalous_diffraction_q_abs_propagate,
    ef::anomalous_diffraction_q_abs_propagate,
    3,
    ["x", "m_re", "m_im"]
);
one!(
    "Rayleigh phase function with uncertainty.",
    rm_mie_rayleigh_phase_propagate,
    ph::rayleigh_phase_propagate,
    1,
    ["mu"]
);
one!(
    "Henyey-Greenstein phase function with uncertainty.",
    rm_mie_henyey_greenstein_phase_propagate,
    ph::henyey_greenstein_phase_propagate,
    2,
    ["g", "mu"]
);
one!(
    "Henyey-Greenstein sample with uncertainty.",
    rm_mie_henyey_greenstein_sample_propagate,
    ph::henyey_greenstein_sample_propagate,
    2,
    ["g", "u"]
);
one!(
    "Rayleigh phase sample with uncertainty.",
    rm_mie_rayleigh_phase_sample_propagate,
    ph::rayleigh_phase_sample_propagate,
    1,
    ["u"]
);
one!(
    "Size parameter with uncertainty.",
    rm_mie_size_parameter_propagate,
    py::size_parameter_propagate,
    3,
    ["radius", "wavelength", "n_medium"]
);
propagate!("Relative index with uncertainty; two outputs (real, imaginary).",
    rm_mie_relative_index_propagate, py::relative_index_propagate, 2, 3, ["m_re", "m_im", "n_medium"],
    p => [&p.0, &p.1]);
one!(
    "Cross section with uncertainty.",
    rm_mie_cross_section_propagate,
    py::cross_section_propagate,
    2,
    ["q", "radius"]
);
one!(
    "Radius from size parameter with uncertainty.",
    rm_mie_radius_from_size_parameter_propagate,
    py::radius_from_size_parameter_propagate,
    3,
    ["x", "wavelength", "n_medium"]
);
one!(
    "Wavelength from size parameter with uncertainty.",
    rm_mie_wavelength_from_size_parameter_propagate,
    py::wavelength_from_size_parameter_propagate,
    3,
    ["x", "radius", "n_medium"]
);
one!(
    "Efficiency from cross section with uncertainty.",
    rm_mie_efficiency_from_cross_section_propagate,
    py::efficiency_from_cross_section_propagate,
    2,
    ["c", "radius"]
);
one!(
    "Mass extinction coefficient with uncertainty.",
    rm_mie_mass_extinction_coefficient_propagate,
    py::mass_extinction_coefficient_propagate,
    3,
    ["q_ext", "radius", "density"]
);
one!(
    "Rayleigh scattering efficiency with uncertainty.",
    rm_mie_rayleigh_q_sca_propagate,
    ry::rayleigh_q_sca_propagate,
    3,
    ["x", "m_re", "m_im"]
);
one!(
    "Rayleigh absorption efficiency with uncertainty.",
    rm_mie_rayleigh_q_abs_propagate,
    ry::rayleigh_q_abs_propagate,
    3,
    ["x", "m_re", "m_im"]
);
one!(
    "Rayleigh extinction efficiency with uncertainty.",
    rm_mie_rayleigh_q_ext_propagate,
    ry::rayleigh_q_ext_propagate,
    3,
    ["x", "m_re", "m_im"]
);
one!(
    "Rayleigh backscattering efficiency with uncertainty.",
    rm_mie_rayleigh_q_back_propagate,
    ry::rayleigh_q_back_propagate,
    3,
    ["x", "m_re", "m_im"]
);
one!(
    "Rayleigh extinction efficiency, second order, with uncertainty.",
    rm_mie_rayleigh_q_ext_second_order_propagate,
    ry::rayleigh_q_ext_second_order_propagate,
    3,
    ["x", "m_re", "m_im"]
);
