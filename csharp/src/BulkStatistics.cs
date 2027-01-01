using System.Runtime.InteropServices;

namespace RiceMath.Teos10;

[StructLayout(LayoutKind.Sequential)]
internal struct NativeSummary
{
    public ulong Count;
    public ulong Failed;
    public double Mean;
    public double M2;
    public ulong MinRow;
    public double MinValue;
    public ulong MaxRow;
    public double MaxValue;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeLimit
{
    public double Limit;
    public ulong Below;
    public ulong AtOrAbove;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeBulkStats
{
    public nuint Size;
    public ulong FirstRow;
    public NativeSummary Summary;
    public NativeLimit* Limits;
    public nuint LimitCount;
    public double HistLow;
    public double HistHigh;
    public ulong* HistCounts;
    public nuint HistBins;
    public ulong HistBelow;
    public ulong HistAbove;
    public uint* GroupIds;
    public nuint GroupIdCount;
    public NativeSummary* Groups;
    public nuint GroupCount;
}

internal unsafe delegate int StatsRun(NativeBulkStats* stats);

internal static partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_teos10_bulk_summary_merge")]
    internal static partial int BulkSummaryMerge(ref NativeSummary dst, in NativeSummary other);

    [LibraryImport(Library, EntryPoint = "rm_teos10_bulk_stats_size")]
    internal static partial nuint BulkStatsSize();

    [LibraryImport(Library, EntryPoint = "rm_teos10_bulk_stats_merge")]
    internal static unsafe partial int BulkStatsMerge(NativeBulkStats* dst, NativeBulkStats* other);
}

/// <summary>The summary of the valid rows: count, failed rows, mean, smallest and largest value.</summary>
/// <param name="Count">The rows with a finite value.</param>
/// <param name="Failed">The failed rows (they are left out of every other statistic).</param>
/// <param name="Mean">The mean, or null when no row is valid.</param>
/// <param name="M2">The sum of the squares of the differences from the mean.</param>
/// <param name="MinRow">The row number of the smallest value, or null.</param>
/// <param name="MinValue">The smallest value, or null.</param>
/// <param name="MaxRow">The row number of the largest value, or null.</param>
/// <param name="MaxValue">The largest value, or null.</param>
public sealed record BulkSummary(ulong Count, ulong Failed, double? Mean, double M2, ulong? MinRow,
    double? MinValue, ulong? MaxRow, double? MaxValue)
{
    /// <summary>The sample variance, or null for fewer than two values.</summary>
    public double? Variance => Count > 1 ? M2 / (Count - 1) : null;

    /// <summary>Returns the summary of these rows joined with another summary.</summary>
    /// <param name="other">The summary of the other part.</param>
    /// <returns>A new summary; both input summaries retain their values.</returns>
    public BulkSummary Merge(BulkSummary other)
    {
        ArgumentNullException.ThrowIfNull(other);
        NativeSummary a = ToNative();
        NativeSummary b = other.ToNative();
        int code = Native.BulkSummaryMerge(ref a, in b);
        if (code != 0)
        {
            throw new ArgumentException(BulkStatistics.Message(code), nameof(other));
        }

        return From(a);
    }

    private NativeSummary ToNative() => new()
    {
        Count = Count,
        Failed = Failed,
        Mean = Mean ?? 0.0,
        M2 = M2,
        MinRow = MinRow ?? 0,
        MinValue = MinValue ?? 0.0,
        MaxRow = MaxRow ?? 0,
        MaxValue = MaxValue ?? 0.0,
    };

    internal static BulkSummary From(in NativeSummary c) => c.Count == 0
        ? new BulkSummary(0, c.Failed, null, 0.0, null, null, null, null)
        : new BulkSummary(c.Count, c.Failed, c.Mean, c.M2, c.MinRow, c.MinValue, c.MaxRow, c.MaxValue);
}

/// <summary>The valid rows below a limit and at the limit or above it.</summary>
/// <param name="Limit">The limit.</param>
/// <param name="Below">The rows below the limit.</param>
/// <param name="AtOrAbove">The rows at the limit or above.</param>
public sealed record BulkLimit(double Limit, ulong Below, ulong AtOrAbove);

/// <summary>The counts of equal bins from <c>Low</c> (included) to <c>High</c> (excluded).</summary>
/// <param name="Low">The low edge.</param>
/// <param name="High">The high edge.</param>
/// <param name="Counts">The count of each bin.</param>
/// <param name="Below">The rows below the low edge.</param>
/// <param name="Above">The rows at the high edge or above.</param>
public sealed record BulkHistogram(double Low, double High, IReadOnlyList<ulong> Counts, ulong Below, ulong Above);

/// <summary>
/// The statistics of one or more bulk calls, with named fields and <see cref="Merge"/>. The C library
/// counts; no loop runs in C#. The statistics describe the results of the formula, not the uncertainty
/// of the inputs.
/// </summary>
public sealed class BulkStatistics
{
    private readonly NativeLimit[] limits;
    private readonly ulong[]? counts;
    private readonly uint[]? groupIds;
    private readonly NativeSummary[]? groups;
    private readonly double histLow;
    private readonly double histHigh;
    private NativeSummary summary;
    private ulong firstRow;
    private ulong histBelow;
    private ulong histAbove;

