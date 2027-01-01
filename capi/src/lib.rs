//! Stateless C interface to `ricemath-mie`.
//!
//! * Codes: every function returns an `i32`. `RM_MIE_OK` (0) is success. Any other code is
//!   `kind + 256 * (k + 1)`, `k` the 0-based position of the offending argument, or `kind`
//!   alone when no argument is named. `rm_mie_error_kind` takes the kind (`code & 255`).
//! * Output rule: an output is written once, only on code 0.
//! * Work-buffer rule: a buffer is `(ptr, len)` of `Complex` values (`{re, im}` pairs). The
//!   caller guarantees `len` valid, writable elements. The library allocates nothing and
//!   keeps no state; the contents of a work buffer after a call are unspecified.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};

use ricemath_mie::{Complex, Error};

// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_MIE_OK: i32 = 0;
/// An input is invalid (`Error::InvalidInput`).
pub const RM_MIE_INVALID_INPUT: i32 = 1;
/// The inputs are valid but there is no finite result (`Error::NoValue`).
pub const RM_MIE_NO_VALUE: i32 = 2;
/// A pointer argument is null.
pub const RM_MIE_NULL_POINTER: i32 = 3;
/// The core function panicked.
pub const RM_MIE_PANIC: i32 = 4;
/// An error variant that this version does not know (`Error` is `#[non_exhaustive]`).
pub const RM_MIE_UNKNOWN_ERROR: i32 = 5;

/// An exact ratio `num / den` of two `int64_t`. An input with `den` 0 is an error.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// The numerator.
    pub num: i64,
    /// The denominator.
    pub den: i64,
}

/// Caller-owned details, shared by the f64 and f32 interfaces.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMieErrorDetail {
    /// The returned status code.
    pub code: i32,
    /// Validity bits for numeric fields; currently always zero.
    pub set: u32,
    /// Expected count, valid only with `RM_MIE_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Actual count, valid only with `RM_MIE_DETAIL_FOUND`.
    pub found: u64,
    /// Index, valid only with `RM_MIE_DETAIL_INDEX`.
    pub index: u64,
    /// Expected value, valid only with `RM_MIE_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Actual value, valid only with `RM_MIE_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core argument name as zero-terminated UTF-8.
    pub field: [c_char; 32],
    /// Explanation as zero-terminated UTF-8.
    pub reason: [c_char; 128],
}
/// The expected count is valid.
pub const RM_MIE_DETAIL_EXPECTED: u32 = 1;
/// The actual count is valid.
pub const RM_MIE_DETAIL_FOUND: u32 = 2;
/// The index is valid.
pub const RM_MIE_DETAIL_INDEX: u32 = 4;
/// The expected value is valid.
pub const RM_MIE_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The actual value is valid.
pub const RM_MIE_DETAIL_FOUND_VALUE: u32 = 16;

const EMPTY_DETAIL: RmMieErrorDetail = RmMieErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// A compact error used until the caller's detail is written.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Converts a core error, retaining its core field name even when it has no C position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

impl Fault {
    /// Expands this fault into zero-filled caller details without allocating.
    #[must_use]
    pub fn detail(&self) -> RmMieErrorDetail {
        let mut detail = EMPTY_DETAIL;
        detail.code = self.code;
        copy_text(self.field, &mut detail.field);
        copy_text(self.reason, &mut detail.reason);
        detail
    }
}

fn copy_text(text: &str, dst: &mut [c_char]) {
    dst.fill(0);
    let mut len = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (slot, byte) in dst.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

/// The code of an error: `kind + 256 * (k + 1)`, `k` the position of the error's input name
/// in `inputs`, or the kind alone when the error has no name or the name is not in `inputs`.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_MIE_INVALID_INPUT, Some(*name)),
        Error::NoValue { .. } => (RM_MIE_NO_VALUE, None),
        _ => (RM_MIE_UNKNOWN_ERROR, None),
    };
    let pos = name.and_then(|n| inputs.iter().position(|i| *i == n));
    match pos.and_then(|k| i32::try_from(k + 1).ok()) {
        Some(p) => kind + 256 * p,
        None => kind,
    }
}

/// The code of a null pointer at the 0-based argument position `k`.
fn null_code(k: i32) -> i32 {
    RM_MIE_NULL_POINTER + 256 * (k + 1)
}

/// Runs one export operation, catching panics before the detail write.
fn run(f: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(Fault {
            code: RM_MIE_PANIC,
            field: "",
            reason: "the library had an internal error",
        }))
    }
    #[cfg(not(feature = "std"))]
    f()
}

/// Writes the entire detail once, after outputs and panic handling, without reading it.
/// The export caller guarantees a non-null detail is valid, aligned and disjoint.
fn finish(result: Result<(), Fault>, detail: *mut RmMieErrorDetail) -> i32 {
    let value = match result {
        Ok(()) => EMPTY_DETAIL,
        Err(fault) => fault.detail(),
    };
    if !detail.is_null() {
        // SAFETY: the export caller guarantees one valid, aligned, disjoint struct write.
        unsafe { detail.write(value) };
    }
    value.code
}

/// The kind of a code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the kind of a code, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_error_kind_name(code: i32) -> *const c_char {
    let s: &'static CStr = match code & 255 {
        RM_MIE_OK => c"ok",
        RM_MIE_INVALID_INPUT => c"invalid_input",
        RM_MIE_NO_VALUE => c"no_value",
        RM_MIE_NULL_POINTER => c"null_pointer",
        RM_MIE_PANIC => c"panic",
        RM_MIE_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    };
    s.as_ptr()
}

const VERSION_LEN: usize = ricemath_mie::VERSION.len();
static VERSION_C: [u8; VERSION_LEN + 1] = {
    let mut a = [0_u8; VERSION_LEN + 1];
    let mut src = ricemath_mie::VERSION.as_bytes();
    let mut dst: &mut [u8] = &mut a;
    while let (Some((s, sr)), Some((d, dr))) = (src.split_first(), dst.split_first_mut()) {
        *d = *s;
        src = sr;
        dst = dr;
    }
    a
};

