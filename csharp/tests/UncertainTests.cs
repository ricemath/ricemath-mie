using System.Globalization;
using RiceMath.Mie;

/// <summary>Tests of the Measured overloads: plain calls, the reference table, warnings and errors.</summary>
internal static class UncertainTests
{
    private static Measured E(double v) => Measured.Exact(v);

    private static MeasuredComplex EC(double re, double im) => new(E(re), E(im));

    private static MeasuredResult Call(string name, double[] v) => name switch
    {
        "size_parameter" => Scattering.SizeParameter(E(v[0]), E(v[1]), E(v[2])),
        "relative_index_re" => Scattering.RelativeIndex(EC(v[0], v[1]), E(v[2])).Re,
        "relative_index_im" => Scattering.RelativeIndex(EC(v[0], v[1]), E(v[2])).Im,
        "rayleigh_phase" => Scattering.RayleighPhase(E(v[0])),
        "henyey_greenstein_phase" => Scattering.HenyeyGreensteinPhase(E(v[0]), E(v[1])),
        "henyey_greenstein_sample" => Scattering.HenyeyGreensteinSample(E(v[0]), E(v[1])),
        "rayleigh_phase_sample" => Scattering.RayleighPhaseSample(E(v[0])),
        "anomalous_diffraction_q_ext" => Scattering.AnomalousDiffractionQExt(E(v[0]), EC(v[1], v[2])),
        "anomalous_diffraction_q_abs" => Scattering.AnomalousDiffractionQAbs(E(v[0]), EC(v[1], v[2])),
        "cross_section" => Scattering.CrossSection(E(v[0]), E(v[1])),
        "radius_from_size_parameter" => Scattering.RadiusFromSizeParameter(E(v[0]), E(v[1]), E(v[2])),
        "wavelength_from_size_parameter" => Scattering.WavelengthFromSizeParameter(E(v[0]), E(v[1]), E(v[2])),
        "efficiency_from_cross_section" => Scattering.EfficiencyFromCrossSection(E(v[0]), E(v[1])),
        "mass_extinction_coefficient" => Scattering.MassExtinctionCoefficient(E(v[0]), E(v[1]), E(v[2])),
        "rayleigh_q_sca" => Scattering.RayleighQSca(E(v[0]), EC(v[1], v[2])),
        "rayleigh_q_abs" => Scattering.RayleighQAbs(E(v[0]), EC(v[1], v[2])),
        "rayleigh_q_ext" => Scattering.RayleighQExt(E(v[0]), EC(v[1], v[2])),
        "rayleigh_q_back" => Scattering.RayleighQBack(E(v[0]), EC(v[1], v[2])),
        "rayleigh_q_ext_second_order" => Scattering.RayleighQExtSecondOrder(E(v[0]), EC(v[1], v[2])),
        _ => throw new TestFailure("unknown function " + name),
    };

    /// <summary>Plain calls with double and float arguments compile without a cast and keep their bits.</summary>
    private static void PlainCalls()
    {
        double a = Scattering.SizeParameter(0.5, 1.0, 1.0);
        float b = Scattering.SizeParameter(0.5f, 1.0f, 1.0f);
        double c = Scattering.RayleighPhase(0.3);
        float d = Scattering.RayleighPhase(0.3f);
        double e = Scattering.RayleighQExt(0.1, new Complex(1.5, 0.01));
        float f = Scattering.RayleighQExt(0.1f, new ComplexF32(1.5f, 0.01f));
        Complex g = Scattering.RelativeIndex(new Complex(1.5, 0.1), 1.33);
        Test.Check(a > 0 && b > 0 && c > 0 && d > 0 && e > 0 && f > 0 && g.Re > 0, "plain calls");
        long bits = BitConverter.DoubleToInt64Bits(a);
        var u = Scattering.SizeParameter(new Measured(0.5, 0.0), E(1.0), E(1.0));
        Test.Check(BitConverter.DoubleToInt64Bits(u.Value) == bits && u.StdDev == 0.0, "uncertain value has the plain bits");
        Console.WriteLine("plain calls: OK");
    }