    /// <summary>Makes empty statistics.</summary>
    /// <param name="limits">Limits: the rows below each and at or above each are counted.</param>
    /// <param name="histogram">Low edge (included), high edge (excluded) and the number of bins.</param>
    /// <param name="groups">The group number (0, 1, 2, ...) of each row of the whole file.</param>
    /// <param name="firstRow">The row number of row 0 of the first call.</param>
    public BulkStatistics(IReadOnlyList<double>? limits = null, (double Low, double High, int Bins)? histogram = null,
        IReadOnlyList<uint>? groups = null, ulong firstRow = 0)
    {
        this.firstRow = firstRow;
        this.limits = (limits ?? []).Select(x => new NativeLimit { Limit = x }).ToArray();
        if (histogram is { } h)
        {
            ArgumentOutOfRangeException.ThrowIfLessThan(h.Bins, 1, nameof(histogram));
            histLow = h.Low;
            histHigh = h.High;
            counts = new ulong[h.Bins];
        }

        if (groups is not null)
        {
            groupIds = groups.ToArray();
            this.groups = new NativeSummary[groupIds.Length == 0 ? 0 : (int)groupIds.Max() + 1];
        }
    }

    /// <summary>The row number of row 0 of the next call (it grows with each call).</summary>
    public ulong FirstRow => firstRow;

    /// <summary>The summary of all rows.</summary>
    public BulkSummary Summary => BulkSummary.From(summary);

    /// <summary>The counts below and above each limit.</summary>
    public IReadOnlyList<BulkLimit> Limits => limits.Select(l => new BulkLimit(l.Limit, l.Below, l.AtOrAbove)).ToArray();

    /// <summary>The histogram, or null when it was not asked for.</summary>
    public BulkHistogram? Histogram => counts is null ? null : new BulkHistogram(histLow, histHigh, counts.ToArray(), histBelow, histAbove);

    /// <summary>One summary for each group, or null when no groups were given.</summary>
    public IReadOnlyList<BulkSummary>? Groups => groups?.Select(g => BulkSummary.From(g)).ToArray();

    internal static string Message(int code) => code switch
    {
        10 => "the statistics structure has an unknown size",
        11 => "the statistics parts do not match (limits, histogram or number of groups)",
        12 => "bad histogram (edges, bins) or a group number out of range",
        _ => "bulk call failed with code " + code,
    };

    /// <summary>Adds the statistics of <paramref name="other"/> to these. Throws when the parts do not match.</summary>
    /// <param name="other">The statistics of another part of the run.</param>
    /// <returns>These statistics.</returns>
    public unsafe BulkStatistics Merge(BulkStatistics other)
    {
        ArgumentNullException.ThrowIfNull(other);
        int code = Run(mine => other.Run(theirs => Native.BulkStatsMerge(mine, theirs)));
        if (code != 0)
        {
            throw new ArgumentException(Message(code), nameof(other));
        }

        return this;
    }

    internal static int Run(BulkStatistics? statistics, StatsRun call)
    {
        return statistics is null ? RunNull(call) : statistics.Run(call);
    }

    private static unsafe int RunNull(StatsRun call) => call(null);

    internal unsafe int Run(StatsRun call)
    {
        fixed (NativeLimit* l = limits)
        fixed (ulong* c = counts)
        fixed (uint* ids = groupIds)
        fixed (NativeSummary* g = groups)
        {
            var native = new NativeBulkStats
            {
                Size = Native.BulkStatsSize(),
                FirstRow = firstRow,
                Summary = summary,
                Limits = limits.Length == 0 ? null : l,
                LimitCount = (nuint)limits.Length,
                HistLow = histLow,
                HistHigh = histHigh,
                HistCounts = counts is null ? null : c,
                HistBins = (nuint)(counts?.Length ?? 0),
                HistBelow = histBelow,
                HistAbove = histAbove,
                GroupIds = groupIds is null ? null : ids,
                GroupIdCount = (nuint)(groupIds?.Length ?? 0),
                Groups = groups is null ? null : g,
                GroupCount = (nuint)(groups?.Length ?? 0),
            };
            int code = call(&native);
            if (code == 0)
            {
                summary = native.Summary;
                firstRow = native.FirstRow;
                histBelow = native.HistBelow;
                histAbove = native.HistAbove;
            }

            return code;
        }
    }
}
