using System.Globalization;
using System.Reflection;

namespace RiceMath.Teos10.Tests;

/// <summary>Tests of the Measured overloads: reference replay, plain calls, warnings and errors.</summary>
internal static partial class Program
{
    private const double Spread = 0.01;

    private static long Bits(double x) => BitConverter.DoubleToInt64Bits(x);

    private static MethodInfo? FindMeasured(string name, int measured, int orders)
    {
        return typeof(Teos10).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == name && m.ReturnType == typeof(Result)
                && m.GetParameters().Count(p => p.ParameterType == typeof(Measured)) == measured
                && m.GetParameters().Count(p => p.ParameterType == typeof(uint)) == orders
                && m.GetParameters().Length == measured + orders);
    }

    private static void UncertainReplay()
    {
        string[] lines = File.ReadAllLines(Path.Combine(Root(), "tests/data/uncertain_reference.tsv"));
        int count = 0;
        foreach (string line in lines.Skip(2))
        {
            string[] f = line.Split('\t');
            string fn = f[0];
            uint[] orders = [];
            bool sw = fn.StartsWith("sw:", StringComparison.Ordinal);
            if (sw)
            {
                fn = fn[3..];
            }
            else if (fn.StartsWith("gibbs_ice_", StringComparison.Ordinal))
            {
                string[] o = fn["gibbs_ice_".Length..].Split('_');
                orders = [uint.Parse(o[0], CultureInfo.InvariantCulture), uint.Parse(o[1], CultureInfo.InvariantCulture)];
                fn = "gibbs_ice";
            }

            int nIn = sw || fn == "pt_from_t_ice" ? 3 : 2;
            var m = FindMeasured(Pascal(fn), nIn, orders.Length);
            if (m is null)
            {
                Expect(false, $"no Measured overload for {f[0]}");
                continue;
            }

            var args = new object[orders.Length + nIn];
            for (int i = 0; i < orders.Length; i++)
            {
                args[i] = orders[i];
            }

            var want = new double[nIn];
            double scale = 0.0;
            for (int i = 0; i < nIn; i++)
            {
                args[orders.Length + i] = new Measured(Num(f[1 + i]), Spread);
                want[i] = Num(f[5 + i]);
                scale = Math.Max(scale, Math.Abs(want[i]));
            }

            var r = (Result)m.Invoke(null, args)!;
            double variance = 0.0;
            double[] g = r.Gradient;
            for (int i = 0; i < nIn; i++)
            {
                Expect(Math.Abs(g[i] - want[i]) <= (1e-9 * Math.Abs(want[i])) + (1e-11 * scale), $"{line}: gradient {i} {g[i]} against {want[i]}");
                variance += want[i] * want[i] * Spread * Spread;
            }

            double wantValue = Num(f[4]);
            Expect(Math.Abs(r.Value - wantValue) <= (1e-9 * Math.Abs(wantValue)) + 1e-12, $"{line}: value {r.Value} against {wantValue}");
            double wantStd = Math.Sqrt(variance);
            Expect(Math.Abs(r.StdDev - wantStd) <= (1e-9 * wantStd) + (1e-11 * scale * Spread), $"{line}: stdDev {r.StdDev} against {wantStd}");
            count++;
        }

        Expect(count == (14 * 5) + (6 * 5) + 5 + 10 + (14 * 5), $"row count {count}");
    }

    private static void PlainCalls()
    {
        // These calls compile without a cast: no overload is ambiguous for double or float.
        double d = Teos10.RhoT(35.0, 10.0, 1000.0);
        float f = Teos10.RhoT(35.0f, 10.0f, 1000.0f);
        double sr = Teos10.SrFromSp(35.0);
        float srf = Teos10.SrFromSp(35.0f);
        Pair<double> pair = Teos10.CtFirstDerivatives(35.0, 10.0);
        Expect(f > 1000.0f && srf > 30.0f, "the float calls give results");
        var r = Teos10.RhoT(new Measured(35.0, 0.1), new Measured(10.0, 0.1), Measured.Exact(1000.0));
        Expect(Bits(r.Value) == Bits(d), "the value of the uncertain result has the bits of the plain result");
        var s = Teos10.SrFromSp(Measured.Exact(35.0));
        Expect(Bits(s.Value) == Bits(sr) && s.StdDev == 0.0, "an exact input gives StdDev 0 and the plain bits");
        var c = Teos10.CtFirstDerivatives(Measured.Exact(35.0), Measured.Exact(10.0));
        Expect(Bits(c.First.Value) == Bits(pair.First) && Bits(c.Second.Value) == Bits(pair.Second), "pair results have the plain bits");
    }

    private static void Uncertain()
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            var e = Thrown.From(() => new Measured(1.0, bad));
            Expect(e.Kind == ErrorKind.InvalidStdDev && e.Field == "StdDev", $"StdDev {bad}: {e.Message}");
        }

        // An input near a limit gives the full result and a warning that names the input.
        var near = Teos10.RhoT(new Measured(0.1, 1.0), new Measured(10.0, 0.1), new Measured(10.0, 1.0));
        Expect(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: sa", $"near_limit: {string.Join(";", near.Warnings)}");
        Expect(near.ToString().Contains("near_limit: sa", StringComparison.Ordinal), "ToString shows the warnings");
        Expect(Bits(near.Value) == Bits(Teos10.RhoT(0.1, 10.0, 10.0)), "the near_limit result has the plain bits");

        // A nominal value outside the range is an error, as in the plain call.
        var plain = Thrown.From(() => Teos10.RhoT(-1.0, 10.0, 10.0));
        var meas = Thrown.From(() => Teos10.RhoT(new Measured(-1.0, 0.1), new Measured(10.0, 0.1), new Measured(10.0, 1.0)));
        Expect(plain.Kind == meas.Kind && plain.Field == meas.Field, "the same error as the plain call");

        // Propagate with a correlation matrix: identity equals none, a full correlation gives a larger sum.
        double[] v = [35.0, 10.0, 1000.0];
        double[] u = [0.1, 0.2, 1.0];
        double[] eye = [1, 0, 0, 0, 1, 0, 0, 0, 1];
        var a = Teos10.RhoTPropagate(v, u);
        var b = Teos10.RhoTPropagate(v, u, eye);
        Expect(Bits(a.StdDev) == Bits(b.StdDev), "an identity matrix equals no matrix");
        double[] g = a.Gradient;
        double expect = Math.Sqrt(((g[0] * u[0]) * (g[0] * u[0])) + ((g[1] * u[1]) * (g[1] * u[1])) + ((g[2] * u[2]) * (g[2] * u[2])));
        Expect(Math.Abs(a.StdDev - expect) <= 1e-12 * expect, "the variance is the sum of the independent terms");
        double[] full = [1, 0.5, 0, 0.5, 1, 0, 0, 0, 1];
        double cross = 2 * 0.5 * g[0] * g[1] * u[0] * u[1];
        double want = Math.Sqrt((expect * expect) + cross);
        Expect(Math.Abs(Teos10.RhoTPropagate(v, u, full).StdDev - want) <= 1e-12 * want, "the correlation term is added");
        Expect(Thrown.From(() => Teos10.RhoTPropagate(v[..2], u[..2])).Kind == ErrorKind.InvalidInput, "wrong input count");
    }

    // The lines that the examples of csharp/README.md print: the page must show the same text.
    private static string[] ExampleLines()
    {
        double plain = Teos10.RhoT(35.0, 10.0, 1000.0);
        Result uncertain = Teos10.RhoT(new Measured(35.0, 0.1), new Measured(10.0, 0.05), new Measured(1000.0, 1.0));
        Result near = Teos10.RhoT(new Measured(0.1, 1.0), Measured.Exact(10.0), Measured.Exact(1000.0));
        return
        [
            FormattableString.Invariant($"plain: {plain:R}"),
            FormattableString.Invariant($"uncertain: {uncertain.Value:R} +/- {uncertain.StdDev:R}"),
            FormattableString.Invariant($"warning: {near.Warnings[0]}"),
        ];
    }

    private static void ReadmeExample()
    {
        string page = File.ReadAllText(Path.Combine(Root(), "csharp/README.md"));
        foreach (string line in ExampleLines())
        {
            Console.WriteLine("example " + line);
            Expect(page.Contains(line, StringComparison.Ordinal), $"csharp/README.md does not show: {line}");
        }

        Expect(page.Contains("Plain calls do not change", StringComparison.Ordinal), "csharp/README.md: the sentence that plain calls do not change");
    }

    private static class Thrown
    {
        internal static Teos10Exception From(Action a)
        {
            try
            {
                a();
            }
            catch (Teos10Exception e)
            {
                return e;
            }

            throw new InvalidOperationException("no exception");
        }
    }
}