    private static void Reference()
    {
        int n = 0;
        foreach (string line in File.ReadLines("tests/data/uncertain_reference.tsv"))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] v = f[1].Split(';').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
            int index = int.Parse(f[2], CultureInfo.InvariantCulture);
            double want = double.Parse(f[3], CultureInfo.InvariantCulture);
            double got = Call(f[0], v).Gradient[index];
            Test.Check(Math.Abs(got - want) <= 1e-9 * Math.Max(Math.Abs(want), 1e-12), $"{line}: got {got}");
            n++;
        }

        Test.Check(n > 40, "reference rows " + n);
        Console.WriteLine($"uncertain reference: {n} gradient entries OK");
    }

    private static void Propagation()
    {
        // Independent inputs: variance is the sum of (gradient * std_dev)^2.
        var r = Scattering.SizeParameter(new Measured(0.5, 0.01), new Measured(1.0, 0.02), E(1.0));
        double[] g = [.. r.Gradient];
        double want = Math.Sqrt(Math.Pow(g[0] * 0.01, 2) + Math.Pow(g[1] * 0.02, 2));
        Test.Check(Math.Abs(r.StdDev - want) <= 1e-12 * want, "independent variance");
        // Full correlation of two inputs: the terms add with the sign of the gradients.
        double[] corr = [1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        var linked = Scattering.SizeParameterPropagate([0.5, 1.0, 1.0], [0.01, 0.02, 0.0], corr);
        Test.Check(Math.Abs(linked.StdDev - Math.Abs(g[0] * 0.01 + g[1] * 0.02)) <= 1e-12, "correlated variance");
        Test.Check(r.ToString().Contains("+/-", StringComparison.Ordinal), "ToString");
        Console.WriteLine("propagation: OK");
    }

    private static void Warnings()
    {
        var near = Scattering.HenyeyGreensteinPhase(new Measured(0.99, 0.01), E(0.2));
        Test.Check(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0].Contains("near_limit", StringComparison.Ordinal)
            && near.Warnings[0].Contains('g') && near.ToString().Contains("warning", StringComparison.Ordinal), "near_limit warning");
        var plain = Scattering.HenyeyGreensteinPhase(new Measured(0.5, 0.01), E(0.2));
        Test.Check(plain.Warnings.Count == 0, "no warning inside the range");
        var outside = Assert.Throws(() => Scattering.HenyeyGreensteinPhase(new Measured(1.5, 0.01), E(0.2)));
        Test.Check(outside.Kind == MieErrorKind.InvalidInput, "nominal outside the range is an error");
        Console.WriteLine("warnings: OK");
    }

    private static void Errors()
    {
        foreach (double bad in new[] { -0.1, double.PositiveInfinity, double.NaN })
        {
            var e = Assert.Throws(() => Scattering.RayleighPhase(new Measured(0.3, bad)));
            Test.Check(e.Kind == MieErrorKind.BadStdDev && e.Field == "std_dev", "bad std_dev " + bad);
        }

        var c = Assert.Throws(() => Scattering.RayleighPhasePropagate([0.3], [0.1], [2.0]));
        Test.Check(c.Kind == MieErrorKind.BadCorrelation, "bad correlation " + c.Kind);
        var s = Assert.Throws(() => Scattering.RayleighPhasePropagate([0.3, 0.4], [0.1]));
        Test.Check(s.Kind == MieErrorKind.InvalidInput, "length");
        Test.Check(!new Measured(1, -1).IsValid && Measured.Exact(2).IsValid, "IsValid");
        Console.WriteLine("uncertain errors: OK");
    }

    internal static void Run()
    {
        PlainCalls();
        Reference();
        Propagation();
        Warnings();
        Errors();
    }
}