/// The library version as a static, 0-terminated C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

macro_rules! both {
    ($mac:ident, $doc:literal, $n:ident, $n32:ident, $($r:tt)*) => {
        $mac!(@one $doc, $n, f64, $($r)*);
        $mac!(@one $doc, $n32, f32, $($r)*);
    };
}
macro_rules! null_check {
    ($($p:expr => $k:expr),+) => {
        $(if $p.is_null() {
            return Err(Fault { code: null_code($k), field: stringify!($p), reason: "the pointer is null" });
        })+
    };
}
macro_rules! export {
    ($doc:literal, $n:ident, $o:ty, $k:expr, ($($a:ident: $at:ty),*), $names:expr, $call:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Pointers must be null or valid; `out` is written only on code 0.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument or a work buffer. Overlap is not checked.
        /// Each thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $at,)* out: *mut $o, detail: *mut RmMieErrorDetail) -> i32 {
            let result = run(|| {
                null_check!(out => $k);
                let value = $call.map_err(|e| fault_of(&e, $names))?;
                // SAFETY: `out` is non-null; the caller guarantees it is writable.
                unsafe { out.write(value) };
                Ok(())
            });
            finish(result, detail)
        }
    };
}
macro_rules! shape_x {
    ($doc:literal, $n:ident, $n32:ident, $($r:tt)*) => { both!(shape_x, $doc, $n, $n32, $($r)*); };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $x:ident) => {
        export!($doc, $n, usize, 1, ($x: $t), &[stringify!($x), "out"], $core($x));
    };
}
macro_rules! shape_floats {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $($a:ident),+; $k:expr) => { both!(shape_floats, $doc, $n, $n32, $core, $($a),+; $k); };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $($a:ident),+; $k:expr) => {
        export!($doc, $n, $t, $k, ($($a: $t),+), &[$(stringify!($a),)+ "out"], $core($($a),+));
    };
}
macro_rules! shape_x_m {
    ($doc:literal, $n:ident, $n32:ident, $core:path) => { both!(shape_x_m, $doc, $n, $n32, $core); };
    (@one $doc:literal, $n:ident, $t:ty, $core:path) => {
        export!($doc, $n, $t, 2, (x: $t, m: Complex<$t>), &["x", "m", "out"], $core(x, m));
    };
}
macro_rules! shape_m_float {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $f:ident) => { both!(shape_m_float, $doc, $n, $n32, $core, $f); };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $f:ident) => {
        export!($doc, $n, Complex<$t>, 2, (m: Complex<$t>, $f: $t), &["m", stringify!($f), "out"], $core(m, $f));
    };
}
macro_rules! shape_work {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $o:ident $(, $mu:ident)?; $k:expr) => {
        both!(shape_work, $doc, $n, $n32, $core, $o $(, $mu)?; $k);
    };
    (@type scalar, $t:ty) => { $t };
    (@type complex, $t:ty) => { Complex<$t> };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $o:ident $(, $mu:ident)?; $k:expr) => {
        #[doc = $doc]
        /// `work` needs at least `rm_mie_work_len(x)` complex elements.
        ///
        /// # Safety
        /// `work` must be null or aligned and valid for `work_len` writable elements.
        /// `out` must be null or aligned and valid for one write, disjoint from `work`.
        /// `detail` is null or aligned and valid for one struct write, disjoint from
        /// all other arguments. Each concurrent call uses its own buffers and detail.
        /// Outputs are written only on code 0; overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            x: $t, m: Complex<$t>, $($mu: $t,)? work: *mut Complex<$t>, work_len: usize,
            out: *mut shape_work!(@type $o, $t), detail: *mut RmMieErrorDetail,
        ) -> i32 {
            let result = run(|| {
                null_check!(work => $k, out => $k + 2);
                // SAFETY: work is non-null; the caller guarantees work_len writable elements.
                let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
                let names = ["x", "m", $(stringify!($mu),)? "work", "work_len", "out"];
                let value = $core(x, m, $($mu,)? work).map_err(|e| fault_of(&e, &names))?;
                // SAFETY: out is non-null; the caller guarantees one disjoint writable element.
                unsafe { out.write(value) };
                Ok(())
            });
            finish(result, detail)
        }
    };
}
macro_rules! shape_coefficients {
    ($doc:literal, $n:ident, $n32:ident, $core:path) => { both!(shape_coefficients, $doc, $n, $n32, $core); };
    (@one $doc:literal, $n:ident, $t:ty, $core:path) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `a` and `b` must be null or valid for `a_len` and `b_len` writable elements, and
        /// `out` null or valid for one write. They are written only on code 0.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument or a work buffer. Overlap is not checked.
        /// Each thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            x: $t,
            m: Complex<$t>,
            a: *mut Complex<$t>,
            a_len: usize,
            b: *mut Complex<$t>,
            b_len: usize,
            out: *mut usize,
            detail: *mut RmMieErrorDetail,
        ) -> i32 {
            let result = run(|| {
                null_check!(a => 2, b => 4, out => 6);
                // SAFETY: `a` is non-null; the caller guarantees `a_len` writable elements.
                let a = unsafe { core::slice::from_raw_parts_mut(a, a_len) };
                // SAFETY: `b` is non-null; the caller guarantees `b_len` writable elements.
                let b = unsafe { core::slice::from_raw_parts_mut(b, b_len) };
                let names = ["x", "m", "a", "a_len", "b", "b_len", "out"];
                let value = $core(x, m, a, b).map_err(|e| fault_of(&e, &names))?;
                // SAFETY: `out` is non-null; the caller guarantees it is writable.
                unsafe { out.write(value) };
                Ok(())
            });
            finish(result, detail)
        }
    };
}
macro_rules! shape_mean {
    ($doc:literal, $n:ident, $n32:ident, $core:path) => { both!(shape_mean, $doc, $n, $n32, $core); };
    (@one $doc:literal, $n:ident, $t:ty, $core:path) => {
        #[doc = $doc]
        /// `work` needs at least `rm_mie_work_len(x)` complex elements for the largest `x`.
        ///
        /// # Safety
        /// `xs`, `weights` and `work` must be null or aligned and valid for their lengths
        /// (`work` writable). `out` must be null or valid for one write. `detail` is null or
        /// valid for one struct write. All are disjoint; overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            xs: *const $t, xs_len: usize, weights: *const $t, weights_len: usize,
            m: Complex<$t>, work: *mut Complex<$t>, work_len: usize,
            out: *mut $t, detail: *mut RmMieErrorDetail,
        ) -> i32 {
            let result = run(|| {
                null_check!(xs => 0, weights => 2, work => 5, out => 7);
                // SAFETY: xs is non-null; the caller guarantees xs_len readable elements.
                let xs = unsafe { core::slice::from_raw_parts(xs, xs_len) };
                // SAFETY: weights is non-null; the caller guarantees weights_len readable elements.
                let weights = unsafe { core::slice::from_raw_parts(weights, weights_len) };
                // SAFETY: work is non-null; the caller guarantees work_len writable elements.
                let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
                let names = ["xs", "xs_len", "weights", "weights_len", "m", "work", "work_len", "out"];
                let value = $core(xs, weights, m, work).map_err(|e| fault_of(&e, &names))?;
                // SAFETY: out is non-null; the caller guarantees one disjoint writable element.
                unsafe { out.write(value) };
                Ok(())
            });
            finish(result, detail)
        }
    };
}
shape_x!(
    "Number of terms of the series for size parameter `x`.",
    rm_mie_terms,
    rm_mie_terms_f32,
    ricemath_mie::coefficients::terms,
    x
);
#[rustfmt::skip]
shape_x!("Length of the work buffer for size parameter `x`.", rm_mie_work_len, rm_mie_work_len_f32, ricemath_mie::coefficients::work_len, x);
#[rustfmt::skip]
shape_coefficients!("Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.", rm_mie_coefficients, rm_mie_coefficients_f32, ricemath_mie::coefficients::coefficients);
shape_floats!("Size parameter from radius, wavelength and medium index.", rm_mie_size_parameter, rm_mie_size_parameter_f32, ricemath_mie::physical::size_parameter, radius, wavelength, n_medium; 3);
#[rustfmt::skip]
shape_m_float!("Relative refractive index of a particle in a medium.", rm_mie_relative_index, rm_mie_relative_index_f32, ricemath_mie::physical::relative_index, n_medium);
shape_floats!("Cross section from an efficiency and a radius.", rm_mie_cross_section, rm_mie_cross_section_f32, ricemath_mie::physical::cross_section, q, radius; 2);
#[rustfmt::skip]
shape_x_m!("Rayleigh scattering efficiency.", rm_mie_rayleigh_q_sca, rm_mie_rayleigh_q_sca_f32, ricemath_mie::rayleigh::rayleigh_q_sca);
#[rustfmt::skip]
shape_x_m!("Rayleigh absorption efficiency.", rm_mie_rayleigh_q_abs, rm_mie_rayleigh_q_abs_f32, ricemath_mie::rayleigh::rayleigh_q_abs);
#[rustfmt::skip]
shape_x_m!("Rayleigh extinction efficiency.", rm_mie_rayleigh_q_ext, rm_mie_rayleigh_q_ext_f32, ricemath_mie::rayleigh::rayleigh_q_ext);

