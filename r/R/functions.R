# Generated wrappers: each calls the C library and signals a ricemath_mie_error on failure.

terms <- function(x) {
  .rm_finish(.Call(C_rmr_terms, as.double(x)))
}

work_len <- function(x) {
  .rm_finish(.Call(C_rmr_work_len, as.double(x)))
}

coefficients <- function(x, m) {
  .rm_finish(.Call(C_rmr_coefficients, as.double(x), as.complex(m)))
}

size_parameter <- function(radius, wavelength, n_medium) {
  if (is.object(radius) || is.object(wavelength) || is.object(n_medium)) return(.rm_unc("size_parameter", sys.function(), list(radius = radius, wavelength = wavelength, n_medium = n_medium)))
  .rm_finish(.Call(C_rmr_size_parameter, as.double(radius), as.double(wavelength), as.double(n_medium)))
}

relative_index <- function(m, n_medium) {
  if (is.object(m) || is.object(n_medium)) return(.rm_unc("relative_index", sys.function(), list(m = m, n_medium = n_medium)))
  .rm_finish(.Call(C_rmr_relative_index, as.complex(m), as.double(n_medium)))
}

cross_section <- function(q, radius) {
  if (is.object(q) || is.object(radius)) return(.rm_unc("cross_section", sys.function(), list(q = q, radius = radius)))
  .rm_finish(.Call(C_rmr_cross_section, as.double(q), as.double(radius)))
}

rayleigh_q_sca <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("rayleigh_q_sca", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_rayleigh_q_sca, as.double(x), as.complex(m)))
}

rayleigh_q_abs <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("rayleigh_q_abs", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_rayleigh_q_abs, as.double(x), as.complex(m)))
}

rayleigh_q_ext <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("rayleigh_q_ext", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_rayleigh_q_ext, as.double(x), as.complex(m)))
}

q_ext <- function(x, m) {
  .rm_finish(.Call(C_rmr_q_ext, as.double(x), as.complex(m)))
}

q_sca <- function(x, m) {
  .rm_finish(.Call(C_rmr_q_sca, as.double(x), as.complex(m)))
}

q_abs <- function(x, m) {
  .rm_finish(.Call(C_rmr_q_abs, as.double(x), as.complex(m)))
}

asymmetry <- function(x, m) {
  .rm_finish(.Call(C_rmr_asymmetry, as.double(x), as.complex(m)))
}

q_pr <- function(x, m) {
  .rm_finish(.Call(C_rmr_q_pr, as.double(x), as.complex(m)))
}

q_back <- function(x, m) {
  .rm_finish(.Call(C_rmr_q_back, as.double(x), as.complex(m)))
}

amplitude_s1 <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_amplitude_s1, as.double(x), as.complex(m), as.double(mu)))
}

amplitude_s2 <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_amplitude_s2, as.double(x), as.complex(m), as.double(mu)))
}

mueller_s11 <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_mueller_s11, as.double(x), as.complex(m), as.double(mu)))
}

mueller_s12 <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_mueller_s12, as.double(x), as.complex(m), as.double(mu)))
}

mueller_s33 <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_mueller_s33, as.double(x), as.complex(m), as.double(mu)))
}

mueller_s34 <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_mueller_s34, as.double(x), as.complex(m), as.double(mu)))
}

phase_function <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_phase_function, as.double(x), as.complex(m), as.double(mu)))
}

linear_polarization <- function(x, m, mu) {
  .rm_finish(.Call(C_rmr_linear_polarization, as.double(x), as.complex(m), as.double(mu)))
}

internal_coefficients <- function(x, m) {
  .rm_finish(.Call(C_rmr_internal_coefficients, as.double(x), as.complex(m)))
}

forward_amplitude <- function(x, m) {
  .rm_finish(.Call(C_rmr_forward_amplitude, as.double(x), as.complex(m)))
}

back_amplitude <- function(x, m) {
  .rm_finish(.Call(C_rmr_back_amplitude, as.double(x), as.complex(m)))
}

q_ext_optical_theorem <- function(x, m) {
  .rm_finish(.Call(C_rmr_q_ext_optical_theorem, as.double(x), as.complex(m)))
}

lidar_ratio <- function(x, m) {
  .rm_finish(.Call(C_rmr_lidar_ratio, as.double(x), as.complex(m)))
}

single_scattering_albedo <- function(x, m) {
  .rm_finish(.Call(C_rmr_single_scattering_albedo, as.double(x), as.complex(m)))
}

