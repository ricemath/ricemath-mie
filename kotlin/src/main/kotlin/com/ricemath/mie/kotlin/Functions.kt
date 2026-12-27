// DO NOT EDIT: written by tools/gen_kotlin.py from the Java classes.
// Run `python3 tools/gen_kotlin.py` to write this file again.

package com.ricemath.mie.kotlin

import com.ricemath.mie.Mie

/**
 * Get the native library version.
 *
 * Calls the C function `rm_mie_version`.
 * @return version string
 */
fun version(): String =
    Mie.version()

/**
 * Decode a C error code, for interoperability with existing C callers.
 *
 * Calls the C function `rm_mie_error_kind`.
 * @param code encoded C error
 * @return the error kind
 */
fun errorKind(code: Int): com.ricemath.mie.MieException.Kind =
    Mie.errorKind(code)

/**
 * Get the native name for a C error kind.
 *
 * Calls the C function `rm_mie_error_kind_name`.
 * @param code encoded C error
 * @return native kind name
 */
fun errorKindName(code: Int): String =
    Mie.errorKindName(code)

/**
 * Number of terms of the series for size parameter x.
 *
 * Calls the C function `rm_mie_terms`.
 * @param x input x
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun terms(x: Double): Long =
    Mie.terms(x)

/**
 * Number of terms of the series for size parameter x.
 *
 * Calls the C function `rm_mie_terms_f32`.
 * @param x input x
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun terms(x: Float): Long =
    Mie.terms(x)

/**
 * Length of the work buffer for size parameter x.
 *
 * Calls the C function `rm_mie_work_len`.
 * @param x input x
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun workLen(x: Double): Long =
    Mie.workLen(x)

/**
 * Length of the work buffer for size parameter x.
 *
 * Calls the C function `rm_mie_work_len_f32`.
 * @param x input x
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun workLen(x: Float): Long =
    Mie.workLen(x)

/**
 * Mie coefficients a_n, b_n; out gets n_max.
 *
 * Calls the C function `rm_mie_coefficients`.
 * @param x input x
 * @param m input m
 * @param a interleaved real/imaginary output pairs
 * @param b interleaved real/imaginary output pairs
 * @return number of coefficients written
 * @throws MieException if the native calculation rejects the inputs
 */
fun coefficients(x: Double, m: Complex, a: DoubleArray, b: DoubleArray): Long =
    Mie.coefficients(x, m, a, b)

/**
 * Mie coefficients a_n, b_n; out gets n_max.
 *
 * Calls the C function `rm_mie_coefficients_f32`.
 * @param x input x
 * @param m input m
 * @param a interleaved real/imaginary output pairs
 * @param b interleaved real/imaginary output pairs
 * @return number of coefficients written
 * @throws MieException if the native calculation rejects the inputs
 */
fun coefficients(x: Float, m: ComplexF32, a: FloatArray, b: FloatArray): Long =
    Mie.coefficients(x, m, a, b)

