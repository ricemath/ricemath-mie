// Generated from capi/include/ricemath_mie.h. Do not edit by hand.
using System.Runtime.InteropServices;

namespace RiceMath.Mie;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_mie_capi";

    [LibraryImport(Library, EntryPoint = "rm_mie_terms")]
    internal static partial int rm_mie_terms(double x, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_terms_f32")]
    internal static partial int rm_mie_terms_f32(float x, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_work_len")]
    internal static partial int rm_mie_work_len(double x, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_work_len_f32")]
    internal static partial int rm_mie_work_len_f32(float x, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_coefficients")]
    internal static partial int rm_mie_coefficients(double x, Complex m, Complex* a, nuint aLen, Complex* b, nuint bLen, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_coefficients_f32")]
    internal static partial int rm_mie_coefficients_f32(float x, ComplexF32 m, ComplexF32* a, nuint aLen, ComplexF32* b, nuint bLen, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_size_parameter")]
    internal static partial int rm_mie_size_parameter(double radius, double wavelength, double nMedium, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_size_parameter_f32")]
    internal static partial int rm_mie_size_parameter_f32(float radius, float wavelength, float nMedium, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_relative_index")]
    internal static partial int rm_mie_relative_index(Complex m, double nMedium, Complex* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_relative_index_f32")]
    internal static partial int rm_mie_relative_index_f32(ComplexF32 m, float nMedium, ComplexF32* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_cross_section")]
    internal static partial int rm_mie_cross_section(double q, double radius, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_cross_section_f32")]
    internal static partial int rm_mie_cross_section_f32(float q, float radius, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_sca")]
    internal static partial int rm_mie_rayleigh_q_sca(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_sca_f32")]
    internal static partial int rm_mie_rayleigh_q_sca_f32(float x, ComplexF32 m, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_abs")]
    internal static partial int rm_mie_rayleigh_q_abs(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_abs_f32")]
    internal static partial int rm_mie_rayleigh_q_abs_f32(float x, ComplexF32 m, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_ext")]
    internal static partial int rm_mie_rayleigh_q_ext(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_ext_f32")]
    internal static partial int rm_mie_rayleigh_q_ext_f32(float x, ComplexF32 m, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_ext")]
    internal static partial int rm_mie_q_ext(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_ext_f32")]
    internal static partial int rm_mie_q_ext_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_sca")]
    internal static partial int rm_mie_q_sca(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_sca_f32")]
    internal static partial int rm_mie_q_sca_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_abs")]
    internal static partial int rm_mie_q_abs(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_abs_f32")]
    internal static partial int rm_mie_q_abs_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_asymmetry")]
    internal static partial int rm_mie_asymmetry(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_asymmetry_f32")]
    internal static partial int rm_mie_asymmetry_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_pr")]
    internal static partial int rm_mie_q_pr(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_pr_f32")]
    internal static partial int rm_mie_q_pr_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_back")]
    internal static partial int rm_mie_q_back(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_back_f32")]
    internal static partial int rm_mie_q_back_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_amplitude_s1")]
    internal static partial int rm_mie_amplitude_s1(double x, Complex m, double mu, Complex* work, nuint workLen, Complex* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_amplitude_s1_f32")]
    internal static partial int rm_mie_amplitude_s1_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, ComplexF32* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_amplitude_s2")]
    internal static partial int rm_mie_amplitude_s2(double x, Complex m, double mu, Complex* work, nuint workLen, Complex* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_amplitude_s2_f32")]
    internal static partial int rm_mie_amplitude_s2_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, ComplexF32* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s11")]
    internal static partial int rm_mie_mueller_s11(double x, Complex m, double mu, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s11_f32")]
    internal static partial int rm_mie_mueller_s11_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s12")]
    internal static partial int rm_mie_mueller_s12(double x, Complex m, double mu, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s12_f32")]
    internal static partial int rm_mie_mueller_s12_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s33")]
    internal static partial int rm_mie_mueller_s33(double x, Complex m, double mu, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s33_f32")]
    internal static partial int rm_mie_mueller_s33_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s34")]
    internal static partial int rm_mie_mueller_s34(double x, Complex m, double mu, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mueller_s34_f32")]
    internal static partial int rm_mie_mueller_s34_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_phase_function")]
    internal static partial int rm_mie_phase_function(double x, Complex m, double mu, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_phase_function_f32")]
    internal static partial int rm_mie_phase_function_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_linear_polarization")]
    internal static partial int rm_mie_linear_polarization(double x, Complex m, double mu, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_linear_polarization_f32")]
    internal static partial int rm_mie_linear_polarization_f32(float x, ComplexF32 m, float mu, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_internal_coefficients")]
    internal static partial int rm_mie_internal_coefficients(double x, Complex m, Complex* a, nuint aLen, Complex* b, nuint bLen, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_internal_coefficients_f32")]
    internal static partial int rm_mie_internal_coefficients_f32(float x, ComplexF32 m, ComplexF32* a, nuint aLen, ComplexF32* b, nuint bLen, nuint* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_forward_amplitude")]
    internal static partial int rm_mie_forward_amplitude(double x, Complex m, Complex* work, nuint workLen, Complex* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_forward_amplitude_f32")]
    internal static partial int rm_mie_forward_amplitude_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, ComplexF32* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_back_amplitude")]
    internal static partial int rm_mie_back_amplitude(double x, Complex m, Complex* work, nuint workLen, Complex* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_back_amplitude_f32")]
    internal static partial int rm_mie_back_amplitude_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, ComplexF32* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_ext_optical_theorem")]
    internal static partial int rm_mie_q_ext_optical_theorem(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_q_ext_optical_theorem_f32")]
    internal static partial int rm_mie_q_ext_optical_theorem_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_lidar_ratio")]
    internal static partial int rm_mie_lidar_ratio(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_lidar_ratio_f32")]
    internal static partial int rm_mie_lidar_ratio_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_single_scattering_albedo")]
    internal static partial int rm_mie_single_scattering_albedo(double x, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_single_scattering_albedo_f32")]
    internal static partial int rm_mie_single_scattering_albedo_f32(float x, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_anomalous_diffraction_q_ext")]
    internal static partial int rm_mie_anomalous_diffraction_q_ext(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_anomalous_diffraction_q_ext_f32")]
    internal static partial int rm_mie_anomalous_diffraction_q_ext_f32(float x, ComplexF32 m, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_anomalous_diffraction_q_abs")]
    internal static partial int rm_mie_anomalous_diffraction_q_abs(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_anomalous_diffraction_q_abs_f32")]
    internal static partial int rm_mie_anomalous_diffraction_q_abs_f32(float x, ComplexF32 m, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mean_q_ext")]
    internal static partial int rm_mie_mean_q_ext(double* xs, nuint xsLen, double* weights, nuint weightsLen, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mean_q_ext_f32")]
    internal static partial int rm_mie_mean_q_ext_f32(float* xs, nuint xsLen, float* weights, nuint weightsLen, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mean_q_sca")]
    internal static partial int rm_mie_mean_q_sca(double* xs, nuint xsLen, double* weights, nuint weightsLen, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mean_q_sca_f32")]
    internal static partial int rm_mie_mean_q_sca_f32(float* xs, nuint xsLen, float* weights, nuint weightsLen, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mean_q_abs")]
    internal static partial int rm_mie_mean_q_abs(double* xs, nuint xsLen, double* weights, nuint weightsLen, Complex m, Complex* work, nuint workLen, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mean_q_abs_f32")]
    internal static partial int rm_mie_mean_q_abs_f32(float* xs, nuint xsLen, float* weights, nuint weightsLen, ComplexF32 m, ComplexF32* work, nuint workLen, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_henyey_greenstein_phase")]
    internal static partial int rm_mie_henyey_greenstein_phase(double g, double mu, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_henyey_greenstein_phase_f32")]
    internal static partial int rm_mie_henyey_greenstein_phase_f32(float g, float mu, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_henyey_greenstein_sample")]
    internal static partial int rm_mie_henyey_greenstein_sample(double g, double u, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_henyey_greenstein_sample_f32")]
    internal static partial int rm_mie_henyey_greenstein_sample_f32(float g, float u, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_phase")]
    internal static partial int rm_mie_rayleigh_phase(double mu, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_phase_f32")]
    internal static partial int rm_mie_rayleigh_phase_f32(float mu, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_phase_sample")]
    internal static partial int rm_mie_rayleigh_phase_sample(double u, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_phase_sample_f32")]
    internal static partial int rm_mie_rayleigh_phase_sample_f32(float u, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_radius_from_size_parameter")]
    internal static partial int rm_mie_radius_from_size_parameter(double x, double wavelength, double nMedium, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_radius_from_size_parameter_f32")]
    internal static partial int rm_mie_radius_from_size_parameter_f32(float x, float wavelength, float nMedium, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_wavelength_from_size_parameter")]
    internal static partial int rm_mie_wavelength_from_size_parameter(double x, double radius, double nMedium, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_wavelength_from_size_parameter_f32")]
    internal static partial int rm_mie_wavelength_from_size_parameter_f32(float x, float radius, float nMedium, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_efficiency_from_cross_section")]
    internal static partial int rm_mie_efficiency_from_cross_section(double c, double radius, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_efficiency_from_cross_section_f32")]
    internal static partial int rm_mie_efficiency_from_cross_section_f32(float c, float radius, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mass_extinction_coefficient")]
    internal static partial int rm_mie_mass_extinction_coefficient(double qExt, double radius, double density, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_mass_extinction_coefficient_f32")]
    internal static partial int rm_mie_mass_extinction_coefficient_f32(float qExt, float radius, float density, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_back")]
    internal static partial int rm_mie_rayleigh_q_back(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_back_f32")]
    internal static partial int rm_mie_rayleigh_q_back_f32(float x, ComplexF32 m, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_ext_second_order")]
    internal static partial int rm_mie_rayleigh_q_ext_second_order(double x, Complex m, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_mie_rayleigh_q_ext_second_order_f32")]
    internal static partial int rm_mie_rayleigh_q_ext_second_order_f32(float x, ComplexF32 m, float* result, Detail* detail);

}
