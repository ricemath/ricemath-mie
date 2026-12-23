// Generated from capi/include/ricemath_mie.h. Do not edit by hand.
using RiceMath.Mie;

internal static partial class Replay
{
    internal static double[] Call(string name, bool single, double[] i, string select)
    {
        switch (name)
        {
            case "terms":
                return single ? R(Scattering.Terms((float)i[0])) : R(Scattering.Terms(i[0]));

            case "work_len":
                return single ? R(Scattering.WorkLen((float)i[0])) : R(Scattering.WorkLen(i[0]));

            case "coefficients":
            {
                if (single)
                {
                    var a = new ComplexF32[Count((float)i[0])];
                    var b = new ComplexF32[a.Length];
                    long r = Scattering.Coefficients((float)i[0], CF(i, 1), a, b);
                    return Coef(r, a, b, select);
                }
                else
                {
                    var a = new Complex[Count(i[0])];
                    var b = new Complex[a.Length];
                    long r = Scattering.Coefficients(i[0], CD(i, 1), a, b);
                    return Coef(r, a, b, select);
                }
            }

            case "size_parameter":
                return single ? R(Scattering.SizeParameter((float)i[0], (float)i[1], (float)i[2])) : R(Scattering.SizeParameter(i[0], i[1], i[2]));

            case "relative_index":
                return single ? R(Scattering.RelativeIndex(CF(i, 0), (float)i[2])) : R(Scattering.RelativeIndex(CD(i, 0), i[2]));

            case "cross_section":
                return single ? R(Scattering.CrossSection((float)i[0], (float)i[1])) : R(Scattering.CrossSection(i[0], i[1]));

            case "rayleigh_q_sca":
                return single ? R(Scattering.RayleighQSca((float)i[0], CF(i, 1))) : R(Scattering.RayleighQSca(i[0], CD(i, 1)));

            case "rayleigh_q_abs":
                return single ? R(Scattering.RayleighQAbs((float)i[0], CF(i, 1))) : R(Scattering.RayleighQAbs(i[0], CD(i, 1)));

            case "rayleigh_q_ext":
                return single ? R(Scattering.RayleighQExt((float)i[0], CF(i, 1))) : R(Scattering.RayleighQExt(i[0], CD(i, 1)));

            case "q_ext":
                return single ? R(Scattering.QExt((float)i[0], CF(i, 1))) : R(Scattering.QExt(i[0], CD(i, 1)));

            case "q_sca":
                return single ? R(Scattering.QSca((float)i[0], CF(i, 1))) : R(Scattering.QSca(i[0], CD(i, 1)));

            case "q_abs":
                return single ? R(Scattering.QAbs((float)i[0], CF(i, 1))) : R(Scattering.QAbs(i[0], CD(i, 1)));

            case "asymmetry":
                return single ? R(Scattering.Asymmetry((float)i[0], CF(i, 1))) : R(Scattering.Asymmetry(i[0], CD(i, 1)));

            case "q_pr":
                return single ? R(Scattering.QPr((float)i[0], CF(i, 1))) : R(Scattering.QPr(i[0], CD(i, 1)));

            case "q_back":
                return single ? R(Scattering.QBack((float)i[0], CF(i, 1))) : R(Scattering.QBack(i[0], CD(i, 1)));

            case "amplitude_s1":
                return single ? R(Scattering.AmplitudeS1((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.AmplitudeS1(i[0], CD(i, 1), i[3]));

            case "amplitude_s2":
                return single ? R(Scattering.AmplitudeS2((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.AmplitudeS2(i[0], CD(i, 1), i[3]));

            case "mueller_s11":
                return single ? R(Scattering.MuellerS11((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.MuellerS11(i[0], CD(i, 1), i[3]));

            case "mueller_s12":
                return single ? R(Scattering.MuellerS12((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.MuellerS12(i[0], CD(i, 1), i[3]));

            case "mueller_s33":
                return single ? R(Scattering.MuellerS33((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.MuellerS33(i[0], CD(i, 1), i[3]));

            case "mueller_s34":
                return single ? R(Scattering.MuellerS34((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.MuellerS34(i[0], CD(i, 1), i[3]));

            case "phase_function":
                return single ? R(Scattering.PhaseFunction((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.PhaseFunction(i[0], CD(i, 1), i[3]));

            case "linear_polarization":
                return single ? R(Scattering.LinearPolarization((float)i[0], CF(i, 1), (float)i[3])) : R(Scattering.LinearPolarization(i[0], CD(i, 1), i[3]));

            case "internal_coefficients":
            {
                if (single)
                {
                    var a = new ComplexF32[Count((float)i[0])];
                    var b = new ComplexF32[a.Length];
                    long r = Scattering.InternalCoefficients((float)i[0], CF(i, 1), a, b);
                    return Coef(r, a, b, select);
                }
                else
                {
                    var a = new Complex[Count(i[0])];
                    var b = new Complex[a.Length];
                    long r = Scattering.InternalCoefficients(i[0], CD(i, 1), a, b);
                    return Coef(r, a, b, select);
                }
            }

            case "forward_amplitude":
                return single ? R(Scattering.ForwardAmplitude((float)i[0], CF(i, 1))) : R(Scattering.ForwardAmplitude(i[0], CD(i, 1)));

            case "back_amplitude":
                return single ? R(Scattering.BackAmplitude((float)i[0], CF(i, 1))) : R(Scattering.BackAmplitude(i[0], CD(i, 1)));

            case "q_ext_optical_theorem":
                return single ? R(Scattering.QExtOpticalTheorem((float)i[0], CF(i, 1))) : R(Scattering.QExtOpticalTheorem(i[0], CD(i, 1)));

            case "lidar_ratio":
                return single ? R(Scattering.LidarRatio((float)i[0], CF(i, 1))) : R(Scattering.LidarRatio(i[0], CD(i, 1)));

            case "single_scattering_albedo":
                return single ? R(Scattering.SingleScatteringAlbedo((float)i[0], CF(i, 1))) : R(Scattering.SingleScatteringAlbedo(i[0], CD(i, 1)));

            case "anomalous_diffraction_q_ext":
                return single ? R(Scattering.AnomalousDiffractionQExt((float)i[0], CF(i, 1))) : R(Scattering.AnomalousDiffractionQExt(i[0], CD(i, 1)));

            case "anomalous_diffraction_q_abs":
                return single ? R(Scattering.AnomalousDiffractionQAbs((float)i[0], CF(i, 1))) : R(Scattering.AnomalousDiffractionQAbs(i[0], CD(i, 1)));

            case "mean_q_ext":
            {
                int n = (int)i[2];
                return single ? R(Scattering.MeanQExt(F(i, 3, n), F(i, 3 + n, i.Length - 3 - n), CF(i, 0))) : R(Scattering.MeanQExt(D(i, 3, n), D(i, 3 + n, i.Length - 3 - n), CD(i, 0)));
            }

            case "mean_q_sca":
            {
                int n = (int)i[2];
                return single ? R(Scattering.MeanQSca(F(i, 3, n), F(i, 3 + n, i.Length - 3 - n), CF(i, 0))) : R(Scattering.MeanQSca(D(i, 3, n), D(i, 3 + n, i.Length - 3 - n), CD(i, 0)));
            }

            case "mean_q_abs":
            {
                int n = (int)i[2];
                return single ? R(Scattering.MeanQAbs(F(i, 3, n), F(i, 3 + n, i.Length - 3 - n), CF(i, 0))) : R(Scattering.MeanQAbs(D(i, 3, n), D(i, 3 + n, i.Length - 3 - n), CD(i, 0)));
            }

            case "henyey_greenstein_phase":
                return single ? R(Scattering.HenyeyGreensteinPhase((float)i[0], (float)i[1])) : R(Scattering.HenyeyGreensteinPhase(i[0], i[1]));

            case "henyey_greenstein_sample":
                return single ? R(Scattering.HenyeyGreensteinSample((float)i[0], (float)i[1])) : R(Scattering.HenyeyGreensteinSample(i[0], i[1]));

            case "rayleigh_phase":
                return single ? R(Scattering.RayleighPhase((float)i[0])) : R(Scattering.RayleighPhase(i[0]));

            case "rayleigh_phase_sample":
                return single ? R(Scattering.RayleighPhaseSample((float)i[0])) : R(Scattering.RayleighPhaseSample(i[0]));

            case "radius_from_size_parameter":
                return single ? R(Scattering.RadiusFromSizeParameter((float)i[0], (float)i[1], (float)i[2])) : R(Scattering.RadiusFromSizeParameter(i[0], i[1], i[2]));

            case "wavelength_from_size_parameter":
                return single ? R(Scattering.WavelengthFromSizeParameter((float)i[0], (float)i[1], (float)i[2])) : R(Scattering.WavelengthFromSizeParameter(i[0], i[1], i[2]));

            case "efficiency_from_cross_section":
                return single ? R(Scattering.EfficiencyFromCrossSection((float)i[0], (float)i[1])) : R(Scattering.EfficiencyFromCrossSection(i[0], i[1]));

            case "mass_extinction_coefficient":
                return single ? R(Scattering.MassExtinctionCoefficient((float)i[0], (float)i[1], (float)i[2])) : R(Scattering.MassExtinctionCoefficient(i[0], i[1], i[2]));

            case "rayleigh_q_back":
                return single ? R(Scattering.RayleighQBack((float)i[0], CF(i, 1))) : R(Scattering.RayleighQBack(i[0], CD(i, 1)));

            case "rayleigh_q_ext_second_order":
                return single ? R(Scattering.RayleighQExtSecondOrder((float)i[0], CF(i, 1))) : R(Scattering.RayleighQExtSecondOrder(i[0], CD(i, 1)));

            default:
                throw new InvalidOperationException("unknown function " + name);
        }
    }
}
