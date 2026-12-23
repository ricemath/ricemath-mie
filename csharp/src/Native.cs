using System.Runtime.InteropServices;

namespace RiceMath.Mie;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_mie_version")]
    internal static partial byte* rm_mie_version();

    internal static int WorkLength(double x)
    {
        nuint length = 0;
        Detail detail = default;
        return rm_mie_work_len(x, &length, &detail) == 0 ? checked((int)length) : 0;
    }

    internal static int WorkLength(float x)
    {
        nuint length = 0;
        Detail detail = default;
        return rm_mie_work_len_f32(x, &length, &detail) == 0 ? checked((int)length) : 0;
    }

    internal static double Largest(ReadOnlySpan<double> xs)
    {
        double largest = xs.IsEmpty ? 1.0 : xs[0];
        foreach (double x in xs)
        {
            if (x > largest)
            {
                largest = x;
            }
        }

        return largest;
    }

    internal static float Largest(ReadOnlySpan<float> xs)
    {
        float largest = xs.IsEmpty ? 1.0f : xs[0];
        foreach (float x in xs)
        {
            if (x > largest)
            {
                largest = x;
            }
        }

        return largest;
    }
}
