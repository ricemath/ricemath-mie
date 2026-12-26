using System.Text;

namespace RiceMath.Mie;

/// <summary>The C library rejected a call. The properties hold the error detail of the library.</summary>
public sealed class MieException : Exception
{
    private MieException(MieErrorKind kind, int position, uint set, ulong expected, ulong found, ulong index,
        double expectedValue, double foundValue, string field, string reason)
        : base($"{kind} {field}: {reason}")
    {
        Kind = kind;
        Position = position;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>The kind of the error.</summary>
    public MieErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument in the core function, or -1 when no argument is named.</summary>
    public int Position { get; }

    /// <summary>Flags for the valid fields: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.</summary>
    public uint Set { get; }

    /// <summary>The expected count. Valid when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>The actual count. Valid when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>The index of the bad element. Valid when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>The expected value. Valid when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>The actual value. Valid when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>The name of the argument that is wrong. It can be empty.</summary>
    public string Field { get; }

    /// <summary>The reason, in words.</summary>
    public string Reason { get; }

    internal static unsafe MieException From(int code, Detail* detail)
    {
        int number = code & 255;
        var kind = number >= 1 && number <= 8 ? (MieErrorKind)number : MieErrorKind.UnknownError;
        string field = Text(detail->Field, 32);
        string reason = Text(detail->Reason, 128);
        return new MieException(kind, (code >> 8) - 1, detail->Set, detail->Expected, detail->Found, detail->Index,
            detail->ExpectedValue, detail->FoundValue, field, reason);
    }

    internal static MieException Create(MieErrorKind kind, string field, string reason) =>
        new(kind, -1, 0, 0, 0, 0, 0, 0, field, reason);

    private static unsafe string Text(byte* bytes, int size)
    {
        int length = 0;
        while (length < size && bytes[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(bytes, length);
    }
}
