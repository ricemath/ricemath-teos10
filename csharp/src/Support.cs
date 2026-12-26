using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Teos10;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not allowed.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value.</summary>
    NoValue = 2,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The library had an internal error.</summary>
    Panic = 5,

    /// <summary>The kind is not known.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    InvalidStdDev = 7,

    /// <summary>An output has no standard deviation, or none is left.</summary>
    StdDevUnavailable = 8,
}

/// <summary>Two results of one call.</summary>
/// <typeparam name="T">The number type.</typeparam>
/// <param name="First">The first result.</param>
/// <param name="Second">The second result.</param>
public readonly record struct Pair<T>(T First, T Second);

/// <summary>Three results of one call.</summary>
/// <typeparam name="T">The number type.</typeparam>
/// <param name="First">The first result.</param>
/// <param name="Second">The second result.</param>
/// <param name="Third">The third result.</param>
public readonly record struct Triple<T>(T First, T Second, T Third);

/// <summary>The results of the buoyancy frequency of a profile.</summary>
/// <typeparam name="T">The number type.</typeparam>
/// <param name="N2">Buoyancy frequency squared of each pair of levels, in 1/s^2.</param>
/// <param name="PMid">Pressure in the middle of each pair, in dbar.</param>
public readonly record struct NSquaredProfile<T>(T[] N2, T[] PMid);

/// <summary>The results of the Turner angle of a profile.</summary>
/// <typeparam name="T">The number type.</typeparam>
/// <param name="Tu">Turner angle of each pair of levels, in degrees.</param>
/// <param name="RsubRho">Stability ratio of each pair.</param>
/// <param name="PMid">Pressure in the middle of each pair, in dbar.</param>
public readonly record struct TurnerProfile<T>(T[] Tu, T[] RsubRho, T[] PMid);

/// <summary>An error of the C library, with the fields of its error detail.</summary>
public sealed class Teos10Exception : Exception
{
    internal Teos10Exception(ErrorKind kind, int? position, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the faulty input, when the library names one.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the faulty input.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count, when set.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count that was found, when set.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the faulty element, when set.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when set.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the value that was found, when set.</summary>
    public double? FoundValue { get; }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

public static unsafe partial class Teos10
{
    /// <summary>Returns the version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version() => Marshal.PtrToStringUTF8((nint)Native.Version()) ?? string.Empty;

    private static T[] Trim<T>(T[] values, int n) => n >= 2 ? values[..(n - 1)] : [];

    private static string Text(byte* p, int max)
    {
        int len = 0;
        while (len < max && p[len] != 0)
        {
            len++;
        }

        return Encoding.UTF8.GetString(p, len);
    }

    private static void Check(int status, ref Detail detail)
    {
        if (status == 0)
        {
            return;
        }

        int raw = Native.ErrorKind(status);
        var kind = Enum.IsDefined(typeof(ErrorKind), raw) ? (ErrorKind)raw : ErrorKind.UnknownError;
        int? position = status >= 256 ? (status >> 8) - 1 : null;
        uint set = detail.Set;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        {
            field = Text(f, 32);
        }

        fixed (byte* r = detail.Reason)
        {
            reason = Text(r, 128);
        }

        throw new Teos10Exception(
            kind,
            position,
            field,
            reason,
            (set & 1) != 0 ? detail.Expected : null,
            (set & 2) != 0 ? detail.Found : null,
            (set & 4) != 0 ? detail.Index : null,
            (set & 8) != 0 ? detail.ExpectedValue : null,
            (set & 16) != 0 ? detail.FoundValue : null);
    }
}
