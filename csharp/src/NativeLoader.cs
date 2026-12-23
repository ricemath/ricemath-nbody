using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Nbody;

internal static class NativeLoader
{
    internal const string Variable = "RICEMATH_NBODY_LIB";
    private static int installed;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_nbody_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_nbody_capi.dylib"
        : "libricemath_nbody_capi.so";

    internal static void Install()
    {
        if (Interlocked.Exchange(ref installed, 1) == 0)
        {
            NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
        }
    }

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return IntPtr.Zero;
        }

        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException($"{Variable} is set to \"{given}\", but that file cannot be loaded. Expected the file {FileName}.");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Rid(), "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle))
        {
            return packagedHandle;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr systemHandle))
        {
            return systemHandle;
        }

        throw new DllNotFoundException($"The C library was not found. Set the environment variable {Variable} to the full path of the file {FileName}.");
    }
}