/**
 * Size parameter from radius, wavelength and medium index.
 *
 * Calls the C function `rm_mie_size_parameter`.
 * @param radius input radius
 * @param wavelength input wavelength
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun sizeParameter(radius: Double, wavelength: Double, nMedium: Double = 1.0): Double =
    Mie.sizeParameter(radius, wavelength, nMedium)

/**
 * Size parameter from radius, wavelength and medium index.
 *
 * Calls the C function `rm_mie_size_parameter_f32`.
 * @param radius input radius
 * @param wavelength input wavelength
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun sizeParameter(radius: Float, wavelength: Float, nMedium: Float = 1.0f): Float =
    Mie.sizeParameter(radius, wavelength, nMedium)

/**
 * Relative refractive index of a particle in a medium.
 *
 * Calls the C function `rm_mie_relative_index`.
 * @param m input m
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun relativeIndex(m: Complex, nMedium: Double = 1.0): Complex =
    Mie.relativeIndex(m, nMedium)

/**
 * Relative refractive index of a particle in a medium.
 *
 * Calls the C function `rm_mie_relative_index_f32`.
 * @param m input m
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun relativeIndex(m: ComplexF32, nMedium: Float = 1.0f): ComplexF32 =
    Mie.relativeIndex(m, nMedium)

/**
 * Cross section from an efficiency and a radius.
 *
 * Calls the C function `rm_mie_cross_section`.
 * @param q input q
 * @param radius input radius
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun crossSection(q: Double, radius: Double): Double =
    Mie.crossSection(q, radius)

/**
 * Cross section from an efficiency and a radius.
 *
 * Calls the C function `rm_mie_cross_section_f32`.
 * @param q input q
 * @param radius input radius
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun crossSection(q: Float, radius: Float): Float =
    Mie.crossSection(q, radius)

/**
 * Rayleigh scattering efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_sca`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQSca(x: Double, m: Complex): Double =
    Mie.rayleighQSca(x, m)

/**
 * Rayleigh scattering efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_sca_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQSca(x: Float, m: ComplexF32): Float =
    Mie.rayleighQSca(x, m)

/**
 * Rayleigh absorption efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_abs`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQAbs(x: Double, m: Complex): Double =
    Mie.rayleighQAbs(x, m)

/**
 * Rayleigh absorption efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_abs_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQAbs(x: Float, m: ComplexF32): Float =
    Mie.rayleighQAbs(x, m)

/**
 * Rayleigh extinction efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExt(x: Double, m: Complex): Double =
    Mie.rayleighQExt(x, m)

/**
 * Rayleigh extinction efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExt(x: Float, m: ComplexF32): Float =
    Mie.rayleighQExt(x, m)

/**
 * Extinction efficiency.
 *
 * Calls the C function `rm_mie_q_ext`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qExt(x: Double, m: Complex): Double =
    Mie.qExt(x, m)

/**
 * Extinction efficiency.
 *
 * Calls the C function `rm_mie_q_ext_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qExt(x: Float, m: ComplexF32): Float =
    Mie.qExt(x, m)

/**
 * Scattering efficiency.
 *
 * Calls the C function `rm_mie_q_sca`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qSca(x: Double, m: Complex): Double =
    Mie.qSca(x, m)

/**
 * Scattering efficiency.
 *
 * Calls the C function `rm_mie_q_sca_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qSca(x: Float, m: ComplexF32): Float =
    Mie.qSca(x, m)

/**
 * Absorption efficiency.
 *
 * Calls the C function `rm_mie_q_abs`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qAbs(x: Double, m: Complex): Double =
    Mie.qAbs(x, m)

/**
 * Absorption efficiency.
 *
 * Calls the C function `rm_mie_q_abs_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qAbs(x: Float, m: ComplexF32): Float =
    Mie.qAbs(x, m)

/**
 * Mean scattering cosine.
 *
 * Calls the C function `rm_mie_asymmetry`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun asymmetry(x: Double, m: Complex): Double =
    Mie.asymmetry(x, m)

/**
 * Mean scattering cosine.
 *
 * Calls the C function `rm_mie_asymmetry_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun asymmetry(x: Float, m: ComplexF32): Float =
    Mie.asymmetry(x, m)

/**
 * Radiation pressure efficiency.
 *
 * Calls the C function `rm_mie_q_pr`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qPr(x: Double, m: Complex): Double =
    Mie.qPr(x, m)

/**
 * Radiation pressure efficiency.
 *
 * Calls the C function `rm_mie_q_pr_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qPr(x: Float, m: ComplexF32): Float =
    Mie.qPr(x, m)

/**
 * Backscattering efficiency.
 *
 * Calls the C function `rm_mie_q_back`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qBack(x: Double, m: Complex): Double =
    Mie.qBack(x, m)

/**
 * Backscattering efficiency.
 *
 * Calls the C function `rm_mie_q_back_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qBack(x: Float, m: ComplexF32): Float =
    Mie.qBack(x, m)

/**
 * Perpendicular complex scattering amplitude at cosine mu.
 *
 * Calls the C function `rm_mie_amplitude_s1`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun amplitudeS1(x: Double, m: Complex, mu: Double): Complex =
    Mie.amplitudeS1(x, m, mu)

/**
 * Perpendicular complex scattering amplitude at cosine mu.
 *
 * Calls the C function `rm_mie_amplitude_s1_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun amplitudeS1(x: Float, m: ComplexF32, mu: Float): ComplexF32 =
    Mie.amplitudeS1(x, m, mu)

/**
 * Parallel complex scattering amplitude at cosine mu.
 *
 * Calls the C function `rm_mie_amplitude_s2`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun amplitudeS2(x: Double, m: Complex, mu: Double): Complex =
    Mie.amplitudeS2(x, m, mu)

/**
 * Parallel complex scattering amplitude at cosine mu.
 *
 * Calls the C function `rm_mie_amplitude_s2_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun amplitudeS2(x: Float, m: ComplexF32, mu: Float): ComplexF32 =
    Mie.amplitudeS2(x, m, mu)

/**
 * Mueller intensity element S11 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s11`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS11(x: Double, m: Complex, mu: Double): Double =
    Mie.muellerS11(x, m, mu)

/**
 * Mueller intensity element S11 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s11_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS11(x: Float, m: ComplexF32, mu: Float): Float =
    Mie.muellerS11(x, m, mu)

/**
 * Mueller element S12 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s12`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS12(x: Double, m: Complex, mu: Double): Double =
    Mie.muellerS12(x, m, mu)

/**
 * Mueller element S12 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s12_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS12(x: Float, m: ComplexF32, mu: Float): Float =
    Mie.muellerS12(x, m, mu)

/**
 * Mueller element S33 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s33`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS33(x: Double, m: Complex, mu: Double): Double =
    Mie.muellerS33(x, m, mu)

/**
 * Mueller element S33 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s33_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS33(x: Float, m: ComplexF32, mu: Float): Float =
    Mie.muellerS33(x, m, mu)

/**
 * Mueller element S34 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s34`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS34(x: Double, m: Complex, mu: Double): Double =
    Mie.muellerS34(x, m, mu)

/**
 * Mueller element S34 at cosine mu.
 *
 * Calls the C function `rm_mie_mueller_s34_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun muellerS34(x: Float, m: ComplexF32, mu: Float): Float =
    Mie.muellerS34(x, m, mu)

/**
 * Phase function at cosine mu, with integral 1 over the sphere.
 *
 * Calls the C function `rm_mie_phase_function`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun phaseFunction(x: Double, m: Complex, mu: Double): Double =
    Mie.phaseFunction(x, m, mu)

/**
 * Phase function at cosine mu, with integral 1 over the sphere.
 *
 * Calls the C function `rm_mie_phase_function_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun phaseFunction(x: Float, m: ComplexF32, mu: Float): Float =
    Mie.phaseFunction(x, m, mu)

/**
 * Degree of linear polarization, positive perpendicular to the scattering plane.
 *
 * Calls the C function `rm_mie_linear_polarization`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun linearPolarization(x: Double, m: Complex, mu: Double): Double =
    Mie.linearPolarization(x, m, mu)

/**
 * Degree of linear polarization, positive perpendicular to the scattering plane.
 *
 * Calls the C function `rm_mie_linear_polarization_f32`.
 * @param x input x
 * @param m input m
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun linearPolarization(x: Float, m: ComplexF32, mu: Float): Float =
    Mie.linearPolarization(x, m, mu)

/**
 * Internal field coefficients c_n, d_n; out gets n_max.
 *
 * Calls the C function `rm_mie_internal_coefficients`.
 * @param x input x
 * @param m input m
 * @param a interleaved real/imaginary output pairs
 * @param b interleaved real/imaginary output pairs
 * @return number of coefficients written
 * @throws MieException if the native calculation rejects the inputs
 */
