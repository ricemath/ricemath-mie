//! The shared measured-value type of `ricemath-core` is the type of this library.

use num_core::Fraction;
use num_core::measured::{Measured, UncertainError as CoreError};
use ricemath_mie::uncertain::{Measured as LocalMeasured, UncertainError};

#[test]
fn a_shared_measured_goes_into_a_u_function_with_no_conversion() {
    // Given a ricemath_core Measured, when it goes into a _u function, then it builds as is.
    let m: Measured<f64> = Measured::new(1.5, 0.01).unwrap();
    let local: LocalMeasured<f64> = m;
    assert_eq!(local.value(), 1.5);
    let x = ricemath_mie::phase::rayleigh_phase_u(Measured::new(0.5, 0.01).unwrap());
    assert!(x.is_ok());
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    // Given a Fraction, when Measured::from_fraction runs, then the standard deviation is 0.
    let third = Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    assert_eq!(m.value(), 1.0 / 3.0);
}

#[test]
fn the_shared_error_keeps_the_text_of_this_library() {
    // Given Measured::new(1.0, -1.0), when `?` changes the error, then its text is as before.
    fn make() -> Result<(), UncertainError> {
        Measured::new(1.0_f64, -1.0)?;
        Ok(())
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    let _ = CoreError::BadStdDev { input: "" };
}
