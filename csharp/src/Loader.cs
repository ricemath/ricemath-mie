using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Mie;

internal static class Loader
{
    internal const string Variable = "RICEMATH_MIE_LIB";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_mie_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_mie_capi.dylib" : "libricemath_mie_capi.so";

    internal static void Install()
    {
        lock (Gate)
        {
            if (!installed)
            {
                NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
                installed = true;
            }
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file) && NativeLibrary.TryLoad(file, out IntPtr handle))
        {
            return handle;
        }

        string folder = Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory;
        string packaged = Path.Combine(folder, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            $"RiceMath.Mie cannot load the C library. Set the environment variable {Variable} to the full path of the file {FileName}, "
            + "or put that file where the system finds libraries.");
    }
}
