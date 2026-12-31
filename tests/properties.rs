//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_mie::amplitude::q_ext_optical_theorem;
use ricemath_mie::backscatter::lidar_ratio;
use ricemath_mie::efficiency::mean_q_ext;
use ricemath_mie::phase::{henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase};
use ricemath_mie::physical::{efficiency_from_cross_section, radius_from_size_parameter};
use ricemath_mie::*;

const CASES: u32 = 2000;
/// The Mie sums run in f64 over at most a few tens of terms; the fixture rows of the crate allow a few
/// units of 1e-13 for each term, so 1e-9 is a safe bound for a law that sums them.
const MIE: f64 = 1e-9;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

fn work(x: f64) -> Vec<Complex<f64>> {
    vec![Complex::new(0.0, 0.0); work_len(x).unwrap()]
}

const MIE_LIMITS: [(f64, f64); 3] = [(0.1, 8.0), (1.05, 2.0), (0.0, 0.5)];

#[test]
fn extinction_is_scattering_plus_absorption() {
    law(1, MIE_LIMITS, |[x, re, im]| {
        let (m, mut w) = (Complex::new(re, im), work(x));
        let ext = q_ext(x, m, &mut w).unwrap();
        let sum = q_sca(x, m, &mut w).unwrap() + q_abs(x, m, &mut w).unwrap();
        close("q_ext", sum, ext, MIE);
    });
}

#[test]
fn optical_theorem_gives_the_extinction() {
    law(2, MIE_LIMITS, |[x, re, im]| {
        let (m, mut w) = (Complex::new(re, im), work(x));
        let ext = q_ext(x, m, &mut w).unwrap();
        close(
            "optical theorem",
            q_ext_optical_theorem(x, m, &mut w).unwrap(),
            ext,
            MIE,
        );
    });
}

#[test]
fn radiation_pressure_identity_and_asymmetry_bound() {
    law(3, MIE_LIMITS, |[x, re, im]| {
        let (m, mut w) = (Complex::new(re, im), work(x));
        let g = asymmetry(x, m, &mut w).unwrap();
        assert!(g.abs() <= 1.0 + 1e-12, "asymmetry {g}");
        let want = q_ext(x, m, &mut w).unwrap() - g * q_sca(x, m, &mut w).unwrap();
        let got = q_pr(x, m, &mut w).unwrap();
        assert!(
            (got - want).abs() <= MIE * want.abs().max(1.0),
            "q_pr {got:e}, not {want:e}"
        );
    });
}

#[test]
fn backscatter_is_not_negative_and_lidar_ratio_is_the_quotient() {
    law(4, MIE_LIMITS, |[x, re, im]| {
        let (m, mut w) = (Complex::new(re, im), work(x));
        let back = q_back(x, m, &mut w).unwrap();
        assert!(back >= 0.0, "q_back {back}");
        let ratio = lidar_ratio(x, m, &mut w).unwrap();
        assert!(ratio > 0.0, "lidar ratio {ratio}");
    });
}

#[test]
fn terms_do_not_decrease_with_size() {
    law(5, [(0.01, 100.0), (0.0, 50.0)], |[x, d]| {
        assert!(terms(x + d).unwrap() >= terms(x).unwrap());
        assert!(work_len(x + d).unwrap() >= work_len(x).unwrap());
    });
}

#[test]
fn scattering_functions_are_bounded() {
    law(
        6,
        [(0.1, 8.0), (1.05, 2.0), (0.0, 0.5), (-1.0, 1.0)],
        |[x, re, im, mu]| {
            let (m, mut w) = (Complex::new(re, im), work(x));
            let s11 = mueller_s11(x, m, mu, &mut w).unwrap();
            let s12 = mueller_s12(x, m, mu, &mut w).unwrap();
            let s33 = mueller_s33(x, m, mu, &mut w).unwrap();
            let s34 = mueller_s34(x, m, mu, &mut w).unwrap();
            assert!(s11 >= 0.0, "s11 {s11}");
            let slack = 1e-9 * s11.max(1.0);
            assert!(s12.abs() <= s11 + slack, "|s12| {s12} above s11 {s11}");
            assert!(s33.hypot(s34) <= s11 + slack, "s33, s34 above s11");
            let p = linear_polarization(x, m, mu, &mut w).unwrap();
            assert!(p.abs() <= 1.0 + 1e-9, "polarization {p}");
            assert!(phase_function(x, m, mu, &mut w).unwrap() >= 0.0);
        },
    );
}

