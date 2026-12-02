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

/// Runs the core call (inside `catch_unwind` with `std`), writes `*out` once on success.
///
/// # Safety
/// `out` must be non-null, aligned and writable.
unsafe fn finish<R>(f: impl FnOnce() -> Result<R, Error>, out: *mut R, names: &[&str]) -> i32 {
    #[cfg(feature = "std")]
    let Ok(r) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_MIE_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let r = f();
    match r {
        Ok(v) => {
            // SAFETY: the caller guarantees that `out` is non-null and writable.
            unsafe { out.write(v) };
            RM_MIE_OK
        }
        Err(e) => error_code(&e, names),
    }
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

/// Returns the null code of the first null pointer, with its argument position.
macro_rules! null_check {
    ($($p:expr => $k:expr),+) => {
        $(if $p.is_null() { return null_code($k); })+
    };
}

/// Shape `x`: one float in, one `usize` out.
macro_rules! shape_x {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $x:ident) => {
        shape_x!(@one $doc, $n, f64, $core, $x);
        shape_x!(@one $doc, $n32, f32, $core, $x);
    };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $x:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($x: $t, out: *mut usize) -> i32 {
            null_check!(out => 1);
            // SAFETY: `out` is non-null; the caller guarantees it is writable.
            unsafe { finish(|| $core($x), out, &[stringify!($x), "out"]) }
        }
    };
}

/// Shape `floats`: float arguments in, one float out.
macro_rules! shape_floats {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $($a:ident),+; $k:expr) => {
        shape_floats!(@one $doc, $n, f64, $core, $($a),+; $k);
        shape_floats!(@one $doc, $n32, f32, $core, $($a),+; $k);
    };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $($a:ident),+; $k:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($($a: $t,)+ out: *mut $t) -> i32 {
            null_check!(out => $k);
            // SAFETY: `out` is non-null; the caller guarantees it is writable.
            unsafe { finish(|| $core($($a),+), out, &[$(stringify!($a),)+ "out"]) }
        }
    };
}

/// Shape `x, m`: a float and a complex index in, one float out.
macro_rules! shape_x_m {
    ($doc:literal, $n:ident, $n32:ident, $core:path) => {
        shape_x_m!(@one $doc, $n, f64, $core);
        shape_x_m!(@one $doc, $n32, f32, $core);
    };
    (@one $doc:literal, $n:ident, $t:ty, $core:path) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(x: $t, m: Complex<$t>, out: *mut $t) -> i32 {
            null_check!(out => 2);
            // SAFETY: `out` is non-null; the caller guarantees it is writable.
            unsafe { finish(|| $core(x, m), out, &["x", "m", "out"]) }
        }
    };
}

/// Shape `m, float`: a complex index and a float in, a complex value out.
macro_rules! shape_m_float {
    ($doc:literal, $n:ident, $n32:ident, $core:path, $f:ident) => {
        shape_m_float!(@one $doc, $n, f64, $core, $f);
        shape_m_float!(@one $doc, $n32, f32, $core, $f);
    };
    (@one $doc:literal, $n:ident, $t:ty, $core:path, $f:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(m: Complex<$t>, $f: $t, out: *mut Complex<$t>) -> i32 {
            null_check!(out => 2);
            // SAFETY: `out` is non-null; the caller guarantees it is writable.
            unsafe { finish(|| $core(m, $f), out, &["m", stringify!($f), "out"]) }
        }
    };
}

