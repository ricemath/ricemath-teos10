using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Teos10;

namespace RiceMath.Teos10.Tests;

/// <summary>Console tests: the exit code is not zero when a test fails.</summary>
internal static partial class Program
{
    private static readonly List<string> Failures = [];

    private static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "--probe")
        {
            try
            {
                _ = Teos10.Version();
                Console.WriteLine("loaded");
            }
            catch (DllNotFoundException e)
            {
                Console.WriteLine(e.Message);
            }

            return 0;
        }

#if PACKAGE_REPLAY
        if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_TEOS10_LIB")))
        {
            Console.WriteLine("FAIL the package replay needs RICEMATH_TEOS10_LIB to be unset");
            return 1;
        }
#else
        string built = Path.Combine(Root(), "target/release", "libricemath_teos10_capi.so");
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_TEOS10_LIB")) && File.Exists(built))
        {
            Environment.SetEnvironmentVariable("RICEMATH_TEOS10_LIB", built);
        }
#endif

        Run("coverage", Coverage);
        Run("replay", Replay);
        Run("errors", Errors);
        Run("results", Results);
        Run("bulk", BulkCall);
        Run("bulk-statistics", BulkStatisticsTests);
        Run("summary-replay", SummaryReplay);
        Run("uncertain-replay", UncertainReplay);
        Run("plain-calls", PlainCalls);
        Run("uncertain", Uncertain);
        Run("readme-example", ReadmeExample);
#if !PACKAGE_REPLAY
        Run("loader", Loader);
