using System.Text;
using RiceMath.Mie;

/// <summary>The code of the examples in csharp/README.md. The page test compares its output with the page.</summary>
internal static class Example
{
    internal static string Complete()
    {
        var text = new StringBuilder();
        var m = new Complex(1.5, 0.01);
        double x = Scattering.SizeParameter(0.5, 1.0, 1.0);
        text.AppendLine(FormattableString.Invariant($"x = {x:F4}"));
        text.AppendLine(FormattableString.Invariant($"Qext = {Scattering.QExt(x, m):F6}"));
        text.AppendLine(FormattableString.Invariant($"Qsca = {Scattering.QSca(x, m):F6}"));
        text.AppendLine(FormattableString.Invariant($"g = {Scattering.Asymmetry(x, m):F6}"));
        return text.ToString();
    }

    internal static string Error()
    {
        try
        {
            Scattering.QExt(0.0, new Complex(1.5, 0.0));
        }
        catch (MieException e)
        {
            return $"{e.Kind} in {e.Field}: {e.Reason}\n";
        }

        return string.Empty;
    }

    internal static string Uncertain()
    {
        var text = new StringBuilder();
        double plain = Scattering.SizeParameter(0.5, 1.0, 1.0);
        MeasuredResult measured = Scattering.SizeParameter(new Measured(0.5, 0.01), Measured.Exact(1.0), Measured.Exact(1.0));
        text.AppendLine(FormattableString.Invariant($"plain x = {plain:F4}"));
        text.AppendLine(FormattableString.Invariant($"uncertain x = {measured.Value:F4} +/- {measured.StdDev:F4}"));
        return text.ToString();
    }

    internal static string Warning()
    {
        var text = new StringBuilder();
        MeasuredResult result = Scattering.HenyeyGreensteinPhase(new Measured(0.99, 0.01), Measured.Exact(0.2));
        text.AppendLine(FormattableString.Invariant($"phase = {result.Value:F6} +/- {result.StdDev:F6}"));
        text.AppendLine("warning: " + string.Join("; ", result.Warnings));
        return text.ToString();
    }
}
