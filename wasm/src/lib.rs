//! Plain C ABI for WebAssembly: one instance per thread, with module-allocated lists.
//! A panic is a trap. Argument and result slots always contain f64 values, including f32 calls.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_mie::{self as mie, Complex, Float};
use ricemath_mie_capi::{RmMieErrorDetail, fault_of};

/// Numbered functions, in fixture PLAN order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 44] = [
    c"amplitude_s1", c"amplitude_s2", c"asymmetry", c"coefficients",
    c"cross_section", c"linear_polarization", c"mueller_s11", c"mueller_s12",
    c"mueller_s33", c"mueller_s34", c"phase_function", c"q_abs",
    c"q_back", c"q_ext", c"q_pr", c"q_sca",
    c"rayleigh_q_abs", c"rayleigh_q_ext", c"rayleigh_q_sca", c"relative_index",
    c"size_parameter", c"terms", c"work_len", c"internal_coefficients",
    c"forward_amplitude", c"back_amplitude", c"q_ext_optical_theorem", c"lidar_ratio", c"single_scattering_albedo", c"mean_q_ext", c"mean_q_sca", c"mean_q_abs", c"anomalous_diffraction_q_ext", c"anomalous_diffraction_q_abs",
    c"rayleigh_q_back", c"rayleigh_q_ext_second_order", c"henyey_greenstein_phase", c"henyey_greenstein_sample", c"rayleigh_phase", c"rayleigh_phase_sample",
    c"radius_from_size_parameter", c"wavelength_from_size_parameter", c"efficiency_from_cross_section", c"mass_extinction_coefficient",
];
/// Unknown function number or wrong argument count.
pub const RM_MIE_WASM_BAD_CALL: i32 = 100;
/// Call validation or a core function's C-compatible detail.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call shape.
    BadCall(&'static str),
    /// Error from a core function.
    Core(Box<RmMieErrorDetail>),
}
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
fn count(value: usize) -> Result<f64, &'static str> {
    u32::try_from(value)
        .map(f64::from)
        .map_err(|_| "count exceeds u32")
}
fn pair<T: Float>(v: Complex<T>) -> [f64; 2] {
    [v.re.to_f64(), v.im.to_f64()]
}

