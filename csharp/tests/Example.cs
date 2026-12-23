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
}
