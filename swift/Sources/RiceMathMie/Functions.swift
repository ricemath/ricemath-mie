// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathMie

/// Number of terms of the series for size parameter `x`.
public func terms(_ x: Double) throws -> Int {
    var detail = rm_mie_error_detail()
    var out = Int()
    let code = rm_mie_terms(x, &out, &detail)
    try check(code, detail)
    return out
}

/// Number of terms of the series for size parameter `x`.
public func terms(_ x: Float) throws -> Int {
    var detail = rm_mie_error_detail()
    var out = Int()
    let code = rm_mie_terms_f32(x, &out, &detail)
    try check(code, detail)
    return out
}

/// Length of the work buffer for size parameter `x`.
public func workLen(_ x: Double) throws -> Int {
    var detail = rm_mie_error_detail()
    var out = Int()
    let code = rm_mie_work_len(x, &out, &detail)
    try check(code, detail)
    return out
}

/// Length of the work buffer for size parameter `x`.
public func workLen(_ x: Float) throws -> Int {
    var detail = rm_mie_error_detail()
    var out = Int()
    let code = rm_mie_work_len_f32(x, &out, &detail)
    try check(code, detail)
    return out
}

/// Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.
public func coefficients(_ x: Double, _ m: Complex) throws -> Coefficients {
    var detail = rm_mie_error_detail()
    let termCount = try terms(x)
    var a = [rm_mie_complex](repeating: rm_mie_complex(), count: termCount)
    var b = [rm_mie_complex](repeating: rm_mie_complex(), count: termCount)
    var out = size_t()
    let code = rm_mie_coefficients(x, m.c, &a, a.count, &b, b.count, &out, &detail)
    try check(code, detail)
    return Coefficients(a: a.prefix(out).map { Complex($0) }, b: b.prefix(out).map { Complex($0) })
}

/// Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.
public func coefficients(_ x: Float, _ m: ComplexF32) throws -> CoefficientsF32 {
    var detail = rm_mie_error_detail()
    let termCount = try terms(x)
    var a = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: termCount)
    var b = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: termCount)
    var out = size_t()
    let code = rm_mie_coefficients_f32(x, m.c, &a, a.count, &b, b.count, &out, &detail)
    try check(code, detail)
    return CoefficientsF32(a: a.prefix(out).map { ComplexF32($0) }, b: b.prefix(out).map { ComplexF32($0) })
}

/// Size parameter from radius, wavelength and medium index.
public func sizeParameter(_ radius: Double, _ wavelength: Double, _ nMedium: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_size_parameter(radius, wavelength, nMedium, &out, &detail)
    try check(code, detail)
    return out
}

/// Size parameter from radius, wavelength and medium index.
public func sizeParameter(_ radius: Float, _ wavelength: Float, _ nMedium: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_size_parameter_f32(radius, wavelength, nMedium, &out, &detail)
    try check(code, detail)
    return out
}

/// Relative refractive index of a particle in a medium.
public func relativeIndex(_ m: Complex, _ nMedium: Double) throws -> Complex {
    var detail = rm_mie_error_detail()
    var out = rm_mie_complex()
    let code = rm_mie_relative_index(m.c, nMedium, &out, &detail)
    try check(code, detail)
    return Complex(out)
}

/// Relative refractive index of a particle in a medium.
public func relativeIndex(_ m: ComplexF32, _ nMedium: Float) throws -> ComplexF32 {
    var detail = rm_mie_error_detail()
    var out = rm_mie_complex_f32()
    let code = rm_mie_relative_index_f32(m.c, nMedium, &out, &detail)
    try check(code, detail)
    return ComplexF32(out)
}

/// Cross section from an efficiency and a radius.
public func crossSection(_ q: Double, _ radius: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_cross_section(q, radius, &out, &detail)
    try check(code, detail)
    return out
}

