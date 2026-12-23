//! The `_u` and `_f32_u` exports: measured inputs by value, one measured output per result.
//!
//! The arguments keep the order of the plain call; each real input becomes a `RmMeasured`
//! (`value`, `std_dev`) and a complex input a `RmMeasuredComplex` (`re`, `im`). One result is a
//! `RmMeasuredOut` (`value`, `std_dev`, `note`); a complex result is a `RmMeasuredComplexOut`
//! with one `RmMeasuredOut` per part. The error detail stays last. Inputs are independent. A
//! note is 0, or `kind + 256 * position`, where the one-based position counts the real inputs
//! in call order (a complex input counts twice: real part, then imaginary part). A call that
//! has a note still returns status 0: the caller must read the note. Outputs are written only
//! when the call returns 0.
use ricemath_mie::uncertain::{Propagated, UncertainError};
use ricemath_mie::{efficiency as ef, phase as ph, physical as py, rayleigh as ry};

use crate::{
    Fault, RM_MIE_BAD_STD_DEV, RM_MIE_NOTE_NEAR_LIMIT, RM_MIE_UNAVAILABLE, RM_MIE_UNKNOWN_ERROR,
    RmMieErrorDetail, fault_of, finish, null_code, run,
};

/// A measured real input.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured real output.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value; the bits of the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or `kind + 256 * position`; read it even after status 0.
    pub note: i32,
}

/// A measured complex input.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredComplex<T> {
    /// The real part.
    pub re: RmMeasured<T>,
    /// The imaginary part.
    pub im: RmMeasured<T>,
}

/// A measured complex output.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredComplexOut<T> {
    /// The real part.
    pub re: RmMeasuredOut<T>,
    /// The imaginary part.
    pub im: RmMeasuredOut<T>,
}

trait Push<T> {
    /// Write the inputs at `i` onward; return the next free index.
    fn push(&self, v: &mut [T], s: &mut [T], i: usize) -> usize;
}

fn put<T: Copy>(m: RmMeasured<T>, v: &mut [T], s: &mut [T], i: usize) {
    if let (Some(a), Some(b)) = (v.get_mut(i), s.get_mut(i)) {
        *a = m.value;
        *b = m.std_dev;
    }
}

impl<T: Copy> Push<T> for RmMeasured<T> {
    fn push(&self, v: &mut [T], s: &mut [T], i: usize) -> usize {
        put(*self, v, s, i);
        i + 1
    }
}

impl<T: Copy> Push<T> for RmMeasuredComplex<T> {
    fn push(&self, v: &mut [T], s: &mut [T], i: usize) -> usize {
        put(self.re, v, s, i);
        put(self.im, v, s, i + 1);
        i + 2
    }
}

fn mfault(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => {
            let pos = names.iter().position(|n| n == input).map_or(0, |k| k + 1);
            Fault {
                code: RM_MIE_BAD_STD_DEV + 256 * i32::try_from(pos).unwrap_or(0),
                field: "std_dev",
                reason: "the std_dev of an input is negative, infinite or NaN",
            }
        }
        UncertainError::Unavailable(u) => Fault {
            code: RM_MIE_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault {
            code: RM_MIE_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

fn out_one<T: Copy, const N: usize>(p: &Propagated<T, N>, names: &[&str; N]) -> RmMeasuredOut<T> {
    let note = p.output.warning.map_or(0, |w| {
        let pos = names
            .iter()
            .position(|n| *n == w.input)
            .map_or(0, |k| k + 1);
        RM_MIE_NOTE_NEAR_LIMIT + 256 * i32::try_from(pos).unwrap_or(0)
    });
    RmMeasuredOut {
        value: p.output.value,
        std_dev: p.output.std_dev,
        note,
    }
}

macro_rules! argty {
    (r, $t:ty) => {
        RmMeasured<$t>
    };
    (c, $t:ty) => {
        RmMeasuredComplex<$t>
    };
}

macro_rules! measured {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $nin:literal, $nargs:literal,
     [$($name:literal),+], ($($a:ident : $k:ident),+), $ot:ident, $p:ident => $conv:expr) => {
        measured!(@one $doc, $n, f64, $core, $nin, $nargs, [$($name),+], ($($a: $k),+), $ot, $p => $conv);
        measured!(@one $doc, $n32, f32, $core, $nin, $nargs, [$($name),+], ($($a: $k),+), $ot, $p => $conv);
    };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $nin:literal, $nargs:literal,
     [$($name:literal),+], ($($a:ident : $k:ident),+), $ot:ident, $p:ident => $conv:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is writable for one struct and is written only on status 0. `detail` is null
        /// or valid for one struct write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: argty!($k, $t),)+ out: *mut $ot<$t>, detail: *mut RmMieErrorDetail) -> i32 {
            const NAMES: [&str; $nin] = [$($name),+];
            let result = run(|| {
                null_check!(out => $nargs);
                let mut v = [<$t>::default(); $nin];
                let mut s = [<$t>::default(); $nin];
                let mut i = 0_usize;
                $( i = $a.push(&mut v, &mut s, i); )+
                let _ = i;
                let $p = $core(v, s, None).map_err(|e| mfault(&e, &NAMES))?;
                let value = $conv;
                // SAFETY: `out` is non-null; the caller guarantees it is writable.
                unsafe { out.write(value) };
                Ok(())
            });
            finish(result, detail)
        }
    };
}

