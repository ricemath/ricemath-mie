//! Fixture replay and property checks for inverse physical helpers.

use ricemath_mie::physical::{
    efficiency_from_cross_section, mass_extinction_coefficient, radius_from_size_parameter,
    wavelength_from_size_parameter,
};
use ricemath_mie::{Error, Float};

fn replay<T: Float>(input: &str, function: &str) {
    for (line_no, line) in input.lines().enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let row: Vec<_> = line.split('\t').collect();
        if row[0] != function {
            continue;
        }
        let val = |i: usize| {
            if row[i] == "nan" {
                T::NAN
            } else if row[i] == "inf" {
                T::from_f64(f64::INFINITY)
            } else {
                T::from_f64(row[i].parse().unwrap())
            }
        };
        let got = match function {
            "radius_from_size_parameter" => radius_from_size_parameter(val(1), val(2), val(3)),
            "wavelength_from_size_parameter" => {
                wavelength_from_size_parameter(val(1), val(2), val(3))
            }
            "efficiency_from_cross_section" => efficiency_from_cross_section(val(1), val(2)),
            _ => mass_extinction_coefficient(val(1), val(2), val(3)),
        };
        if row[4] == "NoValue" {
            assert!(
                matches!(got, Err(Error::NoValue { .. })),
                "row {}: expected NoValue, got {got:?}",
                line_no + 1
            );
        } else if row[4] != "-" {
            let name = match got {
                Err(Error::InvalidInput { name, .. }) => name,
                other => panic!("row {}: expected error, got {other:?}", line_no + 1),
            };
            assert_eq!(name, row[4]);
        } else {
            let y = got.unwrap().to_f64();
            let o: f64 = row[5].parse().unwrap();
            let scale: f64 = row[6].parse().unwrap();
            let eps = if size_of::<T>() == 4 {
                f64::from(f32::EPSILON)
            } else {
                f64::EPSILON
            };
            let k: f64 = row[7].parse().unwrap();
            assert!(
                (y - o).abs() <= k * eps * scale,
                "row {}: {y} vs {o}",
                line_no + 1
            );
        }
    }
}

#[test]
fn replay_f64() {
    replay::<f64>(
        include_str!("data/physical_more.tsv"),
        "radius_from_size_parameter",
    );
    replay::<f64>(
        include_str!("data/physical_more.tsv"),
        "wavelength_from_size_parameter",
    );
    replay::<f64>(
        include_str!("data/physical_more.tsv"),
        "efficiency_from_cross_section",
    );
    replay::<f64>(
        include_str!("data/physical_more.tsv"),
        "mass_extinction_coefficient",
    );
}
#[test]
fn replay_f32() {
    replay::<f32>(
        include_str!("data/physical_more_f32.tsv"),
        "radius_from_size_parameter",
    );
    replay::<f32>(
        include_str!("data/physical_more_f32.tsv"),
        "wavelength_from_size_parameter",
    );
    replay::<f32>(
        include_str!("data/physical_more_f32.tsv"),
        "efficiency_from_cross_section",
    );
    replay::<f32>(
        include_str!("data/physical_more_f32.tsv"),
        "mass_extinction_coefficient",
    );
}
#[test]
fn route_p_round_trips_and_mass_scaling() {
    for r in [0.25_f64, 0.5, 1.0, 4.0] {
        let w = 0.7;
        let n = 1.33;
        let x = ricemath_mie::physical::size_parameter(r, w, n).unwrap();
        assert!((radius_from_size_parameter(x, w, n).unwrap() - r).abs() <= 4.0 * f64::EPSILON * r);
        assert!(
            (wavelength_from_size_parameter(x, r, n).unwrap() - w).abs() <= 4.0 * f64::EPSILON * w
        );
        let c = ricemath_mie::physical::cross_section(2.0, r).unwrap();
        assert!((efficiency_from_cross_section(c, r).unwrap() - 2.0).abs() <= 4.0 * f64::EPSILON);
        let m1 = mass_extinction_coefficient(2.0, r, 1000.0).unwrap();
        let m2 = mass_extinction_coefficient(2.0, 2.0 * r, 1000.0).unwrap();
        assert!((m1 - 2.0 * m2).abs() <= 4.0 * f64::EPSILON * m1);
    }
}
