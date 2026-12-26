using System.Runtime.InteropServices;

namespace RiceMath.Teos10;

/// <summary>A number with a standard deviation. The standard deviation has the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative. 0 means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation; setting it checks the number.</summary>
    public double StdDev { get; init; } = Teos10.CheckStdDev(StdDev);

    /// <summary>Makes a number with no uncertainty.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The number with a standard deviation of 0.</returns>
    public static Measured Exact(double x) => new(x, 0.0);
}

/// <summary>One output of a call with uncertainty. To read an unavailable output throws.</summary>
public sealed record Result
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal Result(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, bool available, string reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        IsAvailable = available;
        Reason = reason;
    }

    /// <summary>Gets the warnings, for example near_limit with the name of the input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that tells if the output can be read.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason when the output is not available, else an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the value. Same bits as the plain call.</summary>
    /// <exception cref="Teos10Exception">The output is not available.</exception>
    public double Value => Need(value);

    /// <summary>Gets the standard deviation.</summary>
    /// <exception cref="Teos10Exception">The output is not available.</exception>
    public double StdDev => Need(stdDev);

    /// <summary>Gets a copy of the partial derivatives with respect to each input.</summary>
    /// <exception cref="Teos10Exception">The output is not available.</exception>
    public double[] Gradient
    {
        get
        {
            Need(0.0);
            return (double[])gradient.Clone();
        }
    }

    /// <summary>Shows the value, the standard deviation, the gradient and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string w = "[" + string.Join(", ", Warnings) + "]";
        return IsAvailable
            ? $"Result {{ Value = {value:R}, StdDev = {stdDev:R}, Gradient = [{string.Join(", ", gradient.Select(g => g.ToString("R", System.Globalization.CultureInfo.InvariantCulture)))}], Warnings = {w} }}"
            : $"Result {{ Unavailable: {Reason}, Warnings = {w} }}";
    }

    private double Need(double x)
    {
        if (!IsAvailable)
        {
            throw new Teos10Exception(ErrorKind.StdDevUnavailable, null, "result", Reason, null, null, null, null, null);
        }

        return x;
    }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Out
{
    public fixed double V[3];
    public fixed double S[3];
    public fixed int N[3];
    public fixed double G[24];

    internal Result[] Finish(string name, string[] inputs, int outputs)
    {
        int n = inputs.Length;
        var all = new Result[outputs];
        bool any = false;
        for (int k = 0; k < outputs; k++)
        {
            int note = N[k];
            int kind = note & 255;
            int pos = (note >> 8) - 1;
            var warnings = new List<string>();
            if (kind == 1)
            {
                warnings.Add("near_limit: " + (pos >= 0 && pos < n ? inputs[pos] : "seam"));
            }

            if (kind == 2)
            {
                all[k] = new Result(double.NaN, double.NaN, [], warnings, false, $"the standard deviation of output {k} of {name} is unavailable");
                continue;
            }

            var g = new double[n];
            for (int i = 0; i < n; i++)
            {
                g[i] = G[(k * n) + i];
            }

            all[k] = new Result(V[k], S[k], g, warnings, true, string.Empty);
            any = true;
        }

        if (!any)
        {
            throw new Teos10Exception(ErrorKind.StdDevUnavailable, null, name, "no output of the function is available", null, null, null, null, null);
        }

        return all;
    }
}

public static unsafe partial class Teos10
{
    internal static double CheckStdDev(double stdDev)
    {
        if (double.IsNaN(stdDev) || double.IsInfinity(stdDev) || stdDev < 0.0)
        {
            throw new Teos10Exception(ErrorKind.InvalidStdDev, null, "StdDev", "StdDev must be finite and not negative", null, null, null, null, stdDev);
        }

        return stdDev;
    }

    private static void Prepare(string name, int n, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        if (value.Length != n || stdDev.Length != n)
        {
            throw new Teos10Exception(ErrorKind.InvalidInput, null, name, "wrong number of inputs", (ulong)n, (ulong)Math.Max(value.Length, stdDev.Length), null, null, null);
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw new Teos10Exception(ErrorKind.InvalidInput, null, "corr", "the matrix must have inputs squared numbers", (ulong)(n * n), (ulong)corr.Length, null, null, null);
        }
    }
}
