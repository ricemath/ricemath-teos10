using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Teos10;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_teos10_capi";
    internal const string EnvironmentVariable = "RICEMATH_TEOS10_LIB";

    [ModuleInitializer]
    internal static void Register() => NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Library + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Library + ".dylib" : "lib" + Library + ".so";
    }

    [LibraryImport(Library, EntryPoint = "rm_teos10_error_kind")]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Library, EntryPoint = "rm_teos10_version")]
    internal static partial byte* Version();

    private static string RuntimeId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
        {
            return 0;
        }

        string? env = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out nint handle))
        {
            return handle;
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeId(), "native", FileName());
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(name, assembly, searchPath, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            $"The C library of RiceMath.Teos10 was not found. Set the environment variable {EnvironmentVariable} to the full path of {FileName()}, or put {FileName()} where the system finds it.");
    }
}
