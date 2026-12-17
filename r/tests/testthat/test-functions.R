m <- complex(real = 1.5, imaginary = 0.25)

test_that("the library version is a string", {
  expect_match(version(), "^[0-9]+\\.[0-9]+")
})

test_that("efficiencies agree with each other", {
  expect_equal(q_ext(1.5, m), q_sca(1.5, m) + q_abs(1.5, m), tolerance = 1e-12)
  expect_equal(q_ext(1.5, m), q_ext_optical_theorem(1.5, m), tolerance = 1e-9)
  expect_true(asymmetry(1.5, m) > -1 && asymmetry(1.5, m) < 1)
  expect_gt(single_scattering_albedo(1.5, m), 0)
  expect_true(is.finite(q_pr(1.5, m)) && is.finite(q_back(1.5, m)) && is.finite(lidar_ratio(1.5, m)))
})

test_that("amplitudes, Mueller terms and the phase function agree", {
  expect_equal(forward_amplitude(1.5, m), amplitude_s1(1.5, m, 1), tolerance = 1e-12)
  expect_equal(back_amplitude(1.5, m), amplitude_s1(1.5, m, -1), tolerance = 1e-12)
  s1 <- amplitude_s1(1.5, m, 0.3)
  s2 <- amplitude_s2(1.5, m, 0.3)
  expect_equal(mueller_s11(1.5, m, 0.3), 0.5 * (Mod(s1)^2 + Mod(s2)^2), tolerance = 1e-12)
  expect_true(is.finite(phase_function(1.5, m, 0.3)))
  expect_true(is.finite(linear_polarization(1.5, m, 0.3)))
  expect_true(is.finite(mueller_s12(1.5, m, 0.3)) && is.finite(mueller_s33(1.5, m, 0.3)) &&
                is.finite(mueller_s34(1.5, m, 0.3)))
})

test_that("coefficients come as two vectors of the same length", {
  n <- terms(1.5)
  co <- coefficients(1.5, m)
  expect_length(co[[1]], n)
  expect_length(co[[2]], n)
  expect_true(work_len(1.5) >= 1)
  expect_length(internal_coefficients(1.5, m)[[1]], n)
})

test_that("size distributions, Rayleigh and Henyey-Greenstein functions work", {
  expect_equal(mean_q_ext(c(1, 2), c(1, 0), m), q_ext(1, m), tolerance = 1e-12)
  expect_true(is.finite(mean_q_sca(c(1, 2), c(1, 1), m)) && is.finite(mean_q_abs(c(1, 2), c(1, 1), m)))
  expect_equal(rayleigh_q_ext(0.01, m), rayleigh_q_sca(0.01, m) + rayleigh_q_abs(0.01, m), tolerance = 1e-9)
  expect_true(is.finite(rayleigh_q_back(0.01, m)) && is.finite(rayleigh_q_ext_second_order(0.01, m)))
  expect_true(is.finite(anomalous_diffraction_q_ext(1.5, m)) && is.finite(anomalous_diffraction_q_abs(1.5, m)))
  expect_equal(henyey_greenstein_phase(0, 0.2), rayleigh_phase(0.2) * 0 + 1 / (4 * pi), tolerance = 1e-12)
  expect_true(is.finite(henyey_greenstein_sample(0.5, 0.3)) && is.finite(rayleigh_phase_sample(0.3)))
})

test_that("unit conversions agree with each other", {
  x <- size_parameter(0.5, 1.0, 1.0)
  expect_equal(x, 2 * pi * 0.5, tolerance = 1e-12)
  expect_equal(radius_from_size_parameter(x, 1.0, 1.0), 0.5, tolerance = 1e-12)
  expect_equal(wavelength_from_size_parameter(x, 0.5, 1.0), 1.0, tolerance = 1e-12)
  expect_equal(relative_index(complex(real = 1.5, imaginary = 0), 1.5), complex(real = 1, imaginary = 0))
  expect_equal(efficiency_from_cross_section(cross_section(2, 3), 3), 2, tolerance = 1e-12)
  expect_true(is.finite(mass_extinction_coefficient(2, 1, 1000)))
})

test_that("input the C library rejects gives an R error and the session goes on", {
  err <- tryCatch(q_ext(-1, m), error = function(e) e)
  expect_s3_class(err, "ricemath_mie_error")
  expect_equal(err$kind, "invalid_input")
  expect_true(err$status %% 256 == 1)
  expect_error(amplitude_s1(1.5, m, 2), class = "ricemath_mie_error")
  expect_error(coefficients(NaN, m), class = "ricemath_mie_error")
  expect_error(q_ext("a", m), class = "ricemath_mie_error")
  expect_error(q_ext(1.5, 1.5), class = "ricemath_mie_error")
  expect_error(q_ext(numeric(0), m), class = "ricemath_mie_error")
  expect_error(terms(1e9), class = "ricemath_mie_error")
  expect_error(mean_q_ext(c(1, 2), c(1), m), class = "ricemath_mie_error")
  expect_equal(q_ext(1.5, m), q_sca(1.5, m) + q_abs(1.5, m), tolerance = 1e-12)
})
