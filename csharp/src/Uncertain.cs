using System.Globalization;

namespace RiceMath.Mie;

/// <summary>A measured number: a value and its standard deviation. A standard deviation of 0 is an exact input.</summary>
/// <param name="Value">The value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the value (for a temperature, a difference).</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>True when the standard deviation is finite and not negative.</summary>
    public bool IsValid => double.IsFinite(StdDev) && StdDev >= 0.0;

    /// <summary>An exact input: the standard deviation is 0.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Throws <see cref="MieException"/> that names std_dev when the standard deviation is negative, infinite or NaN.</summary>
    public void Check()
    {
        if (!IsValid)
        {
            throw MieException.Create(MieErrorKind.BadStdDev, "std_dev", "std_dev is negative, infinite or NaN");
        }
    }
}

/// <summary>A complex measured number: a real and an imaginary part, each with a standard deviation.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
public readonly record struct MeasuredComplex(Measured Re, Measured Im)
{
    /// <summary>An exact complex input.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number.</returns>
    public static MeasuredComplex Exact(Complex value) => new(Measured.Exact(value.Re), Measured.Exact(value.Im));
}

/// <summary>The result of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed record MeasuredResult
{
    private readonly double _value;
    private readonly double _stdDev;
    private readonly double[] _gradient;
    private readonly string? _unavailable;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? unavailable)
    {
        _value = value;
        _stdDev = stdDev;
        _gradient = gradient;
        Warnings = warnings;
        _unavailable = unavailable;
    }

    /// <summary>False when the output is unavailable. Reading <see cref="Value"/> then throws.</summary>
    public bool IsAvailable => _unavailable is null;

    /// <summary>The warnings, for example <c>near_limit: input x</c>. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The value. It has the same bits as the plain result.</summary>
    public double Value => _value.OrThrow(_unavailable);

    /// <summary>The standard deviation of the value.</summary>
    public double StdDev => _stdDev.OrThrow(_unavailable);

    /// <summary>The partial derivatives of the value, one for each input in the order of the plain method.</summary>
    public IReadOnlyList<double> Gradient => _unavailable is null ? _gradient : throw Unavailable(_unavailable);

    /// <summary>The value and the standard deviation as <see cref="Measured"/>.</summary>
    public Measured Measured => new(Value, StdDev);

    /// <summary>The reason that the output is unavailable, or null.</summary>
    public string? UnavailableReason => _unavailable;

    internal static MieException Unavailable(string reason) =>
        MieException.Create(MieErrorKind.Unavailable, string.Empty, reason);

    /// <summary>The text <c>value +/- std_dev</c> with the warnings, or the reason when unavailable.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (_unavailable is not null)
        {
            return "unavailable: " + _unavailable;
        }

        string text = string.Create(CultureInfo.InvariantCulture, $"{_value:R} +/- {_stdDev:R}");
        return Warnings.Count == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }
}

/// <summary>The result of an uncertain call with a complex result.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
public sealed record MeasuredComplexResult(MeasuredResult Re, MeasuredResult Im);

internal static class UncertainExtensions
{
    internal static double OrThrow(this double value, string? unavailable) =>
        unavailable is null ? value : throw MeasuredResult.Unavailable(unavailable);
}

internal static unsafe class Uncertain
{
    internal static MeasuredComplexResult Pair(MeasuredResult[] rows) => new(rows[0], rows[1]);

    internal static MeasuredResult[] Run(
        delegate* managed<double*, double*, double*, double*, double*, int*, double*, Detail*, int> function,
        int outputs, string[] names, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
    {
        int n = names.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw MieException.Create(MieErrorKind.InvalidInput, values.Length != n ? "values" : "std_devs",
                $"expected {n} elements");
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw MieException.Create(MieErrorKind.BadCorrelation, "correlation", $"expected {n * n} elements");
        }

        double* value = stackalloc double[outputs];
        double* std = stackalloc double[outputs];
        int* note = stackalloc int[outputs];
        double* grad = stackalloc double[outputs * n];
        Detail detail = default;
        int code;
        fixed (double* v = values)
        fixed (double* s = stdDevs)
        fixed (double* r = correlation)
        {
            code = function(v, s, correlation.IsEmpty ? null : r, value, std, note, grad, &detail);
        }

        if (code != 0)
        {
            throw MieException.From(code, &detail);
        }

        var rows = new MeasuredResult[outputs];
        for (int i = 0; i < outputs; i++)
        {
            int kind = note[i] & 255;
            int position = note[i] >> 8;
            string where = position >= 1 && position <= n ? ": input " + names[position - 1] : string.Empty;
            var g = new double[n];
            for (int j = 0; j < n; j++)
            {
                g[j] = grad[i * n + j];
            }

            rows[i] = kind == 2
                ? new MeasuredResult(double.NaN, double.NaN, g, [], "no standard deviation can be given" + where.Replace(": ", " (", StringComparison.Ordinal) + (where.Length > 0 ? ")" : string.Empty))
                : new MeasuredResult(value[i], std[i], g, kind == 1 ? ["near_limit" + where] : [], null);
        }

        return rows;
    }
}