/// Cross section from an efficiency and a radius.
public func crossSection(_ q: Float, _ radius: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_cross_section_f32(q, radius, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh scattering efficiency.
public func rayleighQSca(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_q_sca(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh scattering efficiency.
public func rayleighQSca(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_q_sca_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh absorption efficiency.
public func rayleighQAbs(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_q_abs(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh absorption efficiency.
public func rayleighQAbs(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_q_abs_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh extinction efficiency.
public func rayleighQExt(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_q_ext(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh extinction efficiency.
public func rayleighQExt(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_q_ext_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Extinction efficiency.
public func qExt(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_q_ext(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Extinction efficiency.
public func qExt(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_q_ext_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Scattering efficiency.
public func qSca(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_q_sca(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Scattering efficiency.
public func qSca(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_q_sca_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Absorption efficiency.
public func qAbs(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_q_abs(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Absorption efficiency.
public func qAbs(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_q_abs_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mean scattering cosine.
public func asymmetry(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_asymmetry(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mean scattering cosine.
public func asymmetry(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_asymmetry_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Radiation pressure efficiency.
public func qPr(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_q_pr(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Radiation pressure efficiency.
public func qPr(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_q_pr_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Backscattering efficiency.
public func qBack(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_q_back(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Backscattering efficiency.
public func qBack(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_q_back_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Perpendicular complex scattering amplitude at cosine `mu`.
public func amplitudeS1(_ x: Double, _ m: Complex, _ mu: Double) throws -> Complex {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = rm_mie_complex()
    let code = rm_mie_amplitude_s1(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return Complex(out)
}

/// Perpendicular complex scattering amplitude at cosine `mu`.
public func amplitudeS1(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> ComplexF32 {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = rm_mie_complex_f32()
    let code = rm_mie_amplitude_s1_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return ComplexF32(out)
}

/// Parallel complex scattering amplitude at cosine `mu`.
public func amplitudeS2(_ x: Double, _ m: Complex, _ mu: Double) throws -> Complex {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = rm_mie_complex()
    let code = rm_mie_amplitude_s2(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return Complex(out)
}

/// Parallel complex scattering amplitude at cosine `mu`.
public func amplitudeS2(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> ComplexF32 {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = rm_mie_complex_f32()
    let code = rm_mie_amplitude_s2_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return ComplexF32(out)
}

/// Mueller intensity element `S11` at cosine `mu`.
public func muellerS11(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mueller_s11(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller intensity element `S11` at cosine `mu`.
public func muellerS11(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mueller_s11_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller element `S12` at cosine `mu`.
public func muellerS12(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mueller_s12(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller element `S12` at cosine `mu`.
public func muellerS12(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mueller_s12_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller element `S33` at cosine `mu`.
public func muellerS33(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mueller_s33(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller element `S33` at cosine `mu`.
public func muellerS33(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mueller_s33_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller element `S34` at cosine `mu`.
public func muellerS34(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mueller_s34(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Mueller element `S34` at cosine `mu`.
public func muellerS34(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mueller_s34_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Phase function at cosine `mu`, with integral 1 over the sphere.
public func phaseFunction(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_phase_function(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Phase function at cosine `mu`, with integral 1 over the sphere.
public func phaseFunction(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_phase_function_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Degree of linear polarization, positive perpendicular to the scattering plane.
public func linearPolarization(_ x: Double, _ m: Complex, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_linear_polarization(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Degree of linear polarization, positive perpendicular to the scattering plane.
public func linearPolarization(_ x: Float, _ m: ComplexF32, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_linear_polarization_f32(x, m.c, mu, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.
public func internalCoefficients(_ x: Double, _ m: Complex) throws -> Coefficients {
    var detail = rm_mie_error_detail()
    let termCount = try terms(x)
    var a = [rm_mie_complex](repeating: rm_mie_complex(), count: termCount)
    var b = [rm_mie_complex](repeating: rm_mie_complex(), count: termCount)
    var out = size_t()
    let code = rm_mie_internal_coefficients(x, m.c, &a, a.count, &b, b.count, &out, &detail)
    try check(code, detail)
    return Coefficients(a: a.prefix(out).map { Complex($0) }, b: b.prefix(out).map { Complex($0) })
}

/// Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.
public func internalCoefficients(_ x: Float, _ m: ComplexF32) throws -> CoefficientsF32 {
    var detail = rm_mie_error_detail()
    let termCount = try terms(x)
    var a = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: termCount)
    var b = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: termCount)
    var out = size_t()
    let code = rm_mie_internal_coefficients_f32(x, m.c, &a, a.count, &b, b.count, &out, &detail)
    try check(code, detail)
    return CoefficientsF32(a: a.prefix(out).map { ComplexF32($0) }, b: b.prefix(out).map { ComplexF32($0) })
}

/// Forward complex scattering amplitude.
public func forwardAmplitude(_ x: Double, _ m: Complex) throws -> Complex {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = rm_mie_complex()
    let code = rm_mie_forward_amplitude(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return Complex(out)
}

/// Forward complex scattering amplitude.
public func forwardAmplitude(_ x: Float, _ m: ComplexF32) throws -> ComplexF32 {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = rm_mie_complex_f32()
    let code = rm_mie_forward_amplitude_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return ComplexF32(out)
}

/// Backward complex scattering amplitude.
public func backAmplitude(_ x: Double, _ m: Complex) throws -> Complex {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = rm_mie_complex()
    let code = rm_mie_back_amplitude(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return Complex(out)
}

/// Backward complex scattering amplitude.
public func backAmplitude(_ x: Float, _ m: ComplexF32) throws -> ComplexF32 {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = rm_mie_complex_f32()
    let code = rm_mie_back_amplitude_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return ComplexF32(out)
}

/// Extinction efficiency from the optical theorem.
public func qExtOpticalTheorem(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_q_ext_optical_theorem(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Extinction efficiency from the optical theorem.
public func qExtOpticalTheorem(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_q_ext_optical_theorem_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Lidar ratio, extinction over backscatter.
public func lidarRatio(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_lidar_ratio(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Lidar ratio, extinction over backscatter.
public func lidarRatio(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_lidar_ratio_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Single scattering albedo.
public func singleScatteringAlbedo(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_single_scattering_albedo(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Single scattering albedo.
public func singleScatteringAlbedo(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(x)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_single_scattering_albedo_f32(x, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Extinction efficiency in the anomalous diffraction approximation.
public func anomalousDiffractionQExt(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_anomalous_diffraction_q_ext(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Extinction efficiency in the anomalous diffraction approximation.
public func anomalousDiffractionQExt(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_anomalous_diffraction_q_ext_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Absorption efficiency in the anomalous diffraction approximation.
public func anomalousDiffractionQAbs(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_anomalous_diffraction_q_abs(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Absorption efficiency in the anomalous diffraction approximation.
public func anomalousDiffractionQAbs(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_anomalous_diffraction_q_abs_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Weighted mean extinction efficiency over the sizes `xs`.
public func meanQExt(_ xs: [Double], _ weights: [Double], _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(xs.max() ?? 1)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mean_q_ext(xs, xs.count, weights, weights.count, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Weighted mean extinction efficiency over the sizes `xs`.
public func meanQExt(_ xs: [Float], _ weights: [Float], _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(xs.max() ?? 1)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mean_q_ext_f32(xs, xs.count, weights, weights.count, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Weighted mean scattering efficiency over the sizes `xs`.
public func meanQSca(_ xs: [Double], _ weights: [Double], _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(xs.max() ?? 1)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mean_q_sca(xs, xs.count, weights, weights.count, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Weighted mean scattering efficiency over the sizes `xs`.
public func meanQSca(_ xs: [Float], _ weights: [Float], _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(xs.max() ?? 1)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mean_q_sca_f32(xs, xs.count, weights, weights.count, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Weighted mean absorption efficiency over the sizes `xs`.
public func meanQAbs(_ xs: [Double], _ weights: [Double], _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(xs.max() ?? 1)
    var work = [rm_mie_complex](repeating: rm_mie_complex(), count: workCount)
    var out = Double()
    let code = rm_mie_mean_q_abs(xs, xs.count, weights, weights.count, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Weighted mean absorption efficiency over the sizes `xs`.
public func meanQAbs(_ xs: [Float], _ weights: [Float], _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    let workCount = try workLen(xs.max() ?? 1)
    var work = [rm_mie_complex_f32](repeating: rm_mie_complex_f32(), count: workCount)
    var out = Float()
    let code = rm_mie_mean_q_abs_f32(xs, xs.count, weights, weights.count, m.c, &work, work.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.
public func henyeyGreensteinPhase(_ g: Double, _ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_henyey_greenstein_phase(g, mu, &out, &detail)
    try check(code, detail)
    return out
}

/// Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.
public func henyeyGreensteinPhase(_ g: Float, _ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_henyey_greenstein_phase_f32(g, mu, &out, &detail)
    try check(code, detail)
    return out
}

/// Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.
public func henyeyGreensteinSample(_ g: Double, _ u: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_henyey_greenstein_sample(g, u, &out, &detail)
    try check(code, detail)
    return out
}

/// Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.
public func henyeyGreensteinSample(_ g: Float, _ u: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_henyey_greenstein_sample_f32(g, u, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh phase function at cosine `mu`.
public func rayleighPhase(_ mu: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_phase(mu, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh phase function at cosine `mu`.
public func rayleighPhase(_ mu: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_phase_f32(mu, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh scattering cosine sampled from `u`.
public func rayleighPhaseSample(_ u: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_phase_sample(u, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh scattering cosine sampled from `u`.
public func rayleighPhaseSample(_ u: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_phase_sample_f32(u, &out, &detail)
    try check(code, detail)
    return out
}

/// Radius from size parameter, wavelength and medium index.
public func radiusFromSizeParameter(_ x: Double, _ wavelength: Double, _ nMedium: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_radius_from_size_parameter(x, wavelength, nMedium, &out, &detail)
    try check(code, detail)
    return out
}

/// Radius from size parameter, wavelength and medium index.
public func radiusFromSizeParameter(_ x: Float, _ wavelength: Float, _ nMedium: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_radius_from_size_parameter_f32(x, wavelength, nMedium, &out, &detail)
    try check(code, detail)
    return out
}

/// Wavelength from size parameter, radius and medium index.
public func wavelengthFromSizeParameter(_ x: Double, _ radius: Double, _ nMedium: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_wavelength_from_size_parameter(x, radius, nMedium, &out, &detail)
    try check(code, detail)
    return out
}

/// Wavelength from size parameter, radius and medium index.
public func wavelengthFromSizeParameter(_ x: Float, _ radius: Float, _ nMedium: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_wavelength_from_size_parameter_f32(x, radius, nMedium, &out, &detail)
    try check(code, detail)
    return out
}

/// Efficiency from a cross section and a radius.
public func efficiencyFromCrossSection(_ c: Double, _ radius: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_efficiency_from_cross_section(c, radius, &out, &detail)
    try check(code, detail)
    return out
}

/// Efficiency from a cross section and a radius.
public func efficiencyFromCrossSection(_ c: Float, _ radius: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_efficiency_from_cross_section_f32(c, radius, &out, &detail)
    try check(code, detail)
    return out
}

/// Mass extinction coefficient from efficiency, radius and density.
public func massExtinctionCoefficient(_ qExt: Double, _ radius: Double, _ density: Double) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_mass_extinction_coefficient(qExt, radius, density, &out, &detail)
    try check(code, detail)
    return out
}

/// Mass extinction coefficient from efficiency, radius and density.
public func massExtinctionCoefficient(_ qExt: Float, _ radius: Float, _ density: Float) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_mass_extinction_coefficient_f32(qExt, radius, density, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh backscattering efficiency.
public func rayleighQBack(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_q_back(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh backscattering efficiency.
public func rayleighQBack(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_q_back_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh extinction efficiency with the second-order term.
public func rayleighQExtSecondOrder(_ x: Double, _ m: Complex) throws -> Double {
    var detail = rm_mie_error_detail()
    var out = Double()
    let code = rm_mie_rayleigh_q_ext_second_order(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}

/// Rayleigh extinction efficiency with the second-order term.
public func rayleighQExtSecondOrder(_ x: Float, _ m: ComplexF32) throws -> Float {
    var detail = rm_mie_error_detail()
    var out = Float()
    let code = rm_mie_rayleigh_q_ext_second_order_f32(x, m.c, &out, &detail)
    try check(code, detail)
    return out
}