macro_rules! one {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $nin:literal, $nargs:literal,
     [$($name:literal),+], ($($a:ident : $k:ident),+)) => {
        measured!($doc, $n, $n32, $core, $nin, $nargs, [$($name),+], ($($a: $k),+), RmMeasuredOut,
            p => out_one(&p, &NAMES));
    };
}

one!("Anomalous diffraction extinction efficiency, measured.",
    rm_mie_anomalous_diffraction_q_ext_u, rm_mie_anomalous_diffraction_q_ext_f32_u,
    ef::anomalous_diffraction_q_ext_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
one!("Anomalous diffraction absorption efficiency, measured.",
    rm_mie_anomalous_diffraction_q_abs_u, rm_mie_anomalous_diffraction_q_abs_f32_u,
    ef::anomalous_diffraction_q_abs_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
one!("Henyey-Greenstein phase function, measured.",
    rm_mie_henyey_greenstein_phase_u, rm_mie_henyey_greenstein_phase_f32_u,
    ph::henyey_greenstein_phase_propagate, 2, 2, ["g", "mu"], (g: r, mu: r));
one!("Henyey-Greenstein sample, measured.",
    rm_mie_henyey_greenstein_sample_u, rm_mie_henyey_greenstein_sample_f32_u,
    ph::henyey_greenstein_sample_propagate, 2, 2, ["g", "u"], (g: r, u: r));
one!("Rayleigh phase function, measured.",
    rm_mie_rayleigh_phase_u, rm_mie_rayleigh_phase_f32_u,
    ph::rayleigh_phase_propagate, 1, 1, ["mu"], (mu: r));
one!("Rayleigh phase sample, measured.",
    rm_mie_rayleigh_phase_sample_u, rm_mie_rayleigh_phase_sample_f32_u,
    ph::rayleigh_phase_sample_propagate, 1, 1, ["u"], (u: r));
one!("Size parameter, measured.",
    rm_mie_size_parameter_u, rm_mie_size_parameter_f32_u,
    py::size_parameter_propagate, 3, 3, ["radius", "wavelength", "n_medium"],
    (radius: r, wavelength: r, n_medium: r));
measured!("Relative index, measured; the result has a real and an imaginary part.",
    rm_mie_relative_index_u, rm_mie_relative_index_f32_u, py::relative_index_propagate, 3, 2,
    ["m_re", "m_im", "n_medium"], (m: c, n_medium: r), RmMeasuredComplexOut,
    p => RmMeasuredComplexOut { re: out_one(&p.0, &NAMES), im: out_one(&p.1, &NAMES) });
one!("Cross section, measured.",
    rm_mie_cross_section_u, rm_mie_cross_section_f32_u,
    py::cross_section_propagate, 2, 2, ["q", "radius"], (q: r, radius: r));
one!("Radius from size parameter, measured.",
    rm_mie_radius_from_size_parameter_u, rm_mie_radius_from_size_parameter_f32_u,
    py::radius_from_size_parameter_propagate, 3, 3, ["x", "wavelength", "n_medium"],
    (x: r, wavelength: r, n_medium: r));
one!("Wavelength from size parameter, measured.",
    rm_mie_wavelength_from_size_parameter_u, rm_mie_wavelength_from_size_parameter_f32_u,
    py::wavelength_from_size_parameter_propagate, 3, 3, ["x", "radius", "n_medium"],
    (x: r, radius: r, n_medium: r));
one!("Efficiency from cross section, measured.",
    rm_mie_efficiency_from_cross_section_u, rm_mie_efficiency_from_cross_section_f32_u,
    py::efficiency_from_cross_section_propagate, 2, 2, ["c", "radius"], (c: r, radius: r));
one!("Mass extinction coefficient, measured.",
    rm_mie_mass_extinction_coefficient_u, rm_mie_mass_extinction_coefficient_f32_u,
    py::mass_extinction_coefficient_propagate, 3, 3, ["q_ext", "radius", "density"],
    (q_ext: r, radius: r, density: r));
one!("Rayleigh scattering efficiency, measured.",
    rm_mie_rayleigh_q_sca_u, rm_mie_rayleigh_q_sca_f32_u,
    ry::rayleigh_q_sca_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
one!("Rayleigh absorption efficiency, measured.",
    rm_mie_rayleigh_q_abs_u, rm_mie_rayleigh_q_abs_f32_u,
    ry::rayleigh_q_abs_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
one!("Rayleigh extinction efficiency, measured.",
    rm_mie_rayleigh_q_ext_u, rm_mie_rayleigh_q_ext_f32_u,
    ry::rayleigh_q_ext_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
one!("Rayleigh backscattering efficiency, measured.",
    rm_mie_rayleigh_q_back_u, rm_mie_rayleigh_q_back_f32_u,
    ry::rayleigh_q_back_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
one!("Rayleigh extinction efficiency, second order, measured.",
    rm_mie_rayleigh_q_ext_second_order_u, rm_mie_rayleigh_q_ext_second_order_f32_u,
    ry::rayleigh_q_ext_second_order_propagate, 3, 2, ["x", "m_re", "m_im"], (x: r, m: c));
