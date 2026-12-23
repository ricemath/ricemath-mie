using System.Runtime.InteropServices;

namespace RiceMath.Mie;

/// <summary>Light scattering by spheres. Every method calls the C library <c>ricemath_mie_capi</c>.</summary>
public static unsafe partial class Scattering
{
    static Scattering()
    {
        Loader.Install();
    }

    /// <summary>The library version.</summary>
    /// <returns>The version text of the C library.</returns>
    public static string Version() => Marshal.PtrToStringUTF8((IntPtr)Native.rm_mie_version()) ?? string.Empty;
}