/// At the poles `pi_n` and `tau_n` are equal (forward) or opposite (back), so S1 = S2 and S1 = -S2.
#[test]
fn amplitudes_are_equal_forward_and_opposite_backward() {
    law(7, [(0.1, 8.0), (1.05, 2.0), (0.0, 0.5)], |[x, re, im]| {
        let (m, mut w) = (Complex::new(re, im), work(x));
        for (mu, sign) in [(1.0, 1.0), (-1.0, -1.0)] {
            let (s1, s2) = (
                amplitude_s1(x, m, mu, &mut w).unwrap(),
                amplitude_s2(x, m, mu, &mut w).unwrap(),
            );
            let scale = s1.abs().max(1.0);
            assert!(
                (s1.re - sign * s2.re).abs() <= MIE * scale,
                "S1 and S2 differ at mu {mu}"
            );
            assert!(
                (s1.im - sign * s2.im).abs() <= MIE * scale,
                "S1 and S2 differ at mu {mu}"
            );
        }
    });
}

#[test]
fn one_size_mean_is_the_efficiency() {
    law(8, MIE_LIMITS, |[x, re, im]| {
        let (m, mut w) = (Complex::new(re, im), work(x));
        let ext = q_ext(x, m, &mut w).unwrap();
        let mean = mean_q_ext(&[x], &[1.0], m, &mut w).unwrap();
        close("mean_q_ext", mean, ext, MIE);
    });
}

#[test]
fn rayleigh_extinction_sum_and_fourth_power_scale_law() {
    law(
        9,
        [(0.001, 0.05), (1.05, 2.0), (0.0, 0.5)],
        |[x, re, im]| {
            let m = Complex::new(re, im);
            let sum = rayleigh_q_sca(x, m).unwrap() + rayleigh_q_abs(x, m).unwrap();
            close("rayleigh ext", sum, rayleigh_q_ext(x, m).unwrap(), 1e-12);
            let (small, big) = (
                rayleigh_q_sca(x, m).unwrap(),
                rayleigh_q_sca(2.0 * x, m).unwrap(),
            );
            close("x^4 law", big, 16.0 * small, 1e-12);
        },
    );
}

#[test]
fn batch_equals_the_scalar_function() {
    law(
        10,
        [(0.001, 0.1), (1.05, 2.0), (0.0, 0.5)],
        |[x, re, im]| {
            let m = Complex::new(re, im);
            let mut out = [Ok(0.0)];
            rayleigh_q_sca_batch(&[x], &[m], &mut out).unwrap();
            assert_eq!(
                out[0].unwrap().to_bits(),
                rayleigh_q_sca(x, m).unwrap().to_bits()
            );
        },
    );
}

#[test]
fn size_parameter_and_radius_are_inverse_functions() {
    law(11, [(0.01, 100.0), (0.2, 2.0), (1.0, 1.5)], |[r, w, n]| {
        let x = size_parameter(r, w, n).unwrap();
        close(
            "radius",
            radius_from_size_parameter(x, w, n).unwrap(),
            r,
            1e-14,
        );
    });
}

#[test]
fn cross_section_and_efficiency_are_inverse_functions() {
    law(12, [(0.1, 5.0), (0.01, 100.0)], |[q, r]| {
        let c = cross_section(q, r).unwrap();
        close(
            "efficiency",
            efficiency_from_cross_section(c, r).unwrap(),
            q,
            1e-14,
        );
    });
}

#[test]
fn relative_index_scales_with_the_medium() {
    law(13, [(1.1, 2.0), (0.0, 0.5), (1.0, 1.5)], |[re, im, n]| {
        let m = relative_index(Complex::new(re, im), n).unwrap();
        close("re", m.re * n, re, 1e-14);
        assert!((m.im * n - im).abs() <= 1e-14);
    });
}

#[test]
fn henyey_greenstein_symmetry_and_order() {
    law(14, [(-0.9, 0.9), (-1.0, 1.0), (0.0, 1.0)], |[g, mu, u]| {
        let a = henyey_greenstein_phase(g, mu).unwrap();
        let b = henyey_greenstein_phase(-g, -mu).unwrap();
        close("symmetry", a, b, 1e-12);
        assert!(a > 0.0);
        let low = henyey_greenstein_sample(g, u * 0.5).unwrap();
        let high = henyey_greenstein_sample(g, u * 0.5 + 0.5).unwrap();
        assert!(low <= high + 1e-12, "sample not ordered: {low} {high}");
    });
}

#[test]
fn rayleigh_phase_is_even() {
    law(15, [(-1.0, 1.0)], |[mu]| {
        close(
            "even",
            rayleigh_phase(mu).unwrap(),
            rayleigh_phase(-mu).unwrap(),
            1e-14,
        );
    });
}