fun internalCoefficients(x: Double, m: Complex, a: DoubleArray, b: DoubleArray): Long =
    Mie.internalCoefficients(x, m, a, b)

/**
 * Internal field coefficients c_n, d_n; out gets n_max.
 *
 * Calls the C function `rm_mie_internal_coefficients_f32`.
 * @param x input x
 * @param m input m
 * @param a interleaved real/imaginary output pairs
 * @param b interleaved real/imaginary output pairs
 * @return number of coefficients written
 * @throws MieException if the native calculation rejects the inputs
 */
fun internalCoefficients(x: Float, m: ComplexF32, a: FloatArray, b: FloatArray): Long =
    Mie.internalCoefficients(x, m, a, b)

/**
 * Forward complex scattering amplitude.
 *
 * Calls the C function `rm_mie_forward_amplitude`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun forwardAmplitude(x: Double, m: Complex): Complex =
    Mie.forwardAmplitude(x, m)

/**
 * Forward complex scattering amplitude.
 *
 * Calls the C function `rm_mie_forward_amplitude_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun forwardAmplitude(x: Float, m: ComplexF32): ComplexF32 =
    Mie.forwardAmplitude(x, m)

/**
 * Backward complex scattering amplitude.
 *
 * Calls the C function `rm_mie_back_amplitude`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun backAmplitude(x: Double, m: Complex): Complex =
    Mie.backAmplitude(x, m)

/**
 * Backward complex scattering amplitude.
 *
 * Calls the C function `rm_mie_back_amplitude_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun backAmplitude(x: Float, m: ComplexF32): ComplexF32 =
    Mie.backAmplitude(x, m)

/**
 * Extinction efficiency from the optical theorem.
 *
 * Calls the C function `rm_mie_q_ext_optical_theorem`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qExtOpticalTheorem(x: Double, m: Complex): Double =
    Mie.qExtOpticalTheorem(x, m)

/**
 * Extinction efficiency from the optical theorem.
 *
 * Calls the C function `rm_mie_q_ext_optical_theorem_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun qExtOpticalTheorem(x: Float, m: ComplexF32): Float =
    Mie.qExtOpticalTheorem(x, m)

/**
 * Lidar ratio, extinction over backscatter.
 *
 * Calls the C function `rm_mie_lidar_ratio`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun lidarRatio(x: Double, m: Complex): Double =
    Mie.lidarRatio(x, m)

/**
 * Lidar ratio, extinction over backscatter.
 *
 * Calls the C function `rm_mie_lidar_ratio_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun lidarRatio(x: Float, m: ComplexF32): Float =
    Mie.lidarRatio(x, m)

/**
 * Single scattering albedo.
 *
 * Calls the C function `rm_mie_single_scattering_albedo`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun singleScatteringAlbedo(x: Double, m: Complex): Double =
    Mie.singleScatteringAlbedo(x, m)

/**
 * Single scattering albedo.
 *
 * Calls the C function `rm_mie_single_scattering_albedo_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun singleScatteringAlbedo(x: Float, m: ComplexF32): Float =
    Mie.singleScatteringAlbedo(x, m)

/**
 * Extinction efficiency in the anomalous diffraction approximation.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_ext`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQExt(x: Double, m: Complex): Double =
    Mie.anomalousDiffractionQExt(x, m)

/**
 * Extinction efficiency in the anomalous diffraction approximation.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_ext_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQExt(x: Float, m: ComplexF32): Float =
    Mie.anomalousDiffractionQExt(x, m)

/**
 * Absorption efficiency in the anomalous diffraction approximation.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_abs`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQAbs(x: Double, m: Complex): Double =
    Mie.anomalousDiffractionQAbs(x, m)

/**
 * Absorption efficiency in the anomalous diffraction approximation.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_abs_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQAbs(x: Float, m: ComplexF32): Float =
    Mie.anomalousDiffractionQAbs(x, m)

/**
 * Weighted mean extinction efficiency over the sizes xs.
 *
 * Calls the C function `rm_mie_mean_q_ext`.
 * @param xs input xs
 * @param weights input weights
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun meanQExt(xs: DoubleArray, weights: DoubleArray, m: Complex): Double =
    Mie.meanQExt(xs, weights, m)

/**
 * Weighted mean extinction efficiency over the sizes xs.
 *
 * Calls the C function `rm_mie_mean_q_ext_f32`.
 * @param xs input xs
 * @param weights input weights
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun meanQExt(xs: FloatArray, weights: FloatArray, m: ComplexF32): Float =
    Mie.meanQExt(xs, weights, m)

/**
 * Weighted mean scattering efficiency over the sizes xs.
 *
 * Calls the C function `rm_mie_mean_q_sca`.
 * @param xs input xs
 * @param weights input weights
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun meanQSca(xs: DoubleArray, weights: DoubleArray, m: Complex): Double =
    Mie.meanQSca(xs, weights, m)

/**
 * Weighted mean scattering efficiency over the sizes xs.
 *
 * Calls the C function `rm_mie_mean_q_sca_f32`.
 * @param xs input xs
 * @param weights input weights
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun meanQSca(xs: FloatArray, weights: FloatArray, m: ComplexF32): Float =
    Mie.meanQSca(xs, weights, m)

/**
 * Weighted mean absorption efficiency over the sizes xs.
 *
 * Calls the C function `rm_mie_mean_q_abs`.
 * @param xs input xs
 * @param weights input weights
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun meanQAbs(xs: DoubleArray, weights: DoubleArray, m: Complex): Double =
    Mie.meanQAbs(xs, weights, m)

/**
 * Weighted mean absorption efficiency over the sizes xs.
 *
 * Calls the C function `rm_mie_mean_q_abs_f32`.
 * @param xs input xs
 * @param weights input weights
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun meanQAbs(xs: FloatArray, weights: FloatArray, m: ComplexF32): Float =
    Mie.meanQAbs(xs, weights, m)

/**
 * Henyey-Greenstein phase function at cosine mu for asymmetry g.
 *
 * Calls the C function `rm_mie_henyey_greenstein_phase`.
 * @param g input g
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinPhase(g: Double, mu: Double): Double =
    Mie.henyeyGreensteinPhase(g, mu)

/**
 * Henyey-Greenstein phase function at cosine mu for asymmetry g.
 *
 * Calls the C function `rm_mie_henyey_greenstein_phase_f32`.
 * @param g input g
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinPhase(g: Float, mu: Float): Float =
    Mie.henyeyGreensteinPhase(g, mu)

/**
 * Henyey-Greenstein scattering cosine sampled from u for asymmetry g.
 *
 * Calls the C function `rm_mie_henyey_greenstein_sample`.
 * @param g input g
 * @param u input u
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinSample(g: Double, u: Double): Double =
    Mie.henyeyGreensteinSample(g, u)

/**
 * Henyey-Greenstein scattering cosine sampled from u for asymmetry g.
 *
 * Calls the C function `rm_mie_henyey_greenstein_sample_f32`.
 * @param g input g
 * @param u input u
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinSample(g: Float, u: Float): Float =
    Mie.henyeyGreensteinSample(g, u)

/**
 * Rayleigh phase function at cosine mu.
 *
 * Calls the C function `rm_mie_rayleigh_phase`.
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhase(mu: Double): Double =
    Mie.rayleighPhase(mu)

/**
 * Rayleigh phase function at cosine mu.
 *
 * Calls the C function `rm_mie_rayleigh_phase_f32`.
 * @param mu input mu
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhase(mu: Float): Float =
    Mie.rayleighPhase(mu)

/**
 * Rayleigh scattering cosine sampled from u.
 *
 * Calls the C function `rm_mie_rayleigh_phase_sample`.
 * @param u input u
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhaseSample(u: Double): Double =
    Mie.rayleighPhaseSample(u)

/**
 * Rayleigh scattering cosine sampled from u.
 *
 * Calls the C function `rm_mie_rayleigh_phase_sample_f32`.
 * @param u input u
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhaseSample(u: Float): Float =
    Mie.rayleighPhaseSample(u)

/**
 * Radius from size parameter, wavelength and medium index.
 *
 * Calls the C function `rm_mie_radius_from_size_parameter`.
 * @param x input x
 * @param wavelength input wavelength
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun radiusFromSizeParameter(x: Double, wavelength: Double, nMedium: Double = 1.0): Double =
    Mie.radiusFromSizeParameter(x, wavelength, nMedium)

/**
 * Radius from size parameter, wavelength and medium index.
 *
 * Calls the C function `rm_mie_radius_from_size_parameter_f32`.
 * @param x input x
 * @param wavelength input wavelength
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun radiusFromSizeParameter(x: Float, wavelength: Float, nMedium: Float = 1.0f): Float =
    Mie.radiusFromSizeParameter(x, wavelength, nMedium)

/**
 * Wavelength from size parameter, radius and medium index.
 *
 * Calls the C function `rm_mie_wavelength_from_size_parameter`.
 * @param x input x
 * @param radius input radius
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun wavelengthFromSizeParameter(x: Double, radius: Double, nMedium: Double = 1.0): Double =
    Mie.wavelengthFromSizeParameter(x, radius, nMedium)

/**
 * Wavelength from size parameter, radius and medium index.
 *
 * Calls the C function `rm_mie_wavelength_from_size_parameter_f32`.
 * @param x input x
 * @param radius input radius
 * @param nMedium input nMedium
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun wavelengthFromSizeParameter(x: Float, radius: Float, nMedium: Float = 1.0f): Float =
    Mie.wavelengthFromSizeParameter(x, radius, nMedium)

/**
 * Efficiency from a cross section and a radius.
 *
 * Calls the C function `rm_mie_efficiency_from_cross_section`.
 * @param c input c
 * @param radius input radius
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun efficiencyFromCrossSection(c: Double, radius: Double): Double =
    Mie.efficiencyFromCrossSection(c, radius)

/**
 * Efficiency from a cross section and a radius.
 *
 * Calls the C function `rm_mie_efficiency_from_cross_section_f32`.
 * @param c input c
 * @param radius input radius
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun efficiencyFromCrossSection(c: Float, radius: Float): Float =
    Mie.efficiencyFromCrossSection(c, radius)

/**
 * Mass extinction coefficient from efficiency, radius and density.
 *
 * Calls the C function `rm_mie_mass_extinction_coefficient`.
 * @param qExt input qExt
 * @param radius input radius
 * @param density input density
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun massExtinctionCoefficient(qExt: Double, radius: Double, density: Double): Double =
    Mie.massExtinctionCoefficient(qExt, radius, density)

/**
 * Mass extinction coefficient from efficiency, radius and density.
 *
 * Calls the C function `rm_mie_mass_extinction_coefficient_f32`.
 * @param qExt input qExt
 * @param radius input radius
 * @param density input density
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun massExtinctionCoefficient(qExt: Float, radius: Float, density: Float): Float =
    Mie.massExtinctionCoefficient(qExt, radius, density)

/**
 * Rayleigh backscattering efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_back`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQBack(x: Double, m: Complex): Double =
    Mie.rayleighQBack(x, m)

/**
 * Rayleigh backscattering efficiency.
 *
 * Calls the C function `rm_mie_rayleigh_q_back_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQBack(x: Float, m: ComplexF32): Float =
    Mie.rayleighQBack(x, m)

/**
 * Rayleigh extinction efficiency with the second-order term.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_second_order`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExtSecondOrder(x: Double, m: Complex): Double =
    Mie.rayleighQExtSecondOrder(x, m)

/**
 * Rayleigh extinction efficiency with the second-order term.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_second_order_f32`.
 * @param x input x
 * @param m input m
 * @return the calculated value
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExtSecondOrder(x: Float, m: ComplexF32): Float =
    Mie.rayleighQExtSecondOrder(x, m)

/**
 * Size parameter with uncertainty.
 *
 * Calls the C function `rm_mie_size_parameter_propagate`.
 * @param radius measured radius
 * @param wavelength measured wavelength
 * @param nMedium measured medium index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun sizeParameter(radius: Measured, wavelength: Measured, nMedium: Measured = exact(1.0)): MeasuredResult =
    Mie.sizeParameter(radius, wavelength, nMedium)

/**
 * Size parameter from arrays: inputs radius, wavelength, n_medium.
 *
 * Calls the C function `rm_mie_size_parameter_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun sizeParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.sizeParameterPropagate(values, stdDevs, correlation)

/**
 * Relative index with uncertainty; the two results are the real and imaginary parts.
 *
 * Calls the C function .
 * @param m measured particle index
 * @param nMedium measured medium index
 * @return the real and the imaginary result
 * @throws MieException if the native calculation rejects the inputs or every output is unavailable
 */
