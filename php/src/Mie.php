<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Mie;

/** Static wrapper of every function of the C library. */
final class Mie
{
    /** The kind of a code (`code & 255`). */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::fromCode(Library::ffi()->rm_mie_error_kind($code));
    }

    /** The name of the kind of a code, as a static C string. */
    public static function errorKindName(int $code): string
    {
        return Support::text(Library::ffi()->rm_mie_error_kind_name($code));
    }

    /** The library version as a static, 0-terminated C string. */
    public static function version(): string
    {
        return Support::text(Library::ffi()->rm_mie_version());
    }

    /** Number of terms of the series for size parameter `x`. */
    public static function terms(float $x): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_terms($x, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Number of terms of the series for size parameter `x`. */
    public static function termsF32(float $x): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_terms_f32($x, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Length of the work buffer for size parameter `x`. */
    public static function workLen(float $x): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_work_len($x, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Length of the work buffer for size parameter `x`. */
    public static function workLenF32(float $x): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_work_len_f32($x, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mie coefficients `a_n`, `b_n`; `out` gets `n_max`. */
    public static function coefficients(float $x, Complex $m): Coefficients
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $count = Support::termCount($ffi, $x, false);
        $a = $ffi->new('rm_mie_complex[' . max(1, $count) . ']');
        $b = $ffi->new('rm_mie_complex[' . max(1, $count) . ']');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_coefficients($x, Support::complex($ffi, $m, false), $a, $count, $b, $count, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::coefficients($out[0], $a, $b);
    }

    /** Mie coefficients `a_n`, `b_n`; `out` gets `n_max`. */
    public static function coefficientsF32(float $x, Complex $m): Coefficients
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $count = Support::termCount($ffi, $x, true);
        $a = $ffi->new('rm_mie_complex_f32[' . max(1, $count) . ']');
        $b = $ffi->new('rm_mie_complex_f32[' . max(1, $count) . ']');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_coefficients_f32($x, Support::complex($ffi, $m, true), $a, $count, $b, $count, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::coefficients($out[0], $a, $b);
    }

    /** Size parameter from radius, wavelength and medium index. */
    public static function sizeParameter(float $radius, float $wavelength, float $nMedium): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_size_parameter($radius, $wavelength, $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Size parameter from radius, wavelength and medium index. */
    public static function sizeParameterF32(float $radius, float $wavelength, float $nMedium): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_size_parameter_f32($radius, $wavelength, $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Relative refractive index of a particle in a medium. */
    public static function relativeIndex(Complex $m, float $nMedium): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex[1]');
        $code = $ffi->rm_mie_relative_index(Support::complex($ffi, $m, false), $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Relative refractive index of a particle in a medium. */
    public static function relativeIndexF32(Complex $m, float $nMedium): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex_f32[1]');
        $code = $ffi->rm_mie_relative_index_f32(Support::complex($ffi, $m, true), $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Cross section from an efficiency and a radius. */
    public static function crossSection(float $q, float $radius): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_cross_section($q, $radius, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Cross section from an efficiency and a radius. */
    public static function crossSectionF32(float $q, float $radius): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_cross_section_f32($q, $radius, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh scattering efficiency. */
    public static function rayleighQSca(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_q_sca($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh scattering efficiency. */
    public static function rayleighQScaF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_q_sca_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh absorption efficiency. */
    public static function rayleighQAbs(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_q_abs($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh absorption efficiency. */
    public static function rayleighQAbsF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_q_abs_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh extinction efficiency. */
    public static function rayleighQExt(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh extinction efficiency. */
    public static function rayleighQExtF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Extinction efficiency. */
    public static function qExt(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_q_ext($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Extinction efficiency. */
    public static function qExtF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_q_ext_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Scattering efficiency. */
    public static function qSca(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_q_sca($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Scattering efficiency. */
    public static function qScaF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_q_sca_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Absorption efficiency. */
    public static function qAbs(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_q_abs($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Absorption efficiency. */
    public static function qAbsF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_q_abs_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mean scattering cosine. */
    public static function asymmetry(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_asymmetry($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mean scattering cosine. */
    public static function asymmetryF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_asymmetry_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Radiation pressure efficiency. */
    public static function qPr(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_q_pr($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Radiation pressure efficiency. */
    public static function qPrF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_q_pr_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Backscattering efficiency. */
    public static function qBack(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_q_back($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Backscattering efficiency. */
    public static function qBackF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_q_back_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Perpendicular complex scattering amplitude at cosine `mu`. */
    public static function amplitudeS1(float $x, Complex $m, float $mu): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_amplitude_s1($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Perpendicular complex scattering amplitude at cosine `mu`. */
    public static function amplitudeS1F32(float $x, Complex $m, float $mu): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex_f32[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_amplitude_s1_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Parallel complex scattering amplitude at cosine `mu`. */
    public static function amplitudeS2(float $x, Complex $m, float $mu): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_amplitude_s2($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Parallel complex scattering amplitude at cosine `mu`. */
    public static function amplitudeS2F32(float $x, Complex $m, float $mu): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex_f32[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_amplitude_s2_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Mueller intensity element `S11` at cosine `mu`. */
    public static function muellerS11(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_mueller_s11($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller intensity element `S11` at cosine `mu`. */
    public static function muellerS11F32(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_mueller_s11_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller element `S12` at cosine `mu`. */
    public static function muellerS12(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_mueller_s12($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller element `S12` at cosine `mu`. */
    public static function muellerS12F32(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_mueller_s12_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller element `S33` at cosine `mu`. */
    public static function muellerS33(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_mueller_s33($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller element `S33` at cosine `mu`. */
    public static function muellerS33F32(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_mueller_s33_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller element `S34` at cosine `mu`. */
    public static function muellerS34(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_mueller_s34($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mueller element `S34` at cosine `mu`. */
    public static function muellerS34F32(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_mueller_s34_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Phase function at cosine `mu`, with integral 1 over the sphere. */
    public static function phaseFunction(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_phase_function($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Phase function at cosine `mu`, with integral 1 over the sphere. */
    public static function phaseFunctionF32(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_phase_function_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Degree of linear polarization, positive perpendicular to the scattering plane. */
    public static function linearPolarization(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_linear_polarization($x, Support::complex($ffi, $m, false), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Degree of linear polarization, positive perpendicular to the scattering plane. */
    public static function linearPolarizationF32(float $x, Complex $m, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_linear_polarization_f32($x, Support::complex($ffi, $m, true), $mu, $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`. */
    public static function internalCoefficients(float $x, Complex $m): Coefficients
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $count = Support::termCount($ffi, $x, false);
        $a = $ffi->new('rm_mie_complex[' . max(1, $count) . ']');
        $b = $ffi->new('rm_mie_complex[' . max(1, $count) . ']');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_internal_coefficients($x, Support::complex($ffi, $m, false), $a, $count, $b, $count, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::coefficients($out[0], $a, $b);
    }

    /** Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`. */
    public static function internalCoefficientsF32(float $x, Complex $m): Coefficients
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $count = Support::termCount($ffi, $x, true);
        $a = $ffi->new('rm_mie_complex_f32[' . max(1, $count) . ']');
        $b = $ffi->new('rm_mie_complex_f32[' . max(1, $count) . ']');
        $out = $ffi->new('size_t[1]');
        $code = $ffi->rm_mie_internal_coefficients_f32($x, Support::complex($ffi, $m, true), $a, $count, $b, $count, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::coefficients($out[0], $a, $b);
    }

    /** Forward complex scattering amplitude. */
    public static function forwardAmplitude(float $x, Complex $m): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_forward_amplitude($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Forward complex scattering amplitude. */
    public static function forwardAmplitudeF32(float $x, Complex $m): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex_f32[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_forward_amplitude_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Backward complex scattering amplitude. */
    public static function backAmplitude(float $x, Complex $m): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_back_amplitude($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Backward complex scattering amplitude. */
    public static function backAmplitudeF32(float $x, Complex $m): Complex
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_mie_complex_f32[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_back_amplitude_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::complexOut($out[0]);
    }

    /** Extinction efficiency from the optical theorem. */
    public static function qExtOpticalTheorem(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_q_ext_optical_theorem($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Extinction efficiency from the optical theorem. */
    public static function qExtOpticalTheoremF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_q_ext_optical_theorem_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Lidar ratio, extinction over backscatter. */
    public static function lidarRatio(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_lidar_ratio($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Lidar ratio, extinction over backscatter. */
    public static function lidarRatioF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_lidar_ratio_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Single scattering albedo. */
    public static function singleScatteringAlbedo(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        [$work, $workLen] = Support::work($ffi, $x, false);
        $code = $ffi->rm_mie_single_scattering_albedo($x, Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Single scattering albedo. */
    public static function singleScatteringAlbedoF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        [$work, $workLen] = Support::work($ffi, $x, true);
        $code = $ffi->rm_mie_single_scattering_albedo_f32($x, Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Extinction efficiency in the anomalous diffraction approximation. */
    public static function anomalousDiffractionQExt(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_ext($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Extinction efficiency in the anomalous diffraction approximation. */
    public static function anomalousDiffractionQExtF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_ext_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Absorption efficiency in the anomalous diffraction approximation. */
    public static function anomalousDiffractionQAbs(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_abs($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Absorption efficiency in the anomalous diffraction approximation. */
    public static function anomalousDiffractionQAbsF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_abs_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Weighted mean extinction efficiency over the sizes `xs`. */
    public static function meanQExt(array $xs, array $weights, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $xsC = Support::reals($ffi, $xs, false);
        $weightsC = Support::reals($ffi, $weights, false);
        [$work, $workLen] = Support::work($ffi, Support::maxOf($xs), false);
        $code = $ffi->rm_mie_mean_q_ext($xsC, count($xs), $weightsC, count($weights), Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Weighted mean extinction efficiency over the sizes `xs`. */
    public static function meanQExtF32(array $xs, array $weights, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $xsC = Support::reals($ffi, $xs, true);
        $weightsC = Support::reals($ffi, $weights, true);
        [$work, $workLen] = Support::work($ffi, Support::maxOf($xs), true);
        $code = $ffi->rm_mie_mean_q_ext_f32($xsC, count($xs), $weightsC, count($weights), Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Weighted mean scattering efficiency over the sizes `xs`. */
    public static function meanQSca(array $xs, array $weights, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $xsC = Support::reals($ffi, $xs, false);
        $weightsC = Support::reals($ffi, $weights, false);
        [$work, $workLen] = Support::work($ffi, Support::maxOf($xs), false);
        $code = $ffi->rm_mie_mean_q_sca($xsC, count($xs), $weightsC, count($weights), Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Weighted mean scattering efficiency over the sizes `xs`. */
    public static function meanQScaF32(array $xs, array $weights, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $xsC = Support::reals($ffi, $xs, true);
        $weightsC = Support::reals($ffi, $weights, true);
        [$work, $workLen] = Support::work($ffi, Support::maxOf($xs), true);
        $code = $ffi->rm_mie_mean_q_sca_f32($xsC, count($xs), $weightsC, count($weights), Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Weighted mean absorption efficiency over the sizes `xs`. */
    public static function meanQAbs(array $xs, array $weights, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $xsC = Support::reals($ffi, $xs, false);
        $weightsC = Support::reals($ffi, $weights, false);
        [$work, $workLen] = Support::work($ffi, Support::maxOf($xs), false);
        $code = $ffi->rm_mie_mean_q_abs($xsC, count($xs), $weightsC, count($weights), Support::complex($ffi, $m, false), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Weighted mean absorption efficiency over the sizes `xs`. */
    public static function meanQAbsF32(array $xs, array $weights, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $xsC = Support::reals($ffi, $xs, true);
        $weightsC = Support::reals($ffi, $weights, true);
        [$work, $workLen] = Support::work($ffi, Support::maxOf($xs), true);
        $code = $ffi->rm_mie_mean_q_abs_f32($xsC, count($xs), $weightsC, count($weights), Support::complex($ffi, $m, true), $work, $workLen, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`. */
    public static function henyeyGreensteinPhase(float $g, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_henyey_greenstein_phase($g, $mu, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`. */
    public static function henyeyGreensteinPhaseF32(float $g, float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_henyey_greenstein_phase_f32($g, $mu, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`. */
    public static function henyeyGreensteinSample(float $g, float $u): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_henyey_greenstein_sample($g, $u, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`. */
    public static function henyeyGreensteinSampleF32(float $g, float $u): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_henyey_greenstein_sample_f32($g, $u, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh phase function at cosine `mu`. */
    public static function rayleighPhase(float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_phase($mu, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh phase function at cosine `mu`. */
    public static function rayleighPhaseF32(float $mu): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_phase_f32($mu, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh scattering cosine sampled from `u`. */
    public static function rayleighPhaseSample(float $u): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_phase_sample($u, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh scattering cosine sampled from `u`. */
    public static function rayleighPhaseSampleF32(float $u): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_phase_sample_f32($u, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Radius from size parameter, wavelength and medium index. */
    public static function radiusFromSizeParameter(float $x, float $wavelength, float $nMedium): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_radius_from_size_parameter($x, $wavelength, $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Radius from size parameter, wavelength and medium index. */
    public static function radiusFromSizeParameterF32(float $x, float $wavelength, float $nMedium): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_radius_from_size_parameter_f32($x, $wavelength, $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Wavelength from size parameter, radius and medium index. */
    public static function wavelengthFromSizeParameter(float $x, float $radius, float $nMedium): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_wavelength_from_size_parameter($x, $radius, $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Wavelength from size parameter, radius and medium index. */
    public static function wavelengthFromSizeParameterF32(float $x, float $radius, float $nMedium): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_wavelength_from_size_parameter_f32($x, $radius, $nMedium, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Efficiency from a cross section and a radius. */
    public static function efficiencyFromCrossSection(float $c, float $radius): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_efficiency_from_cross_section($c, $radius, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Efficiency from a cross section and a radius. */
    public static function efficiencyFromCrossSectionF32(float $c, float $radius): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_efficiency_from_cross_section_f32($c, $radius, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mass extinction coefficient from efficiency, radius and density. */
    public static function massExtinctionCoefficient(float $qExt, float $radius, float $density): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_mass_extinction_coefficient($qExt, $radius, $density, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Mass extinction coefficient from efficiency, radius and density. */
    public static function massExtinctionCoefficientF32(float $qExt, float $radius, float $density): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_mass_extinction_coefficient_f32($qExt, $radius, $density, $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh backscattering efficiency. */
    public static function rayleighQBack(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_q_back($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh backscattering efficiency. */
    public static function rayleighQBackF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_q_back_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh extinction efficiency with the second-order term. */
    public static function rayleighQExtSecondOrder(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_second_order($x, Support::complex($ffi, $m, false), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** Rayleigh extinction efficiency with the second-order term. */
    public static function rayleighQExtSecondOrderF32(float $x, Complex $m): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('float[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_second_order_f32($x, Support::complex($ffi, $m, true), $out, $detail);
        Support::check($ffi, $code, $detail);
        return $out[0];
    }

    /** The text of a note, as a static C string. */
    public static function noteText(int $note): string
    {
        return Support::text(Library::ffi()->rm_mie_note_text($note));
    }

    /** anomalous_diffraction_q_ext: 3 inputs, 1 output. */
    public static function anomalousDiffractionQExtPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_ext_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** anomalous_diffraction_q_abs: 3 inputs, 1 output. */
    public static function anomalousDiffractionQAbsPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_abs_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rayleigh_phase: 1 inputs, 1 output. */
    public static function rayleighPhasePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 1);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 1);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_phase_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 1);
    }

    /** henyey_greenstein_phase: 2 inputs, 1 output. */
    public static function henyeyGreensteinPhasePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 2);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 2);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[2]');
        $code = $ffi->rm_mie_henyey_greenstein_phase_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 2);
    }

    /** henyey_greenstein_sample: 2 inputs, 1 output. */
    public static function henyeyGreensteinSamplePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 2);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 2);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[2]');
        $code = $ffi->rm_mie_henyey_greenstein_sample_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 2);
    }

    /** rayleigh_phase_sample: 1 inputs, 1 output. */
    public static function rayleighPhaseSamplePropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 1);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 1);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[1]');
        $code = $ffi->rm_mie_rayleigh_phase_sample_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 1);
    }

    /** size_parameter: 3 inputs, 1 output. */
    public static function sizeParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_size_parameter_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** relative_index: 3 inputs, 2 outputs. */
    public static function relativeIndexPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[2]');
        $os = $ffi->new('double[2]');
        $on = $ffi->new('int32_t[2]');
        $og = $ffi->new('double[6]');
        $code = $ffi->rm_mie_relative_index_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** cross_section: 2 inputs, 1 output. */
    public static function crossSectionPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 2);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 2);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[2]');
        $code = $ffi->rm_mie_cross_section_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 2);
    }

    /** radius_from_size_parameter: 3 inputs, 1 output. */
    public static function radiusFromSizeParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_radius_from_size_parameter_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** wavelength_from_size_parameter: 3 inputs, 1 output. */
    public static function wavelengthFromSizeParameterPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_wavelength_from_size_parameter_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** efficiency_from_cross_section: 2 inputs, 1 output. */
    public static function efficiencyFromCrossSectionPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 2);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 2);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[2]');
        $code = $ffi->rm_mie_efficiency_from_cross_section_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 2);
    }

    /** mass_extinction_coefficient: 3 inputs, 1 output. */
    public static function massExtinctionCoefficientPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_mass_extinction_coefficient_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rayleigh_q_sca: 3 inputs, 1 output. */
    public static function rayleighQScaPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_rayleigh_q_sca_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rayleigh_q_abs: 3 inputs, 1 output. */
    public static function rayleighQAbsPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_rayleigh_q_abs_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rayleigh_q_ext: 3 inputs, 1 output. */
    public static function rayleighQExtPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_rayleigh_q_ext_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rayleigh_q_back: 3 inputs, 1 output. */
    public static function rayleighQBackPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_rayleigh_q_back_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rayleigh_q_ext_second_order: 3 inputs, 1 output. */
    public static function rayleighQExtSecondOrderPropagate(array $values, array $stdDevs, ?array $correlation = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, 3);
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, 3);
        $ov = $ffi->new('double[1]');
        $os = $ffi->new('double[1]');
        $on = $ffi->new('int32_t[1]');
        $og = $ffi->new('double[3]');
        $code = $ffi->rm_mie_rayleigh_q_ext_second_order_propagate($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, 3);
    }

    /** rm_mie_anomalous_diffraction_q_ext_u */
    public static function anomalousDiffractionQExtU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_ext_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_anomalous_diffraction_q_ext_f32_u */
    public static function anomalousDiffractionQExtF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_ext_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_anomalous_diffraction_q_abs_u */
    public static function anomalousDiffractionQAbsU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_abs_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_anomalous_diffraction_q_abs_f32_u */
    public static function anomalousDiffractionQAbsF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_anomalous_diffraction_q_abs_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_henyey_greenstein_phase_u */
    public static function henyeyGreensteinPhaseU(Measured $g, Measured $mu): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_henyey_greenstein_phase_u(Support::measured($ffi, 'rm_measured', $g), Support::measured($ffi, 'rm_measured', $mu), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_henyey_greenstein_phase_f32_u */
    public static function henyeyGreensteinPhaseF32U(Measured $g, Measured $mu): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_henyey_greenstein_phase_f32_u(Support::measured($ffi, 'rm_measured_f32', $g), Support::measured($ffi, 'rm_measured_f32', $mu), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_henyey_greenstein_sample_u */
    public static function henyeyGreensteinSampleU(Measured $g, Measured $u): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_henyey_greenstein_sample_u(Support::measured($ffi, 'rm_measured', $g), Support::measured($ffi, 'rm_measured', $u), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_henyey_greenstein_sample_f32_u */
    public static function henyeyGreensteinSampleF32U(Measured $g, Measured $u): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_henyey_greenstein_sample_f32_u(Support::measured($ffi, 'rm_measured_f32', $g), Support::measured($ffi, 'rm_measured_f32', $u), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_phase_u */
    public static function rayleighPhaseU(Measured $mu): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_phase_u(Support::measured($ffi, 'rm_measured', $mu), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_phase_f32_u */
    public static function rayleighPhaseF32U(Measured $mu): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_phase_f32_u(Support::measured($ffi, 'rm_measured_f32', $mu), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_phase_sample_u */
    public static function rayleighPhaseSampleU(Measured $u): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_phase_sample_u(Support::measured($ffi, 'rm_measured', $u), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_phase_sample_f32_u */
    public static function rayleighPhaseSampleF32U(Measured $u): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_phase_sample_f32_u(Support::measured($ffi, 'rm_measured_f32', $u), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_size_parameter_u */
    public static function sizeParameterU(Measured $radius, Measured $wavelength, Measured $nMedium): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_size_parameter_u(Support::measured($ffi, 'rm_measured', $radius), Support::measured($ffi, 'rm_measured', $wavelength), Support::measured($ffi, 'rm_measured', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_size_parameter_f32_u */
    public static function sizeParameterF32U(Measured $radius, Measured $wavelength, Measured $nMedium): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_size_parameter_f32_u(Support::measured($ffi, 'rm_measured_f32', $radius), Support::measured($ffi, 'rm_measured_f32', $wavelength), Support::measured($ffi, 'rm_measured_f32', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_relative_index_u */
    public static function relativeIndexU(MeasuredComplex $m, Measured $nMedium): MeasuredComplexResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_complex_out[1]');
        $code = $ffi->rm_mie_relative_index_u(Support::measuredComplex($ffi, 'rm_measured_complex', $m), Support::measured($ffi, 'rm_measured', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredComplexOut($out[0]);
    }

    /** rm_mie_relative_index_f32_u */
    public static function relativeIndexF32U(MeasuredComplex $m, Measured $nMedium): MeasuredComplexResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_complex_out_f32[1]');
        $code = $ffi->rm_mie_relative_index_f32_u(Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), Support::measured($ffi, 'rm_measured_f32', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredComplexOut($out[0]);
    }

    /** rm_mie_cross_section_u */
    public static function crossSectionU(Measured $q, Measured $radius): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_cross_section_u(Support::measured($ffi, 'rm_measured', $q), Support::measured($ffi, 'rm_measured', $radius), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_cross_section_f32_u */
    public static function crossSectionF32U(Measured $q, Measured $radius): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_cross_section_f32_u(Support::measured($ffi, 'rm_measured_f32', $q), Support::measured($ffi, 'rm_measured_f32', $radius), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_radius_from_size_parameter_u */
    public static function radiusFromSizeParameterU(Measured $x, Measured $wavelength, Measured $nMedium): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_radius_from_size_parameter_u(Support::measured($ffi, 'rm_measured', $x), Support::measured($ffi, 'rm_measured', $wavelength), Support::measured($ffi, 'rm_measured', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_radius_from_size_parameter_f32_u */
    public static function radiusFromSizeParameterF32U(Measured $x, Measured $wavelength, Measured $nMedium): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_radius_from_size_parameter_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measured($ffi, 'rm_measured_f32', $wavelength), Support::measured($ffi, 'rm_measured_f32', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_wavelength_from_size_parameter_u */
    public static function wavelengthFromSizeParameterU(Measured $x, Measured $radius, Measured $nMedium): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_wavelength_from_size_parameter_u(Support::measured($ffi, 'rm_measured', $x), Support::measured($ffi, 'rm_measured', $radius), Support::measured($ffi, 'rm_measured', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_wavelength_from_size_parameter_f32_u */
    public static function wavelengthFromSizeParameterF32U(Measured $x, Measured $radius, Measured $nMedium): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_wavelength_from_size_parameter_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measured($ffi, 'rm_measured_f32', $radius), Support::measured($ffi, 'rm_measured_f32', $nMedium), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_efficiency_from_cross_section_u */
    public static function efficiencyFromCrossSectionU(Measured $c, Measured $radius): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_efficiency_from_cross_section_u(Support::measured($ffi, 'rm_measured', $c), Support::measured($ffi, 'rm_measured', $radius), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_efficiency_from_cross_section_f32_u */
    public static function efficiencyFromCrossSectionF32U(Measured $c, Measured $radius): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_efficiency_from_cross_section_f32_u(Support::measured($ffi, 'rm_measured_f32', $c), Support::measured($ffi, 'rm_measured_f32', $radius), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_mass_extinction_coefficient_u */
    public static function massExtinctionCoefficientU(Measured $qExt, Measured $radius, Measured $density): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_mass_extinction_coefficient_u(Support::measured($ffi, 'rm_measured', $qExt), Support::measured($ffi, 'rm_measured', $radius), Support::measured($ffi, 'rm_measured', $density), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_mass_extinction_coefficient_f32_u */
    public static function massExtinctionCoefficientF32U(Measured $qExt, Measured $radius, Measured $density): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_mass_extinction_coefficient_f32_u(Support::measured($ffi, 'rm_measured_f32', $qExt), Support::measured($ffi, 'rm_measured_f32', $radius), Support::measured($ffi, 'rm_measured_f32', $density), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_sca_u */
    public static function rayleighQScaU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_q_sca_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_sca_f32_u */
    public static function rayleighQScaF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_q_sca_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_abs_u */
    public static function rayleighQAbsU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_q_abs_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_abs_f32_u */
    public static function rayleighQAbsF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_q_abs_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_ext_u */
    public static function rayleighQExtU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_ext_f32_u */
    public static function rayleighQExtF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_back_u */
    public static function rayleighQBackU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_q_back_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_back_f32_u */
    public static function rayleighQBackF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_q_back_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_ext_second_order_u */
    public static function rayleighQExtSecondOrderU(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_second_order_u(Support::measured($ffi, 'rm_measured', $x), Support::measuredComplex($ffi, 'rm_measured_complex', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }

    /** rm_mie_rayleigh_q_ext_second_order_f32_u */
    public static function rayleighQExtSecondOrderF32U(Measured $x, MeasuredComplex $m): MeasuredResult
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $code = $ffi->rm_mie_rayleigh_q_ext_second_order_f32_u(Support::measured($ffi, 'rm_measured_f32', $x), Support::measuredComplex($ffi, 'rm_measured_complex_f32', $m), $out, $detail);
        Support::check($ffi, $code, $detail);
        return Support::measuredOut($out[0]);
    }
}