anomalous_diffraction_q_ext <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("anomalous_diffraction_q_ext", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_anomalous_diffraction_q_ext, as.double(x), as.complex(m)))
}

anomalous_diffraction_q_abs <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("anomalous_diffraction_q_abs", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_anomalous_diffraction_q_abs, as.double(x), as.complex(m)))
}

mean_q_ext <- function(xs, weights, m) {
  .rm_plain_only("mean_q_ext", xs = xs, weights = weights, m = m)
  .rm_finish(.Call(C_rmr_mean_q_ext, as.double(xs), as.double(weights), as.complex(m)))
}

mean_q_sca <- function(xs, weights, m) {
  .rm_plain_only("mean_q_sca", xs = xs, weights = weights, m = m)
  .rm_finish(.Call(C_rmr_mean_q_sca, as.double(xs), as.double(weights), as.complex(m)))
}

mean_q_abs <- function(xs, weights, m) {
  .rm_plain_only("mean_q_abs", xs = xs, weights = weights, m = m)
  .rm_finish(.Call(C_rmr_mean_q_abs, as.double(xs), as.double(weights), as.complex(m)))
}

henyey_greenstein_phase <- function(g, mu) {
  if (is.object(g) || is.object(mu)) return(.rm_unc("henyey_greenstein_phase", sys.function(), list(g = g, mu = mu)))
  .rm_finish(.Call(C_rmr_henyey_greenstein_phase, as.double(g), as.double(mu)))
}

henyey_greenstein_sample <- function(g, u) {
  if (is.object(g) || is.object(u)) return(.rm_unc("henyey_greenstein_sample", sys.function(), list(g = g, u = u)))
  .rm_finish(.Call(C_rmr_henyey_greenstein_sample, as.double(g), as.double(u)))
}

rayleigh_phase <- function(mu) {
  if (is.object(mu)) return(.rm_unc("rayleigh_phase", sys.function(), list(mu = mu)))
  .rm_finish(.Call(C_rmr_rayleigh_phase, as.double(mu)))
}

rayleigh_phase_sample <- function(u) {
  if (is.object(u)) return(.rm_unc("rayleigh_phase_sample", sys.function(), list(u = u)))
  .rm_finish(.Call(C_rmr_rayleigh_phase_sample, as.double(u)))
}

radius_from_size_parameter <- function(x, wavelength, n_medium) {
  if (is.object(x) || is.object(wavelength) || is.object(n_medium)) return(.rm_unc("radius_from_size_parameter", sys.function(), list(x = x, wavelength = wavelength, n_medium = n_medium)))
  .rm_finish(.Call(C_rmr_radius_from_size_parameter, as.double(x), as.double(wavelength), as.double(n_medium)))
}

wavelength_from_size_parameter <- function(x, radius, n_medium) {
  if (is.object(x) || is.object(radius) || is.object(n_medium)) return(.rm_unc("wavelength_from_size_parameter", sys.function(), list(x = x, radius = radius, n_medium = n_medium)))
  .rm_finish(.Call(C_rmr_wavelength_from_size_parameter, as.double(x), as.double(radius), as.double(n_medium)))
}

efficiency_from_cross_section <- function(c, radius) {
  if (is.object(c) || is.object(radius)) return(.rm_unc("efficiency_from_cross_section", sys.function(), list(c = c, radius = radius)))
  .rm_finish(.Call(C_rmr_efficiency_from_cross_section, as.double(c), as.double(radius)))
}

mass_extinction_coefficient <- function(q_ext, radius, density) {
  if (is.object(q_ext) || is.object(radius) || is.object(density)) return(.rm_unc("mass_extinction_coefficient", sys.function(), list(q_ext = q_ext, radius = radius, density = density)))
  .rm_finish(.Call(C_rmr_mass_extinction_coefficient, as.double(q_ext), as.double(radius), as.double(density)))
}

rayleigh_q_back <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("rayleigh_q_back", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_rayleigh_q_back, as.double(x), as.complex(m)))
}

rayleigh_q_ext_second_order <- function(x, m) {
  if (is.object(x) || is.object(m)) return(.rm_unc("rayleigh_q_ext_second_order", sys.function(), list(x = x, m = m)))
  .rm_finish(.Call(C_rmr_rayleigh_q_ext_second_order, as.double(x), as.complex(m)))
}
