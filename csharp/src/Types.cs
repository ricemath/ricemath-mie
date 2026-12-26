using System.Runtime.InteropServices;

namespace RiceMath.Mie;

/// <summary>A complex number with two <see cref="double"/> parts.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Complex(double Re, double Im);

/// <summary>A complex number with two <see cref="float"/> parts.</summary>
/// <param name="Re">The real part.</param>
/// <param name="Im">The imaginary part.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComplexF32(float Re, float Im);

/// <summary>The kind of an error that the C library reports.</summary>
public enum MieErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but there is no finite result.</summary>
    NoValue = 2,

    /// <summary>A pointer argument is null.</summary>
    NullPointer = 3,

    /// <summary>The core function panicked.</summary>
    Panic = 4,

    /// <summary>An error that this version does not know.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 6,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 7,

    /// <summary>An output is unavailable: no standard deviation can be given for it.</summary>
    Unavailable = 8,
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    internal int Code;
    internal uint Set;
    internal ulong Expected;
    internal ulong Found;
    internal ulong Index;
    internal double ExpectedValue;
    internal double FoundValue;
    internal fixed byte Field[32];
    internal fixed byte Reason[128];
}