/// Calls a numbered core function; replaces `out` with its flattened result.
/// # Errors
/// Returns `BadCall` for unknown numbers or wrong counts, or the core's C error detail.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    macro_rules! scalar { ($e:expr, $names:expr) => { out.push($e.map_err(|e| Fault::Core(Box::new(fault_of(&e, $names).detail())))?.to_f64()) }; }
    macro_rules! complex { ($e:expr, $names:expr) => { out.extend(pair($e.map_err(|e| Fault::Core(Box::new(fault_of(&e, $names).detail())))?)) }; }
    macro_rules! series {
        ($f:path, $x:expr, $r:expr, $i:expr, $emit:ident $(, $mu:expr)?) => {{
            let x = T::from_f64(*$x);
            let m = Complex::new(T::from_f64(*$r), T::from_f64(*$i));
            let mut work = vec![Complex::default(); mie::coefficients::work_len(x).unwrap_or(0)];
            $emit!($f(x, m, $(T::from_f64(*$mu),)? &mut work), &["x", "m", $( { let _ = $mu; "mu" },)? "work", "work_len", "out"]);
        }};
    }
    if function >= 34 { return call_more::<T>(function, args, out); }
    match (function, args) {
        (0, [x,r,i,mu]) => series!(mie::amplitude::amplitude_s1, x,r,i,complex,mu),
        (1, [x,r,i,mu]) => series!(mie::amplitude::amplitude_s2, x,r,i,complex,mu),
        (2, [x,r,i]) => series!(mie::asymmetry::asymmetry, x,r,i,scalar),
        (3, [x,r,i]) => {
            let x = T::from_f64(*x);
            let n = mie::coefficients::terms(x).unwrap_or(0);
            let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
            let n = mie::coefficients::coefficients(x, Complex::new(T::from_f64(*r), T::from_f64(*i)), &mut a, &mut b)
                .map_err(|e| Fault::Core(Box::new(fault_of(&e, &["x", "m", "a", "a_len", "b", "b_len", "out"]).detail())))?;
            out.push(count(n).map_err(Fault::BadCall)?);
            out.extend(a.into_iter().chain(b).flat_map(pair));
        }
        (4, [q,r]) => scalar!(mie::physical::cross_section(T::from_f64(*q), T::from_f64(*r)), &["q", "radius", "out"]),
        (5, [x,r,i,mu]) => series!(mie::phase::linear_polarization, x,r,i,scalar,mu),
        (6, [x,r,i,mu]) => series!(mie::mueller::mueller_s11, x,r,i,scalar,mu),
        (7, [x,r,i,mu]) => series!(mie::mueller::mueller_s12, x,r,i,scalar,mu),
        (8, [x,r,i,mu]) => series!(mie::mueller::mueller_s33, x,r,i,scalar,mu),
        (9, [x,r,i,mu]) => series!(mie::mueller::mueller_s34, x,r,i,scalar,mu),
        (10, [x,r,i,mu]) => series!(mie::phase::phase_function, x,r,i,scalar,mu),
        (11, [x,r,i]) => series!(mie::efficiency::q_abs, x,r,i,scalar),
        (12, [x,r,i]) => series!(mie::backscatter::q_back, x,r,i,scalar),
        (13, [x,r,i]) => series!(mie::efficiency::q_ext, x,r,i,scalar),
        (14, [x,r,i]) => series!(mie::asymmetry::q_pr, x,r,i,scalar),
        (15, [x,r,i]) => series!(mie::efficiency::q_sca, x,r,i,scalar),
        (16..=18, [x,r,i]) => {
            let f = match function { 16 => mie::rayleigh::rayleigh_q_abs, 17 => mie::rayleigh::rayleigh_q_ext, _ => mie::rayleigh::rayleigh_q_sca };
            scalar!(f(T::from_f64(*x), Complex::new(T::from_f64(*r), T::from_f64(*i))), &["x", "m", "out"]);
        }
        (19, [r,i,n]) => complex!(mie::physical::relative_index(Complex::new(T::from_f64(*r), T::from_f64(*i)), T::from_f64(*n)), &["m", "n_medium", "out"]),
        (20, [r,w,n]) => scalar!(mie::physical::size_parameter(T::from_f64(*r), T::from_f64(*w), T::from_f64(*n)), &["radius", "wavelength", "n_medium", "out"]),
        (21|22, [x]) => {
            let f = if function == 21 { mie::coefficients::terms } else { mie::coefficients::work_len };
            out.push(count(f(T::from_f64(*x)).map_err(|e| Fault::Core(Box::new(fault_of(&e, &["x", "out"]).detail())))?).map_err(Fault::BadCall)?);
        }
        (23, [x,r,i]) => {
            let x = T::from_f64(*x);
            let n = mie::coefficients::terms(x).unwrap_or(0);
            let (mut c, mut d) = (vec![Complex::default(); n], vec![Complex::default(); n]);
            let n = mie::coefficients::internal_coefficients(x, Complex::new(T::from_f64(*r), T::from_f64(*i)), &mut c, &mut d)
                .map_err(|e| Fault::Core(Box::new(fault_of(&e, &["x", "m", "c", "c_len", "d", "d_len", "out"]).detail())))?;
            out.push(count(n).map_err(Fault::BadCall)?);
            out.extend(c.into_iter().chain(d).flat_map(pair));
        }
        (24, [x,r,i]) => series!(mie::amplitude::forward_amplitude, x,r,i,complex),
        (25, [x,r,i]) => series!(mie::amplitude::back_amplitude, x,r,i,complex),
        (26, [x,r,i]) => series!(mie::amplitude::q_ext_optical_theorem, x,r,i,scalar),
        (27, [x,r,i]) => series!(mie::backscatter::lidar_ratio, x,r,i,scalar),
        (28, [x,r,i]) => series!(mie::efficiency::single_scattering_albedo, x,r,i,scalar),
        (32, [x,r,i]) => scalar!(mie::efficiency::anomalous_diffraction_q_ext(T::from_f64(*x), Complex::new(T::from_f64(*r), T::from_f64(*i))), &["x", "m", "out"]),
        (33, [x,r,i]) => scalar!(mie::efficiency::anomalous_diffraction_q_abs(T::from_f64(*x), Complex::new(T::from_f64(*r), T::from_f64(*i))), &["x", "m", "out"]),
        (29..=31, [r,i,n,rest @ ..]) => {
            let len = (0..=rest.len()).find(|len| count(*len).ok() == Some(*n))
                .ok_or(Fault::BadCall("expected integer node count within arguments"))?;
            let (xs, weights) = rest.split_at(len);
            let xs: Vec<T> = xs.iter().map(|v| T::from_f64(*v)).collect();
            let weights: Vec<T> = weights.iter().map(|v| T::from_f64(*v)).collect();
            let max_x = xs.iter().copied().fold(T::ZERO, Float::max);
            let mut work = vec![Complex::default(); mie::coefficients::work_len(max_x).unwrap_or(0)];
            let f = match function { 29 => mie::efficiency::mean_q_ext, 30 => mie::efficiency::mean_q_sca, _ => mie::efficiency::mean_q_abs };
            scalar!(f(&xs, &weights, Complex::new(T::from_f64(*r), T::from_f64(*i)), &mut work), &["xs", "weights", "m", "work", "out"]);
        }
        _ => return Err(Fault::BadCall("wrong argument count")),
    }
    Ok(())
}
/// Numbered functions 34 and above: Rayleigh extras, sampling and physical conversions.
/// # Errors
/// Returns `BadCall` for unknown numbers or wrong counts, or the core's C error detail.
#[rustfmt::skip]
fn call_more<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    macro_rules! scalar { ($e:expr, $names:expr) => { out.push($e.map_err(|e| Fault::Core(Box::new(fault_of(&e, $names).detail())))?.to_f64()) }; }
    match (function, args) {
        (34|35, [x,r,i]) => {
            let f = if function == 34 { mie::rayleigh::rayleigh_q_back } else { mie::rayleigh::rayleigh_q_ext_second_order };
            scalar!(f(T::from_f64(*x), Complex::new(T::from_f64(*r), T::from_f64(*i))), &["x", "m", "out"]);
        }
        (36, [g,mu]) => scalar!(mie::phase::henyey_greenstein_phase(T::from_f64(*g), T::from_f64(*mu)), &["g", "mu", "out"]),
        (37, [g,u]) => scalar!(mie::phase::henyey_greenstein_sample(T::from_f64(*g), T::from_f64(*u)), &["g", "u", "out"]),
        (38, [mu]) => scalar!(mie::phase::rayleigh_phase(T::from_f64(*mu)), &["mu", "out"]),
        (39, [u]) => scalar!(mie::phase::rayleigh_phase_sample(T::from_f64(*u)), &["u", "out"]),
        (40, [x,w,n]) => scalar!(mie::physical::radius_from_size_parameter(T::from_f64(*x), T::from_f64(*w), T::from_f64(*n)), &["x", "wavelength", "n_medium", "out"]),
        (41, [x,r,n]) => scalar!(mie::physical::wavelength_from_size_parameter(T::from_f64(*x), T::from_f64(*r), T::from_f64(*n)), &["x", "radius", "n_medium", "out"]),
        (42, [c,r]) => scalar!(mie::physical::efficiency_from_cross_section(T::from_f64(*c), T::from_f64(*r)), &["c", "radius", "out"]),
        (43, [q,r,d]) => scalar!(mie::physical::mass_extinction_coefficient(T::from_f64(*q), T::from_f64(*r), T::from_f64(*d)), &["q_ext", "radius", "density", "out"]),
        (34..=43, _) => return Err(Fault::BadCall("wrong argument count")),
        _ => return Err(Fault::BadCall("unknown function number")),
    }
    Ok(())
}
#[derive(Debug)]
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmMieErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: EMPTY_DETAIL }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State { args, out, detail } = &mut *s;
        *detail = match call::<T>(function, args, out) {
            Ok(()) => EMPTY_DETAIL,
            Err(Fault::Core(d)) => *d,
            Err(Fault::BadCall(text)) => {
                let mut d = EMPTY_DETAIL;
                d.code = RM_MIE_WASM_BAD_CALL;
                for (slot, byte) in d.reason.iter_mut().take(127).zip(text.bytes()) {
                    *slot = c_char::from_ne_bytes([byte]);
                }
                d
            }
        };
        if detail.code != 0 {
            out.clear();
        }
        detail.code
    })
}
fn address<T>(ptr: *const T) -> u32 {
    // Wasm32 addresses fit exactly; native tests never dereference these ABI addresses.
    u32::try_from(ptr as usize).unwrap_or(0)
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_MIE_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else if code & 255 == 6 {
        c"bad_std_dev".as_ptr()
    } else if code & 255 == 7 {
        c"bad_correlation".as_ptr()
    } else if code & 255 == 8 {
        c"unavailable".as_ptr()
    } else {
        ricemath_mie_capi::rm_mie_error_kind_name(code)
    }
}
/// Allocates and zeroes `count` f64 argument slots; returns their address.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_args(count: u32) -> u32 {
    address(args_ptr(count))
}
/// Calls a numbered function using f64 arithmetic.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Calls a numbered function using f32 arithmetic and f64 input/output slots.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result slots, valid until the next call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_result_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().out.as_ptr()))
}
/// Number of f64 result slots.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0))
}
/// Address of the last call's 208-byte error detail.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_detail_ptr() -> u32 {
    STATE.with(|s| address(&raw const s.borrow().detail))
}
/// Number of numbered functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_function_count() -> u32 {
    44
}
/// Address of a terminated function name, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_function_name(function: u32) -> u32 {
    FUNCTION_NAMES
        .get(function as usize)
        .map_or(0, |name| address(name.as_ptr()))
}
/// Address of a terminated error-kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_kind_name(code: i32) -> u32 {
    address(kind_name(code))
}
/// Signature shared by the `_propagate` exports of the C library.
type PropagateFn = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmMieErrorDetail,
) -> i32;
/// Uncertain calls: name, input count, output count, C export. Complex inputs are split into real and imaginary parts.
#[rustfmt::skip]
const PROPAGATE: [(&CStr, usize, usize, PropagateFn); 18] = {
    use ricemath_mie_capi as c;
    [
        (c"anomalous_diffraction_q_abs", 3, 1, c::rm_mie_anomalous_diffraction_q_abs_propagate),
        (c"anomalous_diffraction_q_ext", 3, 1, c::rm_mie_anomalous_diffraction_q_ext_propagate),
        (c"cross_section", 2, 1, c::rm_mie_cross_section_propagate),
        (c"efficiency_from_cross_section", 2, 1, c::rm_mie_efficiency_from_cross_section_propagate),
        (c"henyey_greenstein_phase", 2, 1, c::rm_mie_henyey_greenstein_phase_propagate),
        (c"henyey_greenstein_sample", 2, 1, c::rm_mie_henyey_greenstein_sample_propagate),
        (c"mass_extinction_coefficient", 3, 1, c::rm_mie_mass_extinction_coefficient_propagate),
        (c"radius_from_size_parameter", 3, 1, c::rm_mie_radius_from_size_parameter_propagate),
        (c"rayleigh_phase", 1, 1, c::rm_mie_rayleigh_phase_propagate),
        (c"rayleigh_phase_sample", 1, 1, c::rm_mie_rayleigh_phase_sample_propagate),
        (c"rayleigh_q_abs", 3, 1, c::rm_mie_rayleigh_q_abs_propagate),
        (c"rayleigh_q_back", 3, 1, c::rm_mie_rayleigh_q_back_propagate),
        (c"rayleigh_q_ext", 3, 1, c::rm_mie_rayleigh_q_ext_propagate),
        (c"rayleigh_q_ext_second_order", 3, 1, c::rm_mie_rayleigh_q_ext_second_order_propagate),
        (c"rayleigh_q_sca", 3, 1, c::rm_mie_rayleigh_q_sca_propagate),
        (c"relative_index", 3, 2, c::rm_mie_relative_index_propagate),
        (c"size_parameter", 3, 1, c::rm_mie_size_parameter_propagate),
        (c"wavelength_from_size_parameter", 3, 1, c::rm_mie_wavelength_from_size_parameter_propagate),
    ]
};
fn bad_call(detail: &mut RmMieErrorDetail, text: &str) -> i32 {
    *detail = EMPTY_DETAIL;
    detail.code = RM_MIE_WASM_BAD_CALL;
    for (slot, byte) in detail.reason.iter_mut().take(127).zip(text.bytes()) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    detail.code
}
/// Runs an uncertain call with f64 arithmetic.
///
/// `args` holds the values, the standard deviations and optionally the row-major correlation matrix.
/// `out` is replaced by the values, standard deviations, notes and row-major gradients (one row per output).
/// Returns the status code and fills `detail`.
pub fn propagate(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    detail: &mut RmMieErrorDetail,
) -> i32 {
    out.clear();
    *detail = EMPTY_DETAIL;
    let Some(&(_, n, rows, f)) = PROPAGATE.get(function as usize) else {
        return bad_call(detail, "unknown function number");
    };
    let corr = if args.len() == 2 * n {
        core::ptr::null()
    } else if args.len() == 2 * n + n * n {
        args.get(2 * n..).map_or(core::ptr::null(), <[f64]>::as_ptr)
    } else {
        return bad_call(detail, "wrong argument count");
    };
    let (mut v, mut s, mut g) = (vec![0.0; rows], vec![0.0; rows], vec![0.0; rows * n]);
    let mut notes = vec![0_i32; rows];
    // SAFETY: the input slices hold n values, n deviations and n*n correlations; the outputs hold one slot per output row and one row of n per output.
    let code = unsafe {
        f(
            args.as_ptr(),
            args.get(n..).map_or(core::ptr::null(), <[f64]>::as_ptr),
            corr,
            v.as_mut_ptr(),
            s.as_mut_ptr(),
            notes.as_mut_ptr(),
            g.as_mut_ptr(),
            detail,
        )
    };
    if code == 0 {
        out.extend(v);
        out.extend(s);
        out.extend(notes.into_iter().map(f64::from));
        out.extend(g);
    }
    code
}
/// Calls an uncertain function by number; results as in [`propagate`].
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_propagate(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State { args, out, detail } = &mut *s;
        propagate(function, args, out, detail)
    })
}
/// Number of uncertain functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_propagate_count() -> u32 {
    18
}
/// Address of a terminated uncertain function name, or zero.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_propagate_name(function: u32) -> u32 {
    PROPAGATE
        .get(function as usize)
        .map_or(0, |e| address(e.0.as_ptr()))
}
/// Input count of an uncertain function, or zero.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_propagate_inputs(function: u32) -> u32 {
    PROPAGATE
        .get(function as usize)
        .map_or(0, |e| u32::try_from(e.1).unwrap_or(0))
}
/// Output count of an uncertain function, or zero.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_propagate_outputs(function: u32) -> u32 {
    PROPAGATE
        .get(function as usize)
        .map_or(0, |e| u32::try_from(e.2).unwrap_or(0))
}
/// Address of the terminated core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_mie_wasm_version() -> u32 {
    address(ricemath_mie_capi::rm_mie_version())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn check<T: Float>() -> Result<(), Box<dyn core::error::Error>> {
        let (x, m, mu) = (T::from_f64(2.0), Complex::new(T::from_f64(1.5), T::from_f64(0.01)), T::from_f64(0.25));
        let mut work = vec![Complex::default(); mie::work_len(x)?];
        let mut expected: Vec<Vec<f64>> = Vec::new();
        macro_rules! scalar { ($e:expr) => { expected.push(vec![$e?.to_f64()]) }; }
        macro_rules! complex { ($e:expr) => { { let v = $e?; expected.push(vec![v.re.to_f64(), v.im.to_f64()]); } }; }
        complex!(mie::amplitude_s1(x, m, mu, &mut work));
        complex!(mie::amplitude_s2(x, m, mu, &mut work));
        scalar!(mie::asymmetry(x, m, &mut work));
        let n = mie::terms(x)?;
        let (mut a, mut b) = (vec![Complex::default(); n], vec![Complex::default(); n]);
        assert_eq!(mie::coefficients(x, m, &mut a, &mut b), Ok(n));
        let mut co = vec![f64::from(u32::try_from(n)?)];
        for v in a.iter().chain(&b) { co.extend([v.re.to_f64(), v.im.to_f64()]); }
        expected.push(co);
        scalar!(mie::cross_section(T::from_f64(3.9), T::from_f64(0.5)));
        scalar!(mie::linear_polarization(x, m, mu, &mut work));
        scalar!(mie::mueller_s11(x, m, mu, &mut work));
        scalar!(mie::mueller_s12(x, m, mu, &mut work));
        scalar!(mie::mueller_s33(x, m, mu, &mut work));
        scalar!(mie::mueller_s34(x, m, mu, &mut work));
        scalar!(mie::phase_function(x, m, mu, &mut work));
        scalar!(mie::q_abs(x, m, &mut work));
        scalar!(mie::q_back(x, m, &mut work));
        scalar!(mie::q_ext(x, m, &mut work));
        scalar!(mie::q_pr(x, m, &mut work));
        scalar!(mie::q_sca(x, m, &mut work));
        scalar!(mie::rayleigh_q_abs(x, m));
        scalar!(mie::rayleigh_q_ext(x, m));
        scalar!(mie::rayleigh_q_sca(x, m));
        complex!(mie::relative_index(Complex::new(T::from_f64(1.33), T::ZERO), T::from_f64(1.33)));
        scalar!(mie::size_parameter(T::from_f64(0.5), T::from_f64(0.55), T::ONE));
        expected.push(vec![f64::from(u32::try_from(mie::terms(x)?)?)]);
        expected.push(vec![f64::from(u32::try_from(mie::work_len(x)?)?)]);
        let (mut c, mut d) = (vec![Complex::default(); n], vec![Complex::default(); n]);
        assert_eq!(mie::coefficients::internal_coefficients(x, m, &mut c, &mut d), Ok(n));
        let mut internal = vec![f64::from(u32::try_from(n)?)];
        internal.extend(c.into_iter().chain(d).flat_map(pair));
        expected.push(internal);
        for (id, want) in (0..24).zip(expected) {
            let args: &[f64] = match id { 4 => &[3.9, 0.5], 19 => &[1.33, 0.0, 1.33], 20 => &[0.5, 0.55, 1.0], 21|22 => &[2.0], 0|1|5..=10 => &[2.0, 1.5, 0.01, 0.25], _ => &[2.0, 1.5, 0.01] };
            let mut got = vec![99.0];
            assert!(call::<T>(id, args, &mut got).is_ok(), "{id}");
            assert_eq!(got.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "{id}");
            STATE.with(|s| s.borrow_mut().args = args.to_vec());
            assert_eq!(run::<T>(id), 0);
            STATE.with(|s| { let s = s.borrow(); assert_eq!(s.detail, EMPTY_DETAIL); assert_eq!(s.out, got); });
        }
        Ok(())
    }
    #[test]
    fn all_functions_both_types() -> Result<(), Box<dyn core::error::Error>> { check::<f64>()?; check::<f32>() }
    #[test]
    fn propagate_matches_plain() {
        let mut d = EMPTY_DETAIL;
        let mut out = Vec::new();
        assert_eq!(propagate(14, &[2.0, 1.5, 0.01, 0.0, 0.0, 0.0], &mut out, &mut d), 0);
        let plain = mie::rayleigh::rayleigh_q_sca(2.0_f64, Complex::new(1.5, 0.01)).unwrap_or(f64::NAN);
        assert_eq!(out[0].to_bits(), plain.to_bits());
        assert_eq!(out[1], 0.0);
        assert_eq!(propagate(14, &[2.0, 1.5, 0.01, 0.0, -1.0, 0.0], &mut out, &mut d) & 255, 6);
        assert_eq!(propagate(99, &[], &mut out, &mut d), RM_MIE_WASM_BAD_CALL);
        assert_eq!(propagate(14, &[1.0], &mut out, &mut d), RM_MIE_WASM_BAD_CALL);
    }
    #[test]
    fn fault_stays_compact() {
        assert!(size_of::<Fault>() <= 32);
    }
    #[test]
    fn failures_and_reset() {
        let mut detail = EMPTY_DETAIL;
        let (mut work, mut out) = ([Complex::default(); 1], 0.0);
        // SAFETY: work, out and detail are valid, writable and disjoint locals.
        assert_eq!(unsafe { ricemath_mie_capi::rm_mie_q_ext(2e4, Complex::new(1.5, 0.01), work.as_mut_ptr(), work.len(), &raw mut out, &raw mut detail) }, 257);
        for (id, args, code) in [(13, vec![2e4, 1.5, 0.01], 257), (0, vec![2.0, 1.5, 0.01, 1.5], 769), (3, vec![2e4, 1.5, 0.01], 257), (23, vec![], 100), (13, vec![2.0, 1.5, 0.01, 0.25], 100), (21, vec![], 100)] {
            STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.out.push(9.0); });
            assert_eq!(run::<f64>(id), code);
            STATE.with(|s| { let s = s.borrow(); assert_eq!(s.out, Vec::<f64>::new()); assert_eq!(s.detail.code, code); if code == 257 { assert_eq!(s.detail, detail); } else if code == 100 {
                let fault = call::<f64>(id, &s.args, &mut Vec::new());
                assert!(matches!(fault, Err(Fault::BadCall(_))));
                if let Err(Fault::BadCall(reason)) = fault {
                let text: Vec<_> = s.detail.reason.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect();
                assert_eq!(text, reason.as_bytes()); }
            } });
        }
        let p = args_ptr(3);
        STATE.with(|s| { let s = s.borrow(); assert_eq!(p, s.args.as_ptr().cast_mut()); assert_eq!(s.args, vec![0.0; 3]); });
    }
    #[test]
    fn names_and_version() {
        let source = include_str!("../../tests/fixtures.rs");
        let plan: Vec<_> = source.lines().skip_while(|l| !l.starts_with("const PLAN:")).skip(1).take_while(|l| !l.starts_with("];")).map(|l| l.trim().trim_end_matches(',').trim_matches('"')).collect();
        assert_eq!(FUNCTION_NAMES[..23].iter().map(|n| n.to_bytes()).collect::<Vec<_>>(), plan.iter().map(|n| n.as_bytes()).collect::<Vec<_>>());
        // SAFETY: kind_name returns a static, terminated string; compare its text, not its address.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        assert_eq!(rm_mie_wasm_function_count(), 44);
        assert_eq!(rm_mie_wasm_function_name(44), 0);
        // SAFETY: both C API pointers refer to static, terminated strings.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        // SAFETY: the C version pointer refers to a static, terminated string.
        assert_eq!(unsafe { CStr::from_ptr(ricemath_mie_capi::rm_mie_version()) }.to_bytes(), mie::VERSION.as_bytes());
    }
}