fun relativeIndex(m: MeasuredComplex, nMedium: Measured = exact(1.0)): Array<MeasuredResult> =
    Mie.relativeIndex(m, nMedium)

/**
 * Relative index from arrays: inputs m_re, m_im, n_medium; two results (real, imaginary).
 *
 * Calls the C function `rm_mie_relative_index_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the real and the imaginary result
 * @throws MieException if the native calculation rejects the inputs or every output is unavailable
 */
fun relativeIndexPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): Array<MeasuredResult> =
    Mie.relativeIndexPropagate(values, stdDevs, correlation)

/**
 * Cross section with uncertainty.
 *
 * Calls the C function `rm_mie_cross_section_propagate`.
 * @param q measured efficiency
 * @param radius measured radius
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun crossSection(q: Measured, radius: Measured): MeasuredResult =
    Mie.crossSection(q, radius)

/**
 * Cross section from arrays: inputs q, radius.
 *
 * Calls the C function `rm_mie_cross_section_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun crossSectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.crossSectionPropagate(values, stdDevs, correlation)

/**
 * Radius from size parameter with uncertainty.
 *
 * Calls the C function `rm_mie_radius_from_size_parameter_propagate`.
 * @param x measured size parameter
 * @param wavelength measured wavelength
 * @param nMedium measured medium index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun radiusFromSizeParameter(x: Measured, wavelength: Measured, nMedium: Measured = exact(1.0)): MeasuredResult =
    Mie.radiusFromSizeParameter(x, wavelength, nMedium)

/**
 * Radius from size parameter, from arrays: inputs x, wavelength, n_medium.
 *
 * Calls the C function `rm_mie_radius_from_size_parameter_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun radiusFromSizeParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.radiusFromSizeParameterPropagate(values, stdDevs, correlation)

/**
 * Wavelength from size parameter with uncertainty.
 *
 * Calls the C function `rm_mie_wavelength_from_size_parameter_propagate`.
 * @param x measured size parameter
 * @param radius measured radius
 * @param nMedium measured medium index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun wavelengthFromSizeParameter(x: Measured, radius: Measured, nMedium: Measured = exact(1.0)): MeasuredResult =
    Mie.wavelengthFromSizeParameter(x, radius, nMedium)

/**
 * Wavelength from size parameter, from arrays: inputs x, radius, n_medium.
 *
 * Calls the C function `rm_mie_wavelength_from_size_parameter_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun wavelengthFromSizeParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.wavelengthFromSizeParameterPropagate(values, stdDevs, correlation)

/**
 * Efficiency from cross section with uncertainty.
 *
 * Calls the C function `rm_mie_efficiency_from_cross_section_propagate`.
 * @param c measured cross section
 * @param radius measured radius
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun efficiencyFromCrossSection(c: Measured, radius: Measured): MeasuredResult =
    Mie.efficiencyFromCrossSection(c, radius)

/**
 * Efficiency from cross section, from arrays: inputs c, radius.
 *
 * Calls the C function `rm_mie_efficiency_from_cross_section_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun efficiencyFromCrossSectionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.efficiencyFromCrossSectionPropagate(values, stdDevs, correlation)

/**
 * Mass extinction coefficient with uncertainty.
 *
 * Calls the C function `rm_mie_mass_extinction_coefficient_propagate`.
 * @param qExt measured extinction efficiency
 * @param radius measured radius
 * @param density measured density
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun massExtinctionCoefficient(qExt: Measured, radius: Measured, density: Measured): MeasuredResult =
    Mie.massExtinctionCoefficient(qExt, radius, density)

/**
 * Mass extinction coefficient from arrays: inputs q_ext, radius, density.
 *
 * Calls the C function `rm_mie_mass_extinction_coefficient_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun massExtinctionCoefficientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.massExtinctionCoefficientPropagate(values, stdDevs, correlation)

/**
 * Rayleigh scattering efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_q_sca_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQSca(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.rayleighQSca(x, m)

/**
 * Rayleigh scattering efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_rayleigh_q_sca_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQScaPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighQScaPropagate(values, stdDevs, correlation)

/**
 * Rayleigh absorption efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_q_abs_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQAbs(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.rayleighQAbs(x, m)

/**
 * Rayleigh absorption efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_rayleigh_q_abs_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQAbsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighQAbsPropagate(values, stdDevs, correlation)

/**
 * Rayleigh extinction efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExt(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.rayleighQExt(x, m)

/**
 * Rayleigh extinction efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExtPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighQExtPropagate(values, stdDevs, correlation)

/**
 * Rayleigh backscattering efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_q_back_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQBack(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.rayleighQBack(x, m)

/**
 * Rayleigh backscattering efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_rayleigh_q_back_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQBackPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighQBackPropagate(values, stdDevs, correlation)

/**
 * Second-order Rayleigh extinction efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_second_order_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExtSecondOrder(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.rayleighQExtSecondOrder(x, m)

/**
 * Second-order Rayleigh extinction efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_rayleigh_q_ext_second_order_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighQExtSecondOrderPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighQExtSecondOrderPropagate(values, stdDevs, correlation)

/**
 * Anomalous diffraction extinction efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_ext_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQExt(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.anomalousDiffractionQExt(x, m)

/**
 * Anomalous diffraction extinction efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_ext_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQExtPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.anomalousDiffractionQExtPropagate(values, stdDevs, correlation)

/**
 * Anomalous diffraction absorption efficiency with uncertainty.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_abs_propagate`.
 * @param x measured size parameter
 * @param m measured index
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQAbs(x: Measured, m: MeasuredComplex): MeasuredResult =
    Mie.anomalousDiffractionQAbs(x, m)

/**
 * Anomalous diffraction absorption efficiency from arrays: inputs x, m_re, m_im.
 *
 * Calls the C function `rm_mie_anomalous_diffraction_q_abs_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun anomalousDiffractionQAbsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.anomalousDiffractionQAbsPropagate(values, stdDevs, correlation)

/**
 * Henyey-Greenstein phase function with uncertainty.
 *
 * Calls the C function `rm_mie_henyey_greenstein_phase_propagate`.
 * @param g measured asymmetry parameter
 * @param mu measured cosine of the angle
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinPhase(g: Measured, mu: Measured): MeasuredResult =
    Mie.henyeyGreensteinPhase(g, mu)

/**
 * Henyey-Greenstein phase function from arrays: inputs g, mu.
 *
 * Calls the C function `rm_mie_henyey_greenstein_phase_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinPhasePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.henyeyGreensteinPhasePropagate(values, stdDevs, correlation)

/**
 * Henyey-Greenstein sampled cosine with uncertainty.
 *
 * Calls the C function `rm_mie_henyey_greenstein_sample_propagate`.
 * @param g measured asymmetry parameter
 * @param u measured uniform number
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinSample(g: Measured, u: Measured): MeasuredResult =
    Mie.henyeyGreensteinSample(g, u)

/**
 * Henyey-Greenstein sampled cosine from arrays: inputs g, u.
 *
 * Calls the C function `rm_mie_henyey_greenstein_sample_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun henyeyGreensteinSamplePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.henyeyGreensteinSamplePropagate(values, stdDevs, correlation)

/**
 * Rayleigh phase function with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_phase_propagate`.
 * @param mu measured cosine of the angle
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhase(mu: Measured): MeasuredResult =
    Mie.rayleighPhase(mu)

/**
 * Rayleigh phase function from arrays: input mu.
 *
 * Calls the C function `rm_mie_rayleigh_phase_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhasePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighPhasePropagate(values, stdDevs, correlation)

/**
 * Rayleigh sampled cosine with uncertainty.
 *
 * Calls the C function `rm_mie_rayleigh_phase_sample_propagate`.
 * @param u measured uniform number
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhaseSample(u: Measured): MeasuredResult =
    Mie.rayleighPhaseSample(u)

/**
 * Rayleigh sampled cosine from arrays: input u.
 *
 * Calls the C function `rm_mie_rayleigh_phase_sample_propagate`.
 * @param values the input values
 * @param stdDevs the input standard deviations
 * @param correlation a square matrix, or null for independent inputs
 * @return the result with its standard deviation and gradient
 * @throws MieException if the native calculation rejects the inputs
 */
fun rayleighPhaseSamplePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    Mie.rayleighPhaseSamplePropagate(values, stdDevs, correlation)
