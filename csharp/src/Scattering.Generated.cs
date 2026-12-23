// Generated from capi/include/ricemath_mie.h. Do not edit by hand.
namespace RiceMath.Mie;

public static unsafe partial class Scattering
{

    /// <summary>Number of terms of the series for size parameter `x`.</summary>
    public static long Terms(double x)
    {
        nuint result = 0;
        Detail detail = default;
        int code = Native.rm_mie_terms(x, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return checked((long)result);
    }

    /// <summary>Number of terms of the series for size parameter `x`.</summary>
    public static long Terms(float x)
    {
        nuint result = 0;
        Detail detail = default;
        int code = Native.rm_mie_terms_f32(x, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return checked((long)result);
    }

    /// <summary>Length of the work buffer for size parameter `x`.</summary>
    public static long WorkLen(double x)
    {
        nuint result = 0;
        Detail detail = default;
        int code = Native.rm_mie_work_len(x, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return checked((long)result);
    }

    /// <summary>Length of the work buffer for size parameter `x`.</summary>
    public static long WorkLen(float x)
    {
        nuint result = 0;
        Detail detail = default;
        int code = Native.rm_mie_work_len_f32(x, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return checked((long)result);
    }

    /// <summary>Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.</summary>
    public static long Coefficients(double x, Complex m, Span<Complex> a, Span<Complex> b)
    {
        nuint result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pa0 = a)
        {
            Complex* pa = pa0 == null ? &dummy : pa0;
            fixed (Complex* pb0 = b)
            {
                Complex* pb = pb0 == null ? &dummy : pb0;
                int code = Native.rm_mie_coefficients(x, m, pa, (nuint)a.Length, pb, (nuint)b.Length, &result, &detail);
                if (code != 0)
                {
                    throw MieException.From(code, &detail);
                }
            }
        }
        return checked((long)result);
    }

    /// <summary>Mie coefficients `a_n`, `b_n`; `out` gets `n_max`.</summary>
    public static long Coefficients(float x, ComplexF32 m, Span<ComplexF32> a, Span<ComplexF32> b)
    {
        nuint result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pa0 = a)
        {
            ComplexF32* pa = pa0 == null ? &dummy : pa0;
            fixed (ComplexF32* pb0 = b)
            {
                ComplexF32* pb = pb0 == null ? &dummy : pb0;
                int code = Native.rm_mie_coefficients_f32(x, m, pa, (nuint)a.Length, pb, (nuint)b.Length, &result, &detail);
                if (code != 0)
                {
                    throw MieException.From(code, &detail);
                }
            }
        }
        return checked((long)result);
    }

    /// <summary>Size parameter from radius, wavelength and medium index.</summary>
    public static double SizeParameter(double radius, double wavelength, double nMedium)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_size_parameter(radius, wavelength, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Size parameter from radius, wavelength and medium index.</summary>
    public static float SizeParameter(float radius, float wavelength, float nMedium)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_size_parameter_f32(radius, wavelength, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Relative refractive index of a particle in a medium.</summary>
    public static Complex RelativeIndex(Complex m, double nMedium)
    {
        Complex result = default;
        Detail detail = default;
        int code = Native.rm_mie_relative_index(m, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Relative refractive index of a particle in a medium.</summary>
    public static ComplexF32 RelativeIndex(ComplexF32 m, float nMedium)
    {
        ComplexF32 result = default;
        Detail detail = default;
        int code = Native.rm_mie_relative_index_f32(m, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Cross section from an efficiency and a radius.</summary>
    public static double CrossSection(double q, double radius)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_cross_section(q, radius, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Cross section from an efficiency and a radius.</summary>
    public static float CrossSection(float q, float radius)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_cross_section_f32(q, radius, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh scattering efficiency.</summary>
    public static double RayleighQSca(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_sca(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh scattering efficiency.</summary>
    public static float RayleighQSca(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_sca_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh absorption efficiency.</summary>
    public static double RayleighQAbs(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_abs(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh absorption efficiency.</summary>
    public static float RayleighQAbs(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_abs_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh extinction efficiency.</summary>
    public static double RayleighQExt(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_ext(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh extinction efficiency.</summary>
    public static float RayleighQExt(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_ext_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Extinction efficiency.</summary>
    public static double QExt(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_ext(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Extinction efficiency.</summary>
    public static float QExt(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_ext_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Scattering efficiency.</summary>
    public static double QSca(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_sca(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Scattering efficiency.</summary>
    public static float QSca(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_sca_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Absorption efficiency.</summary>
    public static double QAbs(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_abs(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Absorption efficiency.</summary>
    public static float QAbs(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_abs_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mean scattering cosine.</summary>
    public static double Asymmetry(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_asymmetry(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mean scattering cosine.</summary>
    public static float Asymmetry(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_asymmetry_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Radiation pressure efficiency.</summary>
    public static double QPr(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_pr(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Radiation pressure efficiency.</summary>
    public static float QPr(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_pr_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Backscattering efficiency.</summary>
    public static double QBack(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_back(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Backscattering efficiency.</summary>
    public static float QBack(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_back_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Perpendicular complex scattering amplitude at cosine `mu`.</summary>
    public static Complex AmplitudeS1(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        Complex result = default;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_amplitude_s1(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Perpendicular complex scattering amplitude at cosine `mu`.</summary>
    public static ComplexF32 AmplitudeS1(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        ComplexF32 result = default;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_amplitude_s1_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Parallel complex scattering amplitude at cosine `mu`.</summary>
    public static Complex AmplitudeS2(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        Complex result = default;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_amplitude_s2(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Parallel complex scattering amplitude at cosine `mu`.</summary>
    public static ComplexF32 AmplitudeS2(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        ComplexF32 result = default;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_amplitude_s2_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller intensity element `S11` at cosine `mu`.</summary>
    public static double MuellerS11(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s11(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller intensity element `S11` at cosine `mu`.</summary>
    public static float MuellerS11(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s11_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller element `S12` at cosine `mu`.</summary>
    public static double MuellerS12(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s12(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller element `S12` at cosine `mu`.</summary>
    public static float MuellerS12(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s12_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller element `S33` at cosine `mu`.</summary>
    public static double MuellerS33(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s33(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller element `S33` at cosine `mu`.</summary>
    public static float MuellerS33(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s33_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller element `S34` at cosine `mu`.</summary>
    public static double MuellerS34(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s34(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Mueller element `S34` at cosine `mu`.</summary>
    public static float MuellerS34(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_mueller_s34_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Phase function at cosine `mu`, with integral 1 over the sphere.</summary>
    public static double PhaseFunction(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_phase_function(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Phase function at cosine `mu`, with integral 1 over the sphere.</summary>
    public static float PhaseFunction(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_phase_function_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Degree of linear polarization, positive perpendicular to the scattering plane.</summary>
    public static double LinearPolarization(double x, Complex m, double mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_linear_polarization(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Degree of linear polarization, positive perpendicular to the scattering plane.</summary>
    public static float LinearPolarization(float x, ComplexF32 m, float mu)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_linear_polarization_f32(x, m, mu, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.</summary>
    public static long InternalCoefficients(double x, Complex m, Span<Complex> a, Span<Complex> b)
    {
        nuint result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pa0 = a)
        {
            Complex* pa = pa0 == null ? &dummy : pa0;
            fixed (Complex* pb0 = b)
            {
                Complex* pb = pb0 == null ? &dummy : pb0;
                int code = Native.rm_mie_internal_coefficients(x, m, pa, (nuint)a.Length, pb, (nuint)b.Length, &result, &detail);
                if (code != 0)
                {
                    throw MieException.From(code, &detail);
                }
            }
        }
        return checked((long)result);
    }

    /// <summary>Internal field coefficients `c_n`, `d_n`; `out` gets `n_max`.</summary>
    public static long InternalCoefficients(float x, ComplexF32 m, Span<ComplexF32> a, Span<ComplexF32> b)
    {
        nuint result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pa0 = a)
        {
            ComplexF32* pa = pa0 == null ? &dummy : pa0;
            fixed (ComplexF32* pb0 = b)
            {
                ComplexF32* pb = pb0 == null ? &dummy : pb0;
                int code = Native.rm_mie_internal_coefficients_f32(x, m, pa, (nuint)a.Length, pb, (nuint)b.Length, &result, &detail);
                if (code != 0)
                {
                    throw MieException.From(code, &detail);
                }
            }
        }
        return checked((long)result);
    }

    /// <summary>Forward complex scattering amplitude.</summary>
    public static Complex ForwardAmplitude(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        Complex result = default;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_forward_amplitude(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Forward complex scattering amplitude.</summary>
    public static ComplexF32 ForwardAmplitude(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        ComplexF32 result = default;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_forward_amplitude_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Backward complex scattering amplitude.</summary>
    public static Complex BackAmplitude(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        Complex result = default;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_back_amplitude(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Backward complex scattering amplitude.</summary>
    public static ComplexF32 BackAmplitude(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        ComplexF32 result = default;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_back_amplitude_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Extinction efficiency from the optical theorem.</summary>
    public static double QExtOpticalTheorem(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_ext_optical_theorem(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Extinction efficiency from the optical theorem.</summary>
    public static float QExtOpticalTheorem(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_q_ext_optical_theorem_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Lidar ratio, extinction over backscatter.</summary>
    public static double LidarRatio(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_lidar_ratio(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Lidar ratio, extinction over backscatter.</summary>
    public static float LidarRatio(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_lidar_ratio_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Single scattering albedo.</summary>
    public static double SingleScatteringAlbedo(double x, Complex m)
    {
        int workLen = Native.WorkLength(x);
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_single_scattering_albedo(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Single scattering albedo.</summary>
    public static float SingleScatteringAlbedo(float x, ComplexF32 m)
    {
        int workLen = Native.WorkLength(x);
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            int code = Native.rm_mie_single_scattering_albedo_f32(x, m, pw, (nuint)workLen, &result, &detail);
            if (code != 0)
            {
                throw MieException.From(code, &detail);
            }
        }
        return result;
    }

    /// <summary>Extinction efficiency in the anomalous diffraction approximation.</summary>
    public static double AnomalousDiffractionQExt(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_anomalous_diffraction_q_ext(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Extinction efficiency in the anomalous diffraction approximation.</summary>
    public static float AnomalousDiffractionQExt(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_anomalous_diffraction_q_ext_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Absorption efficiency in the anomalous diffraction approximation.</summary>
    public static double AnomalousDiffractionQAbs(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_anomalous_diffraction_q_abs(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Absorption efficiency in the anomalous diffraction approximation.</summary>
    public static float AnomalousDiffractionQAbs(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_anomalous_diffraction_q_abs_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Weighted mean extinction efficiency over the sizes `xs`.</summary>
    public static double MeanQExt(ReadOnlySpan<double> xs, ReadOnlySpan<double> weights, Complex m)
    {
        int workLen = Native.WorkLength(Native.Largest(xs));
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        double dummydouble = 0;
        double dummydouble = 0;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            fixed (double* pxs0 = xs)
            {
                double* pxs = pxs0 == null ? &dummydouble : pxs0;
                fixed (double* pweights0 = weights)
                {
                    double* pweights = pweights0 == null ? &dummydouble : pweights0;
                    int code = Native.rm_mie_mean_q_ext(pxs, (nuint)xs.Length, pweights, (nuint)weights.Length, m, pw, (nuint)workLen, &result, &detail);
                    if (code != 0)
                    {
                        throw MieException.From(code, &detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Weighted mean extinction efficiency over the sizes `xs`.</summary>
    public static float MeanQExt(ReadOnlySpan<float> xs, ReadOnlySpan<float> weights, ComplexF32 m)
    {
        int workLen = Native.WorkLength(Native.Largest(xs));
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        float dummyfloat = 0;
        float dummyfloat = 0;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            fixed (float* pxs0 = xs)
            {
                float* pxs = pxs0 == null ? &dummyfloat : pxs0;
                fixed (float* pweights0 = weights)
                {
                    float* pweights = pweights0 == null ? &dummyfloat : pweights0;
                    int code = Native.rm_mie_mean_q_ext_f32(pxs, (nuint)xs.Length, pweights, (nuint)weights.Length, m, pw, (nuint)workLen, &result, &detail);
                    if (code != 0)
                    {
                        throw MieException.From(code, &detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Weighted mean scattering efficiency over the sizes `xs`.</summary>
    public static double MeanQSca(ReadOnlySpan<double> xs, ReadOnlySpan<double> weights, Complex m)
    {
        int workLen = Native.WorkLength(Native.Largest(xs));
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        double dummydouble = 0;
        double dummydouble = 0;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            fixed (double* pxs0 = xs)
            {
                double* pxs = pxs0 == null ? &dummydouble : pxs0;
                fixed (double* pweights0 = weights)
                {
                    double* pweights = pweights0 == null ? &dummydouble : pweights0;
                    int code = Native.rm_mie_mean_q_sca(pxs, (nuint)xs.Length, pweights, (nuint)weights.Length, m, pw, (nuint)workLen, &result, &detail);
                    if (code != 0)
                    {
                        throw MieException.From(code, &detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Weighted mean scattering efficiency over the sizes `xs`.</summary>
    public static float MeanQSca(ReadOnlySpan<float> xs, ReadOnlySpan<float> weights, ComplexF32 m)
    {
        int workLen = Native.WorkLength(Native.Largest(xs));
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        float dummyfloat = 0;
        float dummyfloat = 0;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            fixed (float* pxs0 = xs)
            {
                float* pxs = pxs0 == null ? &dummyfloat : pxs0;
                fixed (float* pweights0 = weights)
                {
                    float* pweights = pweights0 == null ? &dummyfloat : pweights0;
                    int code = Native.rm_mie_mean_q_sca_f32(pxs, (nuint)xs.Length, pweights, (nuint)weights.Length, m, pw, (nuint)workLen, &result, &detail);
                    if (code != 0)
                    {
                        throw MieException.From(code, &detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Weighted mean absorption efficiency over the sizes `xs`.</summary>
    public static double MeanQAbs(ReadOnlySpan<double> xs, ReadOnlySpan<double> weights, Complex m)
    {
        int workLen = Native.WorkLength(Native.Largest(xs));
        var work = new Complex[Math.Max(workLen, 1)];
        double result = 0;
        Detail detail = default;
        Complex dummy = default;
        double dummydouble = 0;
        double dummydouble = 0;
        fixed (Complex* pw0 = work)
        {
            Complex* pw = pw0 == null ? &dummy : pw0;
            fixed (double* pxs0 = xs)
            {
                double* pxs = pxs0 == null ? &dummydouble : pxs0;
                fixed (double* pweights0 = weights)
                {
                    double* pweights = pweights0 == null ? &dummydouble : pweights0;
                    int code = Native.rm_mie_mean_q_abs(pxs, (nuint)xs.Length, pweights, (nuint)weights.Length, m, pw, (nuint)workLen, &result, &detail);
                    if (code != 0)
                    {
                        throw MieException.From(code, &detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Weighted mean absorption efficiency over the sizes `xs`.</summary>
    public static float MeanQAbs(ReadOnlySpan<float> xs, ReadOnlySpan<float> weights, ComplexF32 m)
    {
        int workLen = Native.WorkLength(Native.Largest(xs));
        var work = new ComplexF32[Math.Max(workLen, 1)];
        float result = 0;
        Detail detail = default;
        ComplexF32 dummy = default;
        float dummyfloat = 0;
        float dummyfloat = 0;
        fixed (ComplexF32* pw0 = work)
        {
            ComplexF32* pw = pw0 == null ? &dummy : pw0;
            fixed (float* pxs0 = xs)
            {
                float* pxs = pxs0 == null ? &dummyfloat : pxs0;
                fixed (float* pweights0 = weights)
                {
                    float* pweights = pweights0 == null ? &dummyfloat : pweights0;
                    int code = Native.rm_mie_mean_q_abs_f32(pxs, (nuint)xs.Length, pweights, (nuint)weights.Length, m, pw, (nuint)workLen, &result, &detail);
                    if (code != 0)
                    {
                        throw MieException.From(code, &detail);
                    }
                }
            }
        }
        return result;
    }

    /// <summary>Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.</summary>
    public static double HenyeyGreensteinPhase(double g, double mu)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_henyey_greenstein_phase(g, mu, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Henyey-Greenstein phase function at cosine `mu` for asymmetry `g`.</summary>
    public static float HenyeyGreensteinPhase(float g, float mu)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_henyey_greenstein_phase_f32(g, mu, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.</summary>
    public static double HenyeyGreensteinSample(double g, double u)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_henyey_greenstein_sample(g, u, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Henyey-Greenstein scattering cosine sampled from `u` for asymmetry `g`.</summary>
    public static float HenyeyGreensteinSample(float g, float u)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_henyey_greenstein_sample_f32(g, u, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh phase function at cosine `mu`.</summary>
    public static double RayleighPhase(double mu)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_phase(mu, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh phase function at cosine `mu`.</summary>
    public static float RayleighPhase(float mu)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_phase_f32(mu, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh scattering cosine sampled from `u`.</summary>
    public static double RayleighPhaseSample(double u)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_phase_sample(u, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh scattering cosine sampled from `u`.</summary>
    public static float RayleighPhaseSample(float u)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_phase_sample_f32(u, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Radius from size parameter, wavelength and medium index.</summary>
    public static double RadiusFromSizeParameter(double x, double wavelength, double nMedium)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_radius_from_size_parameter(x, wavelength, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Radius from size parameter, wavelength and medium index.</summary>
    public static float RadiusFromSizeParameter(float x, float wavelength, float nMedium)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_radius_from_size_parameter_f32(x, wavelength, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Wavelength from size parameter, radius and medium index.</summary>
    public static double WavelengthFromSizeParameter(double x, double radius, double nMedium)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_wavelength_from_size_parameter(x, radius, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Wavelength from size parameter, radius and medium index.</summary>
    public static float WavelengthFromSizeParameter(float x, float radius, float nMedium)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_wavelength_from_size_parameter_f32(x, radius, nMedium, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Efficiency from a cross section and a radius.</summary>
    public static double EfficiencyFromCrossSection(double c, double radius)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_efficiency_from_cross_section(c, radius, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Efficiency from a cross section and a radius.</summary>
    public static float EfficiencyFromCrossSection(float c, float radius)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_efficiency_from_cross_section_f32(c, radius, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Mass extinction coefficient from efficiency, radius and density.</summary>
    public static double MassExtinctionCoefficient(double qExt, double radius, double density)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_mass_extinction_coefficient(qExt, radius, density, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Mass extinction coefficient from efficiency, radius and density.</summary>
    public static float MassExtinctionCoefficient(float qExt, float radius, float density)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_mass_extinction_coefficient_f32(qExt, radius, density, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh backscattering efficiency.</summary>
    public static double RayleighQBack(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_back(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh backscattering efficiency.</summary>
    public static float RayleighQBack(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_back_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh extinction efficiency with the second-order term.</summary>
    public static double RayleighQExtSecondOrder(double x, Complex m)
    {
        double result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_ext_second_order(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }

    /// <summary>Rayleigh extinction efficiency with the second-order term.</summary>
    public static float RayleighQExtSecondOrder(float x, ComplexF32 m)
    {
        float result = 0;
        Detail detail = default;
        int code = Native.rm_mie_rayleigh_q_ext_second_order_f32(x, m, &result, &detail);
        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }
        return result;
    }
}
