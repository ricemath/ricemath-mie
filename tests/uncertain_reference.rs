//! Replays `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py` in
//! mpmath at 50 digits) against the gradients of the `_propagate` forms. Tolerance: relative 1e-9.
use ricemath_mie::efficiency::*;
use ricemath_mie::phase::*;
use ricemath_mie::physical::*;
use ricemath_mie::rayleigh::*;

fn gradient(name: &str, v: &[f64]) -> Vec<f64> {
    let z3 = [0.0; 3];
    let z2 = [0.0; 2];
    match name {
        "size_parameter" => size_parameter_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .gradient
            .to_vec(),
        "relative_index_re" => relative_index_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .0
            .gradient
            .to_vec(),
        "relative_index_im" => relative_index_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .1
            .gradient
            .to_vec(),
        "rayleigh_phase" => rayleigh_phase_propagate([v[0]], [0.0], None)
            .unwrap()
            .gradient
            .to_vec(),
        "henyey_greenstein_phase" => henyey_greenstein_phase_propagate([v[0], v[1]], z2, None)
            .unwrap()
            .gradient
            .to_vec(),
        "henyey_greenstein_sample" => henyey_greenstein_sample_propagate([v[0], v[1]], z2, None)
            .unwrap()
            .gradient
            .to_vec(),
        "rayleigh_phase_sample" => rayleigh_phase_sample_propagate([v[0]], [0.0], None)
            .unwrap()
            .gradient
            .to_vec(),
        "anomalous_diffraction_q_ext" => {
            anomalous_diffraction_q_ext_propagate([v[0], v[1], v[2]], z3, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        "anomalous_diffraction_q_abs" => {
            anomalous_diffraction_q_abs_propagate([v[0], v[1], v[2]], z3, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        _ => gradient_part2(name, v),
    }
}

/// The `physical` helpers and the `rayleigh` efficiencies (part 2 of the uncertain forms).
fn gradient_part2(name: &str, v: &[f64]) -> Vec<f64> {
    let z3 = [0.0; 3];
    let z2 = [0.0; 2];
    match name {
        "cross_section" => cross_section_propagate([v[0], v[1]], z2, None)
            .unwrap()
            .gradient
            .to_vec(),
        "radius_from_size_parameter" => {
            radius_from_size_parameter_propagate([v[0], v[1], v[2]], z3, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        "wavelength_from_size_parameter" => {
            wavelength_from_size_parameter_propagate([v[0], v[1], v[2]], z3, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        "efficiency_from_cross_section" => {
            efficiency_from_cross_section_propagate([v[0], v[1]], z2, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        "mass_extinction_coefficient" => {
            mass_extinction_coefficient_propagate([v[0], v[1], v[2]], z3, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        "rayleigh_q_sca" => rayleigh_q_sca_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .gradient
            .to_vec(),
        "rayleigh_q_abs" => rayleigh_q_abs_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .gradient
            .to_vec(),
        "rayleigh_q_ext" => rayleigh_q_ext_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .gradient
            .to_vec(),
        "rayleigh_q_back" => rayleigh_q_back_propagate([v[0], v[1], v[2]], z3, None)
            .unwrap()
            .gradient
            .to_vec(),
        "rayleigh_q_ext_second_order" => {
            rayleigh_q_ext_second_order_propagate([v[0], v[1], v[2]], z3, None)
                .unwrap()
                .gradient
                .to_vec()
        }
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn derivatives_match_the_mpmath_reference() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let v: Vec<f64> = f[1].split(';').map(|s| s.parse().unwrap()).collect();
        let i: usize = f[2].parse().unwrap();
        let want: f64 = f[3].parse().unwrap();
        let got = gradient(f[0], &v)[i];
        let tol = 1e-9 * want.abs().max(1e-12);
        assert!((got - want).abs() <= tol, "{line}: got {got}");
        n += 1;
    }
    assert!(n > 40);
}