/// Shape `coefficients`: `x`, `m` and two output buffers `a`, `b`; `out` gets `n_max`.
macro_rules! shape_coefficients {
    ($doc:literal, $n:ident, $n32:ident, $core:path) => {
        shape_coefficients!(@one $doc, $n, f64, $core);
        shape_coefficients!(@one $doc, $n32, f32, $core);
    };
    (@one $doc:literal, $n:ident, $t:ty, $core:path) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `a` and `b` must be null or valid for `a_len` and `b_len` writable elements, and
        /// `out` null or valid for one write. They are written only on code 0.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            x: $t,
            m: Complex<$t>,
            a: *mut Complex<$t>,
            a_len: usize,
            b: *mut Complex<$t>,
            b_len: usize,
            out: *mut usize,
        ) -> i32 {
            null_check!(a => 2, b => 4, out => 6);
            // SAFETY: `a` is non-null; the caller guarantees `a_len` writable elements.
            let a = unsafe { core::slice::from_raw_parts_mut(a, a_len) };
            // SAFETY: `b` is non-null; the caller guarantees `b_len` writable elements.
            let b = unsafe { core::slice::from_raw_parts_mut(b, b_len) };
            let names = ["x", "m", "a", "a_len", "b", "b_len", "out"];
            // SAFETY: `out` is non-null; the caller guarantees it is writable.
            unsafe { finish(|| $core(x, m, a, b), out, &names) }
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
shape_x!(
    "Length of the work buffer for size parameter `x`.",
    rm_mie_work_len,
    rm_mie_work_len_f32,
    ricemath_mie::coefficients::work_len,
    x
);
shape_coefficients!(
    "Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.",
    rm_mie_coefficients,
    rm_mie_coefficients_f32,
    ricemath_mie::coefficients::coefficients
);
shape_floats!("Size parameter from radius, wavelength and medium index.", rm_mie_size_parameter, rm_mie_size_parameter_f32, ricemath_mie::physical::size_parameter, radius, wavelength, n_medium; 3);
shape_m_float!(
    "Relative refractive index of a particle in a medium.",
    rm_mie_relative_index,
    rm_mie_relative_index_f32,
    ricemath_mie::physical::relative_index,
    n_medium
);
shape_floats!("Cross section from an efficiency and a radius.", rm_mie_cross_section, rm_mie_cross_section_f32, ricemath_mie::physical::cross_section, q, radius; 2);
shape_x_m!(
    "Rayleigh scattering efficiency.",
    rm_mie_rayleigh_q_sca,
    rm_mie_rayleigh_q_sca_f32,
    ricemath_mie::rayleigh::rayleigh_q_sca
);
shape_x_m!(
    "Rayleigh absorption efficiency.",
    rm_mie_rayleigh_q_abs,
    rm_mie_rayleigh_q_abs_f32,
    ricemath_mie::rayleigh::rayleigh_q_abs
);
shape_x_m!(
    "Rayleigh extinction efficiency.",
    rm_mie_rayleigh_q_ext,
    rm_mie_rayleigh_q_ext_f32,
    ricemath_mie::rayleigh::rayleigh_q_ext
);

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::{from_mut, null_mut};
    use ricemath_mie as core_mie;

    macro_rules! suite {
        ($m:ident, $t:ty, $tau:expr, $terms:ident, $wl:ident, $co:ident, $sp:ident, $ri:ident, $cs:ident, $qs:ident, $qa:ident, $qe:ident) => {
            mod $m {
                use super::*;
                type T = $t;
                fn c(re: T, im: T) -> Complex<T> {
                    Complex::new(re, im)
                }
                fn same(a: Complex<T>, b: Complex<T>) -> bool {
                    a.re.to_bits() == b.re.to_bits() && a.im.to_bits() == b.im.to_bits()
                }

                #[test]
                fn terms_and_work_len() {
                    for x in [1e-6, 2.0, 1e4] {
                        let (mut t, mut w) = (0_usize, 0_usize);
                        // SAFETY: both pointers come from live locals.
                        let (r1, r2) = unsafe { ($terms(x, &raw mut t), $wl(x, &raw mut w)) };
                        assert_eq!((r1, r2), (0, 0));
                        assert_eq!(t, core_mie::terms(x).unwrap());
                        assert_eq!(w, core_mie::work_len(x).unwrap());
                    }
                    let mut w = 0_usize;
                    // SAFETY: the pointer comes from a live local.
                    assert_eq!(unsafe { $wl(2.0, &raw mut w) }, 0);
                    assert_eq!(w, 30);
                }

                #[test]
                fn coefficients_match_core() {
                    for x in [0.5, 2.0, 100.0] {
                        for m in [c(1.5, 0.0), c(1.33, 0.01)] {
                            let n = core_mie::terms(x).unwrap();
                            let mark = c(7.0, 7.0);
                            let (mut a, mut b) = (vec![mark; n + 2], vec![mark; n + 2]);
                            let mut out = 0_usize;
                            // SAFETY: buffers have at least `n` elements; `out` is live.
                            let code = unsafe {
                                $co(x, m, a.as_mut_ptr(), n, b.as_mut_ptr(), n, &raw mut out)
                            };
                            assert_eq!((code, out), (0, n));
                            let (mut ea, mut eb) = (vec![mark; n], vec![mark; n]);
                            core_mie::coefficients(x, m, &mut ea, &mut eb).unwrap();
                            for k in 0..n {
                                assert!(same(a[k], ea[k]) && same(b[k], eb[k]));
                            }
                            assert!(same(a[n], mark) && same(b[n + 1], mark));
                        }
                    }
                }

                #[test]
                fn physical_and_rayleigh_match_core() {
                    let mut o: T = 0.0;
                    let mut oc = c(0.0, 0.0);
                    for (r, w, nm) in [(1.0, 2.0, 1.0), (0.3, 0.55, 1.33), (5.0, 0.4, 1.5)] {
                        // SAFETY: `o` is a live local.
                        assert_eq!(unsafe { $sp(r, w, nm, &raw mut o) }, 0);
                        assert_eq!(
                            o.to_bits(),
                            core_mie::physical::size_parameter(r, w, nm)
                                .unwrap()
                                .to_bits()
                        );
                    }
                    for (m, nm) in [(c(1.5, 0.1), 1.0), (c(1.2, 0.0), 1.33)] {
                        // SAFETY: `oc` is a live local.
                        assert_eq!(unsafe { $ri(m, nm, &raw mut oc) }, 0);
                        assert!(same(oc, core_mie::physical::relative_index(m, nm).unwrap()));
                    }
                    for (q, r) in [(2.0, 1.0), (0.5, 3.0), (1.0, 0.1)] {
                        // SAFETY: `o` is a live local.
                        assert_eq!(unsafe { $cs(q, r, &raw mut o) }, 0);
                        assert_eq!(
                            o.to_bits(),
                            core_mie::physical::cross_section(q, r).unwrap().to_bits()
                        );
                    }
                    for (x, m) in [
                        (0.01, c(1.5, 0.1)),
                        (0.1, c(1.33, 0.0)),
                        (0.05, c(2.0, 0.5)),
                    ] {
                        // SAFETY: `o` is a live local.
                        unsafe {
                            assert_eq!($qs(x, m, &raw mut o), 0);
                            assert_eq!(
                                o.to_bits(),
                                core_mie::rayleigh::rayleigh_q_sca(x, m).unwrap().to_bits()
                            );
                            assert_eq!($qa(x, m, &raw mut o), 0);
                            assert_eq!(
                                o.to_bits(),
                                core_mie::rayleigh::rayleigh_q_abs(x, m).unwrap().to_bits()
                            );
                            assert_eq!($qe(x, m, &raw mut o), 0);
                            assert_eq!(
                                o.to_bits(),
                                core_mie::rayleigh::rayleigh_q_ext(x, m).unwrap().to_bits()
                            );
                        }
                    }
                    // SAFETY: `o` is a live local.
                    assert_eq!(unsafe { $qs(0.01, c(1.0, 0.0), &raw mut o) }, 0);
                    assert_eq!(o.to_bits(), 0);
                    // SAFETY: `o` is a live local.
                    assert_eq!(unsafe { $sp(1.0, $tau, 1.0, &raw mut o) }, 0);
                    assert!((o - 1.0).abs() <= 4.0 * T::EPSILON);
                }

                #[test]
                fn codes() {
                    let mark: T = 9.0;
                    let mut o = mark;
                    let mut t = 5_usize;
                    let mut oc = c(0.0, 0.0);
                    // SAFETY: pointers are live locals or deliberately null.
                    unsafe {
                        assert_eq!($terms(0.0, &raw mut t), 257);
                        assert_eq!(t, 5);
                        assert_eq!($qs(1.0, c(-1.0, 0.0), &raw mut o), 513);
                        assert_eq!($ri(c(1.5, 0.0), 0.0, &raw mut oc), 513);
                        assert_eq!($cs(1.0, -1.0, &raw mut o), 513);
                        assert_eq!(o, mark);
                    }
                    let n = core_mie::terms(2.0).unwrap();
                    let mk = c(7.0, 7.0);
                    let (mut a, mut b) = (vec![mk; n], vec![mk; n]);
                    let mut out = 5_usize;
                    // SAFETY: lengths are within the buffers; `out` is live.
                    unsafe {
                        assert_eq!(
                            $co(
                                2.0,
                                c(1.5, 0.0),
                                a.as_mut_ptr(),
                                n - 1,
                                b.as_mut_ptr(),
                                n,
                                &raw mut out
                            ),
                            769
                        );
                        assert_eq!(
                            $co(
                                2.0,
                                c(1.5, 0.0),
                                a.as_mut_ptr(),
                                n,
                                b.as_mut_ptr(),
                                n - 1,
                                &raw mut out
                            ),
                            1281
                        );
                        assert_eq!(
                            $co(
                                2.0,
                                c(1.5, 0.0),
                                null_mut(),
                                0,
                                b.as_mut_ptr(),
                                n,
                                &raw mut out
                            ),
                            771
                        );
                        assert_eq!(
                            $co(
                                2.0,
                                c(1.5, 0.0),
                                a.as_mut_ptr(),
                                n,
                                b.as_mut_ptr(),
                                n,
                                null_mut()
                            ),
                            1795
                        );
                    }
                    assert_eq!(out, 5);
                    assert!(a.iter().chain(b.iter()).all(|v| same(*v, mk)));
                }
            }
        };
    }

    suite!(
        f64s,
        f64,
        core::f64::consts::TAU,
        rm_mie_terms,
        rm_mie_work_len,
        rm_mie_coefficients,
        rm_mie_size_parameter,
        rm_mie_relative_index,
        rm_mie_cross_section,
        rm_mie_rayleigh_q_sca,
        rm_mie_rayleigh_q_abs,
        rm_mie_rayleigh_q_ext
    );
    suite!(
        f32s,
        f32,
        core::f32::consts::TAU,
        rm_mie_terms_f32,
        rm_mie_work_len_f32,
        rm_mie_coefficients_f32,
        rm_mie_size_parameter_f32,
        rm_mie_relative_index_f32,
        rm_mie_cross_section_f32,
        rm_mie_rayleigh_q_sca_f32,
        rm_mie_rayleigh_q_abs_f32,
        rm_mie_rayleigh_q_ext_f32
    );

    #[test]
    fn error_code_rules() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["x"]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "x",
                    reason: "r"
                },
                &["x"]
            ),
            257
        );
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "q",
                    reason: "r"
                },
                &["x"]
            ),
            1
        );
    }

    #[test]
    fn names_and_version() {
        let name = |c: i32| rm_mie_error_kind_name(c);
        let names = [
            "ok",
            "invalid_input",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (i, n) in names.iter().enumerate() {
            let code = i32::try_from(i).unwrap();
            // SAFETY: the pointers are static C strings.
            assert_eq!(unsafe { CStr::from_ptr(name(code)) }.to_str().unwrap(), *n);
        }
        // SAFETY: the pointers are static C strings.
        unsafe {
            assert_eq!(
                CStr::from_ptr(name(1281)).to_str().unwrap(),
                "invalid_input"
            );
            assert_eq!(CStr::from_ptr(name(99)).to_str().unwrap(), "unknown");
            assert_eq!(
                CStr::from_ptr(rm_mie_version()).to_str().unwrap(),
                ricemath_mie::VERSION
            );
        }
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
        let _ = (null_mut::<u8>, from_mut::<u8>);
    }
}