#[rustfmt::skip]
shape_work!("Extinction efficiency.", rm_mie_q_ext, rm_mie_q_ext_f32, ricemath_mie::efficiency::q_ext, scalar; 2);
#[rustfmt::skip]
shape_work!("Scattering efficiency.", rm_mie_q_sca, rm_mie_q_sca_f32, ricemath_mie::efficiency::q_sca, scalar; 2);
#[rustfmt::skip]
shape_work!("Absorption efficiency.", rm_mie_q_abs, rm_mie_q_abs_f32, ricemath_mie::efficiency::q_abs, scalar; 2);
#[rustfmt::skip]
shape_work!("Mean scattering cosine.", rm_mie_asymmetry, rm_mie_asymmetry_f32, ricemath_mie::asymmetry::asymmetry, scalar; 2);
#[rustfmt::skip]
shape_work!("Radiation pressure efficiency.", rm_mie_q_pr, rm_mie_q_pr_f32, ricemath_mie::asymmetry::q_pr, scalar; 2);
#[rustfmt::skip]
shape_work!("Backscattering efficiency.", rm_mie_q_back, rm_mie_q_back_f32, ricemath_mie::backscatter::q_back, scalar; 2);
#[rustfmt::skip]
shape_work!("Perpendicular complex scattering amplitude at cosine `mu`.", rm_mie_amplitude_s1, rm_mie_amplitude_s1_f32, ricemath_mie::amplitude::amplitude_s1, complex, mu; 3);
#[rustfmt::skip]
shape_work!("Parallel complex scattering amplitude at cosine `mu`.", rm_mie_amplitude_s2, rm_mie_amplitude_s2_f32, ricemath_mie::amplitude::amplitude_s2, complex, mu; 3);
#[rustfmt::skip]
shape_work!("Mueller intensity element `S11` at cosine `mu`.", rm_mie_mueller_s11, rm_mie_mueller_s11_f32, ricemath_mie::mueller::mueller_s11, scalar, mu; 3);
#[rustfmt::skip]
shape_work!("Mueller element `S12` at cosine `mu`.", rm_mie_mueller_s12, rm_mie_mueller_s12_f32, ricemath_mie::mueller::mueller_s12, scalar, mu; 3);
#[rustfmt::skip]
shape_work!("Mueller element `S33` at cosine `mu`.", rm_mie_mueller_s33, rm_mie_mueller_s33_f32, ricemath_mie::mueller::mueller_s33, scalar, mu; 3);
#[rustfmt::skip]
shape_work!("Mueller element `S34` at cosine `mu`.", rm_mie_mueller_s34, rm_mie_mueller_s34_f32, ricemath_mie::mueller::mueller_s34, scalar, mu; 3);
#[rustfmt::skip]
shape_work!("Phase function at cosine `mu`, with integral 1 over the sphere.", rm_mie_phase_function, rm_mie_phase_function_f32, ricemath_mie::phase::phase_function, scalar, mu; 3);
#[rustfmt::skip]
shape_work!("Degree of linear polarization, positive perpendicular to the scattering plane.", rm_mie_linear_polarization, rm_mie_linear_polarization_f32, ricemath_mie::phase::linear_polarization, scalar, mu; 3);
#[rustfmt::skip]
shape_coefficients!("Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.", rm_mie_internal_coefficients, rm_mie_internal_coefficients_f32, ricemath_mie::coefficients::internal_coefficients);
#[rustfmt::skip]
shape_work!("Forward complex scattering amplitude.", rm_mie_forward_amplitude, rm_mie_forward_amplitude_f32, ricemath_mie::amplitude::forward_amplitude, complex; 2);
#[rustfmt::skip]
shape_work!("Backward complex scattering amplitude.", rm_mie_back_amplitude, rm_mie_back_amplitude_f32, ricemath_mie::amplitude::back_amplitude, complex; 2);
#[rustfmt::skip]
shape_work!("Extinction efficiency from the optical theorem.", rm_mie_q_ext_optical_theorem, rm_mie_q_ext_optical_theorem_f32, ricemath_mie::amplitude::q_ext_optical_theorem, scalar; 2);
#[rustfmt::skip]
shape_work!("Lidar ratio, extinction over backscatter.", rm_mie_lidar_ratio, rm_mie_lidar_ratio_f32, ricemath_mie::backscatter::lidar_ratio, scalar; 2);
#[rustfmt::skip]
shape_work!("Single scattering albedo.", rm_mie_single_scattering_albedo, rm_mie_single_scattering_albedo_f32, ricemath_mie::efficiency::single_scattering_albedo, scalar; 2);
#[rustfmt::skip]
shape_x_m!("Extinction efficiency in the anomalous diffraction approximation.", rm_mie_anomalous_diffraction_q_ext, rm_mie_anomalous_diffraction_q_ext_f32, ricemath_mie::efficiency::anomalous_diffraction_q_ext);
#[rustfmt::skip]
shape_x_m!("Absorption efficiency in the anomalous diffraction approximation.", rm_mie_anomalous_diffraction_q_abs, rm_mie_anomalous_diffraction_q_abs_f32, ricemath_mie::efficiency::anomalous_diffraction_q_abs);
#[rustfmt::skip]
shape_mean!("Weighted mean extinction efficiency over the sizes `xs`.", rm_mie_mean_q_ext, rm_mie_mean_q_ext_f32, ricemath_mie::efficiency::mean_q_ext);
#[rustfmt::skip]
shape_mean!("Weighted mean scattering efficiency over the sizes `xs`.", rm_mie_mean_q_sca, rm_mie_mean_q_sca_f32, ricemath_mie::efficiency::mean_q_sca);
#[rustfmt::skip]
shape_mean!("Weighted mean absorption efficiency over the sizes `xs`.", rm_mie_mean_q_abs, rm_mie_mean_q_abs_f32, ricemath_mie::efficiency::mean_q_abs);
shape_floats!("Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.", rm_mie_henyey_greenstein_phase, rm_mie_henyey_greenstein_phase_f32, ricemath_mie::phase::henyey_greenstein_phase, g, mu; 2);
shape_floats!("Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.", rm_mie_henyey_greenstein_sample, rm_mie_henyey_greenstein_sample_f32, ricemath_mie::phase::henyey_greenstein_sample, g, u; 2);
shape_floats!("Rayleigh phase function at cosine `mu`.", rm_mie_rayleigh_phase, rm_mie_rayleigh_phase_f32, ricemath_mie::phase::rayleigh_phase, mu; 1);
shape_floats!("Rayleigh scattering cosine sampled from `u`.", rm_mie_rayleigh_phase_sample, rm_mie_rayleigh_phase_sample_f32, ricemath_mie::phase::rayleigh_phase_sample, u; 1);
shape_floats!("Radius from size parameter, wavelength and medium index.", rm_mie_radius_from_size_parameter, rm_mie_radius_from_size_parameter_f32, ricemath_mie::physical::radius_from_size_parameter, x, wavelength, n_medium; 3);
shape_floats!("Wavelength from size parameter, radius and medium index.", rm_mie_wavelength_from_size_parameter, rm_mie_wavelength_from_size_parameter_f32, ricemath_mie::physical::wavelength_from_size_parameter, x, radius, n_medium; 3);
shape_floats!("Efficiency from a cross section and a radius.", rm_mie_efficiency_from_cross_section, rm_mie_efficiency_from_cross_section_f32, ricemath_mie::physical::efficiency_from_cross_section, c, radius; 2);
shape_floats!("Mass extinction coefficient from efficiency, radius and density.", rm_mie_mass_extinction_coefficient, rm_mie_mass_extinction_coefficient_f32, ricemath_mie::physical::mass_extinction_coefficient, q_ext, radius, density; 3);
#[rustfmt::skip]
shape_x_m!("Rayleigh backscattering efficiency.", rm_mie_rayleigh_q_back, rm_mie_rayleigh_q_back_f32, ricemath_mie::rayleigh::rayleigh_q_back);
#[rustfmt::skip]
shape_x_m!("Rayleigh extinction efficiency with the second-order term.", rm_mie_rayleigh_q_ext_second_order, rm_mie_rayleigh_q_ext_second_order_f32, ricemath_mie::rayleigh::rayleigh_q_ext_second_order);

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::null_mut;
    use ricemath_mie as core_mie;

    macro_rules! series_suite {
        ($mod:ident, $t:ty, [$($f:ident => $module:ident::$core:ident),+],
         [$($a:ident => $am:ident::$ac:ident),+], [$($c:ident => $cc:ident),+]) => {
            mod $mod {
                use super::*;
                type T = $t;

                #[test]
                fn scalar_series_match_core_and_errors() {
                    $(series_suite!(@check $f, core_mie::$module::$core::<T>, 9.0, |v: T| v.to_bits(), 2);)+
                }
                #[test]
                fn angular_series_match_core_and_errors() {
                    for mu in [-1.0, 0.0, 1.0] {
                        $(series_suite!(@check $a, core_mie::$am::$ac::<T>, 9.0, |v: T| v.to_bits(), 3, mu);)+
                        $(series_suite!(@check $c, core_mie::amplitude::$cc::<T>,
                            Complex::new(9.0, 8.0), |v: Complex<T>| (v.re.to_bits(), v.im.to_bits()), 3, mu);)+
                    }
                    let mut work = vec![Complex::default(); core_mie::work_len::<T>(2.0).unwrap()];
                    let n = work.len();
                    let m = Complex::new(1.5, 0.01);
                    $(series_suite!(@mu $a, 9.0, |v: T| v.to_bits(), work, n, m);)+
                    $(series_suite!(@mu $c, Complex::new(9.0, 8.0),
                        |v: Complex<T>| (v.re.to_bits(), v.im.to_bits()), work, n, m);)+
                }
                #[test]
                fn extinction_paradox_and_energy_difference() {
                    let mut work = vec![Complex::default(); core_mie::work_len::<T>(1e4).unwrap()];
                    let m = Complex::new(1.33, 0.0);
                    let mut out = 0.0;
                    // SAFETY: work and out are valid disjoint buffers; detail is null.
                    assert_eq!(unsafe { series_suite!(@ext [$($f),+])(1e4, m, work.as_mut_ptr(), work.len(), &raw mut out, null_mut()) }, 0);
                    assert!(core_mie::Float::abs(out - 2.0) < 0.01);
                    let mut values = Vec::new();
                    $(
                        // SAFETY: work and out are valid disjoint buffers; detail is null.
                        assert_eq!(unsafe { $f(2.0, m, work.as_mut_ptr(), work.len(), &raw mut out, null_mut()) }, 0);
                        values.push(out);
                    )+
                    let [ext, sca, abs, ..] = values.as_slice() else { panic!("three efficiencies required") };
                    let expected = core_mie::efficiency::q_ext(2.0, m, &mut work).unwrap()
                        - core_mie::efficiency::q_sca(2.0, m, &mut work).unwrap()
                        - core_mie::efficiency::q_abs(2.0, m, &mut work).unwrap();
                    assert_eq!((ext - sca - abs).to_bits(), expected.to_bits());
                }
            }
        };
        (@ext [$first:ident, $($rest:ident),+]) => { $first };
        (@check $f:ident, $core:path, $mark:expr, $bits:expr, $k:expr $(, $mu:expr)?) => {{
            let bits = $bits;
            for x in [1e-3, 2.0, 100.0] {
                let mut work = vec![Complex::default(); core_mie::work_len::<T>(x).unwrap()];
                for m in [Complex::new(1.33, 0.0), Complex::new(1.5, 0.01)] {
                    let mut out = $mark;
                    let mut detail = dirty();
                    // SAFETY: work, out and detail are valid and disjoint.
                    assert_eq!(unsafe { $f(x, m, $($mu,)? work.as_mut_ptr(), work.len(), &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(bits(out), bits($core(x, m, $($mu,)? &mut work).unwrap()));
                    assert_eq!(detail, EMPTY_DETAIL);
                }
            }
            let mut work = vec![Complex::default(); core_mie::work_len::<T>(2.0).unwrap()];
            let (n, p) = (work.len(), work.as_mut_ptr());
            let m = Complex::new(1.5, 0.01);
            let mut out = $mark;
            let out_ptr = &raw mut out;
            for (x, index, ptr, len, dst, code, field, reason) in [
                (0.0, m, p, n, out_ptr, 257, "x", "must be finite and between 2^-20 and 1e4"),
                (2.0, Complex::new(0.0, 0.0), p, n, out_ptr, 513, "m", "both parts must be finite and at least 0, the modulus greater than 0 and at most 1000"),
                (2.0, m, p, n-1, out_ptr, 1+256*($k+1), "work", "is shorter than the stated rule (see work_len)"),
                (2.0, m, null_mut(), n, out_ptr, 3+256*($k+1), "work", "the pointer is null"),
                (2.0, m, null_mut(), 0, out_ptr, 3+256*($k+1), "work", "the pointer is null"),
                (2.0, m, p, n, null_mut(), 3+256*($k+3), "out", "the pointer is null"),
            ] {
                let mut detail = dirty();
                for d in [&raw mut detail, null_mut()] {
                    // SAFETY: non-null pointers are valid and disjoint, and len never exceeds work.
                    assert_eq!(unsafe { $f(x, index, $($mu,)? ptr, len, dst, d) }, code);
                    assert_eq!(bits(out), bits($mark));
                }
                check_detail(detail, code, field, reason);
            }
        }};
        (@mu $f:ident, $mark:expr, $bits:expr, $work:ident, $n:ident, $m:ident) => {{
            let bits = $bits;
            let mut out = $mark;
            let mut detail = dirty();
            for d in [&raw mut detail, null_mut()] {
                // SAFETY: work and out are valid disjoint buffers; detail is null or a live local.
                assert_eq!(unsafe { $f(2.0, $m, 1.5, $work.as_mut_ptr(), $n, &raw mut out, d) }, 769);
                assert_eq!(bits(out), bits($mark));
            }
            check_detail(detail, 769, "mu", "must be finite and between -1 and 1");
        }};
    }
    #[rustfmt::skip]
    series_suite!(series_f64, f64,
        [rm_mie_q_ext => efficiency::q_ext, rm_mie_q_sca => efficiency::q_sca, rm_mie_q_abs => efficiency::q_abs, rm_mie_asymmetry => asymmetry::asymmetry, rm_mie_q_pr => asymmetry::q_pr, rm_mie_q_back => backscatter::q_back],
        [rm_mie_mueller_s11 => mueller::mueller_s11, rm_mie_mueller_s12 => mueller::mueller_s12, rm_mie_mueller_s33 => mueller::mueller_s33, rm_mie_mueller_s34 => mueller::mueller_s34, rm_mie_phase_function => phase::phase_function, rm_mie_linear_polarization => phase::linear_polarization],
        [rm_mie_amplitude_s1 => amplitude_s1, rm_mie_amplitude_s2 => amplitude_s2]);
    #[rustfmt::skip]
    series_suite!(series_f32, f32,
        [rm_mie_q_ext_f32 => efficiency::q_ext, rm_mie_q_sca_f32 => efficiency::q_sca, rm_mie_q_abs_f32 => efficiency::q_abs, rm_mie_asymmetry_f32 => asymmetry::asymmetry, rm_mie_q_pr_f32 => asymmetry::q_pr, rm_mie_q_back_f32 => backscatter::q_back],
        [rm_mie_mueller_s11_f32 => mueller::mueller_s11, rm_mie_mueller_s12_f32 => mueller::mueller_s12, rm_mie_mueller_s33_f32 => mueller::mueller_s33, rm_mie_mueller_s34_f32 => mueller::mueller_s34, rm_mie_phase_function_f32 => phase::phase_function, rm_mie_linear_polarization_f32 => phase::linear_polarization],
        [rm_mie_amplitude_s1_f32 => amplitude_s1, rm_mie_amplitude_s2_f32 => amplitude_s2]);

    macro_rules! suite {
        ($m:ident, $t:ty, $tau:expr, $terms:ident, $wl:ident, $co:ident, $sp:ident, $ri:ident,
         $cs:ident, $qs:ident, $qa:ident, $qe:ident) => {
            mod $m {
                use super::*;
                type T = $t;
                fn c(re: T, im: T) -> Complex<T> {
                    Complex::new(re, im)
                }
                fn same(a: Complex<T>, b: Complex<T>) -> bool {
                    a.re.to_bits() == b.re.to_bits() && a.im.to_bits() == b.im.to_bits()
                }
                type P = *mut Complex<T>;
                fn failed(which: usize, detail: *mut RmMieErrorDetail) -> i32 {
                    let (mut out, mut value) = (99_usize, T::from(9_u8));
                    let mark = c(7.0, 7.0);
                    let (mut a, mut b) = ([mark; 15], [mark; 15]);
                    // SAFETY: buffers and outputs are live and disjoint; detail is supplied by the test.
                    let code = unsafe {
                        match which {
                            0 => $terms(0.0, &raw mut out, detail),
                            1 => $co(
                                2.0,
                                c(1.5, 0.0),
                                a.as_mut_ptr(),
                                14,
                                b.as_mut_ptr(),
                                15,
                                &raw mut out,
                                detail,
                            ),
                            2 => $qs(1.0, c(-1.0, 0.0), &raw mut value, detail),
                            _ => $co(
                                2.0,
                                c(1.5, 0.0),
                                a.as_mut_ptr(),
                                15,
                                b.as_mut_ptr(),
                                15,
                                null_mut(),
                                detail,
                            ),
                        }
                    };
                    assert_eq!(out, 99);
                    assert_eq!(value.to_bits(), T::from(9_u8).to_bits());
                    assert!(a.iter().chain(b.iter()).all(|v| same(*v, mark)));
                    code
                }
                #[test]
                fn error_details_and_reset() {
                    for (which, (code, field, reason)) in cases().into_iter().enumerate() {
                        let mut detail = dirty();
                        assert_eq!(failed(which, &raw mut detail), code);
                        check_detail(detail, code, field, reason);
                        assert_eq!(failed(which, null_mut()), code);
                        let mut out = 0;
                        // SAFETY: out and detail are separate live locals.
                        assert_eq!(unsafe { $terms(2.0, &raw mut out, &raw mut detail) }, 0);
                        assert_eq!(out, 15);
                        assert_eq!(detail, EMPTY_DETAIL);
                    }
                }
                #[cfg(feature = "std")]
                #[test]
                fn independent_threads() {
                    let threads: Vec<_> = cases()
                        .into_iter()
                        .enumerate()
                        .map(|(which, (code, field, reason))| {
                            std::thread::spawn(move || {
                                let mut detail = dirty();
                                assert_eq!(failed(which, &raw mut detail), code);
                                check_detail(detail, code, field, reason);
                            })
                        })
                        .collect();
                    for thread in threads {
                        thread.join().unwrap();
                    }
                }

                #[test]
                fn terms_and_work_len() {
                    for x in [1e-6, 2.0, 1e4] {
                        let (mut t, mut w) = (0_usize, 0_usize);
                        // SAFETY: both pointers come from live locals.
                        let r = unsafe {
                            (
                                $terms(x, &raw mut t, null_mut()),
                                $wl(x, &raw mut w, null_mut()),
                            )
                        };
                        assert_eq!(r, (0, 0));
                        assert_eq!(t, core_mie::terms(x).unwrap());
                        assert_eq!(w, core_mie::work_len(x).unwrap());
                        assert!(x.to_bits() != T::from(2_u8).to_bits() || w == 30);
                    }
                }
                #[test]
                fn coefficients_match_core() {
                    for x in [0.5, 2.0, 100.0] {
                        for m in [c(1.5, 0.0), c(1.33, 0.01)] {
                            let n = core_mie::terms(x).unwrap();
                            let mark = c(7.0, 7.0);
                            let (mut a, mut b) = (vec![mark; n + 2], vec![mark; n + 2]);
                            let mut out = 0_usize;
                            // SAFETY: buffers hold at least `n` elements; `out` is live.
                            let code = unsafe {
                                $co(
                                    x,
                                    m,
                                    a.as_mut_ptr(),
                                    n,
                                    b.as_mut_ptr(),
                                    n,
                                    &raw mut out,
                                    null_mut(),
                                )
                            };
                            assert_eq!((code, out), (0, n));
                            let (mut ea, mut eb) = (vec![mark; n], vec![mark; n]);
                            core_mie::coefficients(x, m, &mut ea, &mut eb).unwrap();
                            assert!((0..n).all(|k| same(a[k], ea[k]) && same(b[k], eb[k])));
                            assert!(same(a[n], mark) && same(b[n + 1], mark));
                        }
                    }
                }
                #[test]
                fn physical_and_rayleigh_match_core() {
                    let (mut o, mut oc) = (T::from(0_u8), c(0.0, 0.0));
                    let bits = |v: T| v.to_bits();
                    for (r, w, nm) in [(1.0, 2.0, 1.0), (0.3, 0.55, 1.33), (5.0, 0.4, 1.5)] {
                        // SAFETY: `o` is a live local.
                        assert_eq!(unsafe { $sp(r, w, nm, &raw mut o, null_mut()) }, 0);
                        let e = core_mie::physical::size_parameter(r, w, nm).unwrap();
                        assert_eq!(bits(o), bits(e));
                    }
                    for (m, nm) in [(c(1.5, 0.1), 1.0), (c(1.2, 0.0), 1.33)] {
                        // SAFETY: `oc` is a live local.
                        assert_eq!(unsafe { $ri(m, nm, &raw mut oc, null_mut()) }, 0);
                        assert!(same(oc, core_mie::physical::relative_index(m, nm).unwrap()));
                    }
                    for (q, r) in [(2.0, 1.0), (0.5, 3.0), (1.0, 0.1)] {
                        // SAFETY: `o` is a live local.
                        assert_eq!(unsafe { $cs(q, r, &raw mut o, null_mut()) }, 0);
                        assert_eq!(
                            bits(o),
                            bits(core_mie::physical::cross_section(q, r).unwrap())
                        );
                    }
                    for (x, m) in [
                        (0.01, c(1.5, 0.1)),
                        (0.1, c(1.33, 0.0)),
                        (0.05, c(2.0, 0.5)),
                    ] {
                        let e = [
                            core_mie::rayleigh::rayleigh_q_sca(x, m).unwrap(),
                            core_mie::rayleigh::rayleigh_q_abs(x, m).unwrap(),
                            core_mie::rayleigh::rayleigh_q_ext(x, m).unwrap(),
                        ];
                        for (f, e) in [$qs, $qa, $qe].into_iter().zip(e) {
                            // SAFETY: `o` is a live local.
                            assert_eq!(unsafe { f(x, m, &raw mut o, null_mut()) }, 0);
                            assert_eq!(bits(o), bits(e));
                        }
                    }
                    // SAFETY: `o` is a live local.
                    assert_eq!(unsafe { $qs(0.01, c(1.0, 0.0), &raw mut o, null_mut()) }, 0);
                    assert_eq!(o.to_bits(), 0);
                    // SAFETY: `o` is a live local.
                    assert_eq!(unsafe { $sp(1.0, $tau, 1.0, &raw mut o, null_mut()) }, 0);
                    assert!((o - 1.0).abs() <= 4.0 * T::EPSILON);
                }
                #[test]
                fn codes() {
                    let mark: T = 9.0;
                    let (mut o, mut t, mut oc) = (mark, 5_usize, c(0.0, 0.0));
                    // SAFETY: pointers are live locals.
                    unsafe {
                        assert_eq!($terms(0.0, &raw mut t, null_mut()), 257);
                        assert_eq!($qs(1.0, c(-1.0, 0.0), &raw mut o, null_mut()), 513);
                        assert_eq!($ri(c(1.5, 0.0), 0.0, &raw mut oc, null_mut()), 513);
                        assert_eq!($cs(1.0, -1.0, &raw mut o, null_mut()), 513);
                    }
                    assert_eq!((t, o), (5, mark));
                    let n = core_mie::terms(2.0).unwrap();
                    let mk = c(7.0, 7.0);
                    let (mut a, mut b) = (vec![mk; n], vec![mk; n]);
                    let mut out = 5_usize;
                    let (pa, pb): (P, P) = (a.as_mut_ptr(), b.as_mut_ptr());
                    let m = c(1.5, 0.0);
                    let po: *mut usize = &raw mut out;
                    // SAFETY: lengths are within the buffers; `out` is live.
                    unsafe {
                        assert_eq!($co(2.0, m, pa, n - 1, pb, n, po, null_mut()), 769);
                        assert_eq!($co(2.0, m, pa, n, pb, n - 1, po, null_mut()), 1281);
                        assert_eq!($co(2.0, m, null_mut(), 0, pb, n, po, null_mut()), 771);
                        assert_eq!($co(2.0, m, pa, n, pb, n, null_mut(), null_mut()), 1795);
                    }
                    assert_eq!(out, 5);
                    assert!(a.iter().chain(b.iter()).all(|v| same(*v, mk)));
                }
            }
        };
    }

    #[rustfmt::skip]
    suite!(f64s, f64, core::f64::consts::TAU, rm_mie_terms, rm_mie_work_len, rm_mie_coefficients, rm_mie_size_parameter, rm_mie_relative_index, rm_mie_cross_section, rm_mie_rayleigh_q_sca, rm_mie_rayleigh_q_abs, rm_mie_rayleigh_q_ext);
    #[rustfmt::skip]
    suite!(f32s, f32, core::f32::consts::TAU, rm_mie_terms_f32, rm_mie_work_len_f32, rm_mie_coefficients_f32, rm_mie_size_parameter_f32, rm_mie_relative_index_f32, rm_mie_cross_section_f32, rm_mie_rayleigh_q_sca_f32, rm_mie_rayleigh_q_abs_f32, rm_mie_rayleigh_q_ext_f32);
    #[test]
    fn error_code_rules() {
        let bad = |name| Error::InvalidInput { name, reason: "r" };
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["x"]), 2);
        assert_eq!(error_code(&bad("x"), &["x"]), 257);
        assert_eq!(error_code(&bad("q"), &["x"]), 1);
    }
    #[test]
    fn names_and_version() {
        let text = |p: *const c_char| {
            // SAFETY: the pointers are static C strings.
            unsafe { CStr::from_ptr(p) }.to_str().unwrap()
        };
        let names = [
            "ok",
            "invalid_input",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (code, n) in (0..).zip(names) {
            assert_eq!(text(rm_mie_error_kind_name(code)), n);
        }
        assert_eq!(text(rm_mie_error_kind_name(1281)), "invalid_input");
        assert_eq!(text(rm_mie_error_kind_name(99)), "unknown");
        assert_eq!(text(rm_mie_version()), ricemath_mie::VERSION);
        assert_eq!(rm_mie_error_kind(1281), 1);
    }
    #[test]
    fn layouts() {
        use core::mem::{offset_of, size_of};
        assert_eq!(
            (size_of::<Complex<f64>>(), offset_of!(Complex<f64>, im)),
            (16, 8)
        );
        assert_eq!(
            (size_of::<Complex<f32>>(), offset_of!(Complex<f32>, im)),
            (8, 4)
        );
    }

    fn dirty() -> RmMieErrorDetail {
        RmMieErrorDetail {
            code: -1,
            set: 31,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn cases() -> [(i32, &'static str, &'static str); 4] {
        [
            (257, "x", "must be finite and between 2^-20 and 1e4"),
            (769, "a", "is shorter than the stated rule (see work_len)"),
            (
                513,
                "m",
                "both parts must be finite and at least 0, the modulus greater than 0 and at most 1000",
            ),
            (1795, "out", "the pointer is null"),
        ]
    }
    fn check_text(bytes: &[c_char], text: &str) {
        let bytes: Vec<_> = bytes.iter().map(|b| b.to_ne_bytes()[0]).collect();
        assert_eq!(bytes.get(..text.len()), Some(text.as_bytes()));
        assert!(bytes.iter().skip(text.len()).all(|b| *b == 0));
        assert!(bytes.len() > text.len());
        assert!(core::str::from_utf8(&bytes).is_ok());
    }
    fn check_detail(d: RmMieErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, d.expected, d.found, d.index),
            (code, 0, 0, 0, 0)
        );
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmMieErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmMieErrorDetail, code),
                offset_of!(RmMieErrorDetail, set),
                offset_of!(RmMieErrorDetail, expected),
                offset_of!(RmMieErrorDetail, found),
                offset_of!(RmMieErrorDetail, index),
                offset_of!(RmMieErrorDetail, expected_value),
                offset_of!(RmMieErrorDetail, found_value),
                offset_of!(RmMieErrorDetail, field),
                offset_of!(RmMieErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_MIE_DETAIL_EXPECTED,
                RM_MIE_DETAIL_FOUND,
                RM_MIE_DETAIL_INDEX,
                RM_MIE_DETAIL_EXPECTED_VALUE,
                RM_MIE_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    #[test]
    fn fault_texts() {
        let e = Error::InvalidInput {
            name: "n_medium",
            reason: "r",
        };
        check_detail(
            fault_of(&e, &["m", "n_medium", "out"]).detail(),
            513,
            "n_medium",
            "r",
        );
        check_detail(fault_of(&e, &["x"]).detail(), 1, "n_medium", "r");
        let reason = "the result is not a finite value of the type";
        check_detail(
            fault_of(&Error::NoValue { reason }, &[]).detail(),
            2,
            "",
            reason,
        );
        for (text, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            check_text(
                &Fault {
                    code: 1,
                    field: text,
                    reason: text,
                }
                .detail()
                .field,
                expected,
            );
        }
        let long = "é".repeat(70);
        let mut bytes = [1; 128];
        copy_text(&long, &mut bytes);
        check_text(&bytes, &"é".repeat(63));
    }
    #[test]
    fn copy_text_exact_capacity_and_utf8_boundaries() {
        let mut empty = [];
        copy_text("é", &mut empty);
        let mut singleton = [1];
        copy_text("é", &mut singleton);
        assert_eq!(singleton, [0]);
        for (text, expected) in [
            ("", [0, 0, 0, 0]),
            ("abc", [97, 98, 99, 0]),
            ("abcd", [97, 98, 99, 0]),
            ("éé", [0xc3, 0xa9, 0, 0]),
            ("aéz", [97, 0xc3, 0xa9, 0]),
            ("a€", [97, 0, 0, 0]),
        ] {
            let mut dst = [1; 4];
            copy_text(text, &mut dst);
            assert_eq!(dst.map(|byte| byte.to_ne_bytes()[0]), expected);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut detail = dirty();
        let result = run(|| std::panic::resume_unwind(Box::new("test panic")));
        assert_eq!(finish(result, &raw mut detail), 4);
        check_detail(detail, 4, "", "the library had an internal error");
    }
}

mod uncertain;
pub use uncertain::*;

mod measured;
pub use measured::*;

#[rustfmt::skip]
mod forms;
pub use forms::*;