#endif
        Run("threads", Threads);
        foreach (string f in Failures.Take(30))
        {
            Console.WriteLine("FAIL " + f);
        }

        Console.WriteLine($"csharp tests: {Failures.Count} failures");
        return Failures.Count == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        int before = Failures.Count;
        try
        {
            test();
        }
        catch (Exception e)
        {
            Failures.Add($"{name}: {e}");
        }

        Console.WriteLine($"{(Failures.Count == before ? "ok" : "FAIL")}: {name}");
    }

    private static void Expect(bool ok, string what)
    {
        if (!ok)
        {
            Failures.Add(what);
        }
    }

    private static string Root()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi/include/ricemath_teos10.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("the repository root was not found");
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static double Num(string s) => s.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" or "infinity" => double.PositiveInfinity,
        "-inf" or "-infinity" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static MethodInfo? Find(string name, bool f32, int args)
    {
        Type want = f32 ? typeof(float) : typeof(double);
        return typeof(Teos10).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == name && m.GetParameters().Length == args && m.ReturnType == want
                && m.GetParameters().All(p => p.ParameterType == want || p.ParameterType == typeof(uint)));
    }

    // The exception list: C functions that have no method, each with a reason in csharp/README.md.
    private static readonly string[] NoMethod = ["rm_teos10_error_kind", "rm_teos10_error_kind_name"];

    private static void Coverage()
    {
        string root = Root();
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var names = Regex.Matches(File.ReadAllText(Path.Combine(root, "capi/include/ricemath_teos10.h")), @"^[a-z0-9_ ]+\*?(rm_teos10_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Expect(names.Count > 150, $"the header lists {names.Count} functions");
        var methods = typeof(Teos10).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string c in names)
        {
            if (NoMethod.Contains(c))
            {
                Expect(readme.Contains(c, StringComparison.Ordinal), $"{c}: no reason in csharp/README.md");
                continue;
            }

            // The number forms of this language come with their own task.
            string stem = c["rm_teos10_".Length..];
            foreach (string ending in new[] { "_ratio", "_i64" })
            {
                if (stem.EndsWith(ending, StringComparison.Ordinal))
                {
                    string plain = Pascal(stem[..^ending.Length]);
                    if (methods.Any(m => m.Name == plain))
                    {
                        stem = "";
                    }
                }
            }

            if (stem.Length == 0)
            {
                continue;
            }

            bool f32 = c.EndsWith("_f32", StringComparison.Ordinal);
            string name = Pascal(c["rm_teos10_".Length..(f32 ? ^4 : ^0)]);
            Type want = f32 ? typeof(float) : typeof(double);
            bool ok = methods.Any(m => m.Name == name
                && (name == "Version" || m.GetParameters().Any(p => p.ParameterType == want || p.ParameterType == typeof(ReadOnlySpan<>).MakeGenericType(want))));
            Expect(ok, $"{c}: no method {name}");
        }
    }

    private static int ReplayFile(string root, string file, bool f32)
    {
        int rows = 0;
        var col = new Dictionary<string, int>();
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/fixtures", file)))
        {
            if (line.StartsWith('#'))
            {
                continue;
            }

            string[] c = line.Split('\t');
            if (c[0] == "function")
            {
                for (int i = 0; i < c.Length; i++)
                {
                    col[c[i]] = i;
                }

                continue;
            }

            rows++;
            var args = new List<object>();
            string variant = c[col["variant"]];
            if (variant != "-")
            {
                args.AddRange(variant.Split(',').Select(v => (object)uint.Parse(v, CultureInfo.InvariantCulture)));
            }

            for (int i = 1; i <= 7; i++)
            {
                string s = c[col["a" + i]];
                if (s != "-")
                {
                    args.Add(f32 ? (object)(float)Num(s) : Num(s));
                }
            }

            string at = $"{file} {c[0]} {variant}";
            MethodInfo? m = Find(Pascal(c[0]), f32, args.Count);
            if (m is null)
            {
                Failures.Add(at + ": no method");
                continue;
            }

            string error = c[col["error"]];
            double y = double.NaN;
            Teos10Exception? thrown = null;
            try
            {
                y = Convert.ToDouble(m.Invoke(null, [.. args]), CultureInfo.InvariantCulture);
            }
            catch (TargetInvocationException e) when (e.InnerException is Teos10Exception t)
            {
                thrown = t;
            }

            if (error != "-")
            {
                ErrorKind want = error == "NoValue" ? ErrorKind.NoValue : ErrorKind.InvalidInput;
                Expect(thrown is not null && thrown.Kind == want, $"{at}: expected {error}");
                continue;
            }

            if (thrown is not null)
            {
                Failures.Add($"{at}: unexpected {thrown.Message}");
                continue;
            }

            double o = Num(c[col["o"]]);
            double bound = Num(c[col["k"]]) * eps * Num(c[col["scale"]]);
            Expect(Math.Abs(y - o) <= bound, $"{at}: y={y} o={o} bound={bound}");
        }

        return rows;
    }

    private static int ReplayAir(string root, bool f32)
    {
        int rows = 0;
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        string file = f32 ? "freezing_air_f32.tsv" : "freezing_air.tsv";
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/data", file)))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            MethodInfo? m = Find(Pascal(c[0]), f32, 3);
            if (m is null)
            {
                Failures.Add(file + ": no method " + c[0]);
                continue;
            }

            object[] args = [.. Enumerable.Range(1, 3).Select(i => f32 ? (object)(float)Num(c[i]) : Num(c[i]))];
            rows++;
            try
            {
                double y = Convert.ToDouble(m.Invoke(null, args), CultureInfo.InvariantCulture);
                Expect(c[4] == "-" && Math.Abs(y - Num(c[5])) <= Num(c[7]) * eps * Num(c[6]), $"{line}: got {y}");
            }
            catch (TargetInvocationException e) when (e.InnerException is Teos10Exception t)
            {
                Expect(c[4] == "InvalidInput:" + t.Field && t.Kind == ErrorKind.InvalidInput, $"{line}: {t.Message}");
            }
        }

        return rows;
    }

    // Given generated oracle values, when their summaries merge, then a second pass agrees.
    private static void SummaryReplay()
    {
        var values = new List<double>();
        BulkSummary merged = new BulkStatistics().Summary;
        foreach (string line in File.ReadLines(Path.Combine(Root(), "tests/data/freezing_air.tsv")))
        {
            string[] f = line.Split('\t');
            if (f.Length != 8 || f[4] != "-")
            {
                continue;
            }

            double value = Num(f[5]);
            ulong row = (ulong)values.Count;
            values.Add(value);
            merged = merged.Merge(new BulkSummary(1, 0, value, 0, row, value, row, value));
        }

        double mean = values.Average();
        double m2 = values.Sum(v => (v - mean) * (v - mean));
        Expect(values.Count > 0 && merged.Count == (ulong)values.Count, "summary replay count");
        Expect(Math.Abs(merged.Mean!.Value - mean) < 1e-12, "summary replay mean");
        Expect(Math.Abs(merged.M2 - m2) < 1e-9 * Math.Abs(m2), "summary replay m2");
        Expect(merged.MinValue == values.Min() && merged.MaxValue == values.Max(), "summary replay extrema");
    }

    private static void Replay()
    {
        string root = Root();
        int rows = ReplayFile(root, "values.tsv", false) + ReplayFile(root, "values_f32.tsv", true)
            + ReplayAir(root, false) + ReplayAir(root, true);
        Expect(rows > 4000, $"only {rows} rows replayed");
        Console.WriteLine($"replayed {rows} rows");
    }

    private static void Errors()
    {
        var e = Assert<Teos10Exception>(() => Teos10.RhoT(-1.0, 10.0, 0.0));
        Expect(e.Kind == ErrorKind.InvalidInput && e.Field == "sa" && e.Position == 0 && e.Reason.Length > 0, $"rho_t error: {e.Message}");
        var e2 = Assert<Teos10Exception>(() => Teos10.NSquaredProfile([35.0], [10.0], [0.0], 9.81));
        Expect(e2.Kind == ErrorKind.InvalidInput && e2.Field == "sa", $"profile error: {e2.Message}");
        Expect(Teos10.RhoT(35.0, 10.0, 0.0) > 1000.0, "the process goes on after an error");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Results()
    {
        Pair<double> d = Teos10.CtFirstDerivatives(35.0, 10.0);
        Expect(d.First != 0 && d.Second != 0, "pair result");
        Triple<float> f = Teos10.FrazilProperties(35f, 1000f, 100f);
        Expect(float.IsFinite(f.First), "triple result");
        NSquaredProfile<double> n = Teos10.NSquaredProfile([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [0.0, 10.0, 20.0], 9.81);
        Expect(n.N2.Length == 2 && n.PMid.Length == 2, "profile length");
        double[] h = Teos10.GeoStrfDynHeightTrapz([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [0.0, 10.0, 20.0], 20.0);
        Expect(h.Length == 3, "strf length");
        Expect(Teos10.Version().Length > 0, "version");
    }

    private static void BulkCall()
    {
        double[] sa = [35.0, 35.0, -1.0, 35.0];
        double[] ct = [10.0, -5.0, 10.0, 20.0];
        double[] p = [0.0, 1000.0, 0.0, 4000.0];
        double[] result = new double[4];
        int[] status = new int[4];
        Bulk.Call("rho", [sa, ct, p], result, status);
        for (int i = 0; i < 4; i++)
        {
            if (i == 2)
            {
                Expect(status[i] == Bulk.StatusInvalidInput && double.IsNaN(result[i]), "bad row has its status");
                continue;
            }

            Expect(status[i] == Bulk.StatusOk, $"good row status {i}");
            Expect(BitConverter.DoubleToInt64Bits(result[i]) == BitConverter.DoubleToInt64Bits(Teos10.Rho(sa[i], ct[i], p[i])), $"good row bits {i}");
        }

        // A column of length 1 is used for every row.
        double[] ct3 = [1.0, 5.0, 9.0];
        double[] r3 = new double[3];
        Bulk.Call("rho", [[35.0], ct3, [0.0]], r3, new int[3]);
        for (int i = 0; i < 3; i++)
        {
            Expect(r3[i] == Teos10.Rho(35.0, ct3[i], 0.0), $"constant input row {i}");
        }

        // A bad call throws and writes nothing.
        double[] keep = [7.0, 7.0];
        int[] keepStatus = [9, 9];
        Expect(Throws(() => Bulk.Call("no_such_function", [[1.0]], keep, keepStatus)), "unknown function");
        Expect(Throws(() => Bulk.Call("rho", [[1.0], [1.0]], keep, keepStatus)), "input count");
        Expect(keep[0] == 7.0 && keepStatus[1] == 9, "bad call writes nothing");
    }

    private static (double[][] Inputs, int Rows) StatsInputs(int rows)
    {
        double[] sa = new double[rows];
        double[] ct = new double[rows];
        for (int i = 0; i < rows; i++)
        {
            sa[i] = i % 37 == 0 ? -5.0 : 30.0 + (7.0 * Math.Sin(i / 7.0));
            ct[i] = 10.0 + (i % 5);
        }

        return ([sa, ct, new double[rows]], rows);
    }

    private static BulkStatistics StatsFor(double[][] inputs, int from, int to, BulkStatistics? start = null, ulong firstRow = 0)
    {
        BulkStatistics stats = start ?? new BulkStatistics([1020.0, 1026.0], (1015.0, 1035.0, 8), null, firstRow);
        double[][] part = [.. inputs.Select(c => c[from..to])];
        Bulk.Call("rho", part, new double[to - from], new int[to - from], statistics: stats);
        return stats;
    }

    private static void BulkStatisticsTests()
    {
        // Given failed rows, when the call asks for statistics, then they equal a second pass.
        (double[][] inputs, int rows) = StatsInputs(400);
        double[] result = new double[rows];
        int[] status = new int[rows];
        var stats = new BulkStatistics([1020.0, 1026.0], (1015.0, 1035.0, 8));
        Bulk.Call("rho", inputs, result, status, statistics: stats);
        int[] ok = [.. Enumerable.Range(0, rows).Where(i => status[i] == 0)];
        double[] good = [.. ok.Select(i => result[i])];
        BulkSummary s = stats.Summary;
        Expect(rows - ok.Length > 0, "some rows failed");
        Expect(s.Count == (ulong)good.Length && s.Failed == (ulong)(rows - ok.Length), "count and failed");
        double mean = good.Average();
        Expect(Math.Abs(s.Mean!.Value - mean) <= 1e-12 * Math.Abs(mean), "mean");
        double variance = good.Sum(x => (x - mean) * (x - mean)) / (good.Length - 1);
        Expect(Math.Abs(s.Variance!.Value - variance) <= 1e-9 * variance, "variance");
        Expect(s.MinValue == good.Min() && s.MaxValue == good.Max(), "min and max");
        Expect(s.MinRow == (ulong)ok[Array.IndexOf(good, good.Min())] && s.MaxRow == (ulong)ok[Array.IndexOf(good, good.Max())], "min and max rows");
        Expect(stats.Limits[0].Below == (ulong)good.Count(x => x < 1020.0), "limit below");
        Expect(stats.Limits[1].Below + stats.Limits[1].AtOrAbove == (ulong)good.Length, "limit total");
        BulkHistogram h = stats.Histogram!;
        Expect(h.Below == (ulong)good.Count(x => x < 1015.0) && h.Above == (ulong)good.Count(x => x >= 1035.0), "histogram edges");
        Expect(h.Below + (ulong)h.Counts.Sum(c => (long)c) + h.Above == (ulong)good.Length, "histogram total");

        // Given no statistics, then the values are those of the plain call.
        double[] plain = new double[rows];
        Bulk.Call("rho", inputs, plain, new int[rows]);
        Expect(plain.AsSpan().SequenceEqual(result), "values with and without statistics");

        // Given two parts, when they are merged, then the result is the statistics of the joined input.
        BulkStatistics a = StatsFor(inputs, 0, 150);
        BulkStatistics b = StatsFor(inputs, 150, 400, firstRow: 150);
        // Given summaries of two parts, when merged, then they equal the joined input.
        BulkSummary joined = a.Summary.Merge(b.Summary);
        Expect(joined.Count == s.Count && joined.Failed == s.Failed, "summary merge count");
        Expect(Math.Abs(joined.Mean!.Value - s.Mean!.Value) <= 1e-12 * Math.Abs(mean), "summary merge mean");
        Expect(Math.Abs(joined.M2 - s.M2) <= 1e-9 * Math.Abs(s.M2), "summary merge m2");
        Expect(joined.MinRow == s.MinRow && joined.MaxRow == s.MaxRow, "summary merge rows");
        var emptySummary = new BulkStatistics().Summary;
        Expect(emptySummary.Merge(a.Summary) == a.Summary, "empty summary left");
        Expect(a.Summary.Merge(emptySummary) == a.Summary, "empty summary right");
        a.Merge(b);
        Expect(a.Summary.Count == s.Count && a.Summary.Failed == s.Failed, "merge count");
        Expect(Math.Abs(a.Summary.Mean!.Value - s.Mean!.Value) <= 1e-12 * Math.Abs(mean), "merge mean");
        Expect(a.Summary.MinValue == s.MinValue && a.Summary.MaxRow == s.MaxRow, "merge min and max");
        Expect(a.Limits.SequenceEqual(stats.Limits) && a.Histogram!.Counts.SequenceEqual(h.Counts), "merge limits and histogram");

        // Given chunks, when the same statistics go on, then they equal one call.
        BulkStatistics c = StatsFor(inputs, 0, 150);
        StatsFor(inputs, 150, 400, c);
        Expect(c.FirstRow == 400 && c.Summary.Count == s.Count && c.Summary.MaxRow == s.MaxRow, "chunks");

        // Given groups, then each group has the summary of its rows.
        uint[] ids = [.. Enumerable.Range(0, rows).Select(i => (uint)(i % 3))];
        var grouped = new BulkStatistics(groups: ids);
        Bulk.Call("rho", inputs, new double[rows], new int[rows], statistics: grouped);
        Expect(grouped.Groups!.Sum(g => (long)g.Count) == (long)s.Count, "groups count");

        // Given empty input, invalid values and unmatched parts, then the behaviour is that of Rust.
        var empty = new BulkStatistics([1.0], (0.0, 1.0, 2));
        Bulk.Call("rho", [[], [10.0], [0.0]], [], [], statistics: empty);
        Expect(empty.Summary.Count == 0 && empty.Summary.Mean is null && empty.Summary.MinValue is null, "empty input");
        var bad = new BulkStatistics();
        Bulk.Call("rho", [[-1.0, -2.0, double.NaN], [10.0], [0.0]], new double[3], new int[3], statistics: bad);
        Expect(bad.Summary.Count == 0 && bad.Summary.Failed == 3 && bad.Summary.Variance is null, "all rows failed");
        Expect(Throws(() => new BulkStatistics([1.0]).Merge(new BulkStatistics([2.0]))), "unmatched parts");
        Expect(Throws(() => new BulkStatistics(histogram: (0.0, 1.0, 0))), "no bins");
        Expect(Throws(() => Bulk.Call("rho", [[35.0], [10.0], [0.0]], new double[1], new int[1], statistics: new BulkStatistics(histogram: (1.0, 1.0, 4)))), "bad histogram");
    }

    private static bool Throws(Action call)
    {
        try
        {
            call();
        }
        catch (ArgumentException)
        {
            return true;
        }

        return false;
    }

    private static void Loader()
    {
        string exe = Environment.ProcessPath ?? "dotnet";
        string dll = Path.ChangeExtension(typeof(Program).Assembly.Location, ".dll");
        var info = new ProcessStartInfo(exe) { RedirectStandardOutput = true, UseShellExecute = false };
        if (Path.GetFileNameWithoutExtension(exe) == "dotnet")
        {
            info.ArgumentList.Add(dll);
        }

        info.ArgumentList.Add("--probe");
        info.Environment.Remove("RICEMATH_TEOS10_LIB");
        info.Environment.Remove("LD_LIBRARY_PATH");
        using Process p = Process.Start(info) ?? throw new InvalidOperationException("no process");
        string text = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        Expect(text.Contains("RICEMATH_TEOS10_LIB", StringComparison.Ordinal) && text.Contains("ricemath_teos10_capi", StringComparison.Ordinal), $"loader message: {text}");
    }

    private static void Threads()
    {
        double expected = Teos10.RhoT(35.0, 10.0, 100.0);
        int bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 20000; i++)
            {
                if (Teos10.RhoT(35.0, 10.0, 100.0) != expected)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Expect(bad == 0, $"{bad} wrong results in 4 threads");
    }
}
