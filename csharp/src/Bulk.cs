using System.Runtime.InteropServices;

namespace RiceMath.Teos10;

internal static partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_teos10_bulk_function_id", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial long BulkFunctionId(string name);

    [LibraryImport(Library, EntryPoint = "rm_teos10_bulk_input_count")]
    internal static partial int BulkInputCount(uint function);

    // The plain call is this call with a null statistics pointer: the same bits as rm_teos10_bulk_call.
    [LibraryImport(Library, EntryPoint = "rm_teos10_bulk_call_stats")]
    internal static unsafe partial int BulkCall(uint function, nuint rows, [In] nint[] inputs, nuint inputCount,
        [In] nint[] outputs, nuint outputCount, [Out] int[] status, NativeBulkStats* stats);
}

/// <summary>The bulk call: one call into the C library for a whole column of data.</summary>
public static class Bulk
{
    /// <summary>Status of a row with its value.</summary>
    public const int StatusOk = 0;

    /// <summary>Status of a row with an invalid input.</summary>
    public const int StatusInvalidInput = 1;

    /// <summary>Status of a row without a finite value.</summary>
    public const int StatusNoValue = 2;

    /// <summary>Status of a row whose iteration did not converge.</summary>
    public const int StatusNoConvergence = 3;

    /// <summary>
    /// Runs the plain function <paramref name="name"/> for every row with one call of the C library.
    /// A column of length 1 is used for every row. The number of rows is the length of
    /// <paramref name="result"/>. A bad row has NaN in <paramref name="result"/> and its code in
    /// <paramref name="status"/>; a good row has 0. A bad call throws and writes nothing.
    /// </summary>
    /// <param name="name">The name of the plain function, in snake case.</param>
    /// <param name="inputs">One column for each input of the function.</param>
    /// <param name="result">The result column.</param>
    /// <param name="status">The status code of each row; same length as the result.</param>
    public static void Call(string name, double[][] inputs, double[] result, int[] status)
    {
        Call(name, inputs, result, status, null);
    }

    /// <summary>
    /// Like <see cref="Call(string, double[][], double[], int[])"/>, and the C library adds the rows to
    /// <paramref name="statistics"/> (named parameter <c>statistics</c>). With null it is the plain call.
    /// A bad call throws and records nothing.
    /// </summary>
    /// <param name="name">The name of the plain function, in snake case.</param>
    /// <param name="inputs">One column for each input of the function.</param>
    /// <param name="result">The result column.</param>
    /// <param name="status">The status code of each row; same length as the result.</param>
    /// <param name="statistics">The statistics to go on with, or null.</param>
    public static unsafe void Call(string name, double[][] inputs, double[] result, int[] status,
        BulkStatistics? statistics)
    {
        int rows = result.Length;
        ArgumentOutOfRangeException.ThrowIfNotEqual(status.Length, rows);
        long id = Native.BulkFunctionId(name);
        if (id < 0)
        {
            throw new ArgumentException("unknown bulk function " + name, nameof(name));
        }

        int wanted = Native.BulkInputCount((uint)id);
        if (wanted != inputs.Length)
        {
            throw new ArgumentException($"{name} has {wanted} inputs, got {inputs.Length}", nameof(inputs));
        }

        var columns = new double[wanted][];
        for (int k = 0; k < wanted; k++)
        {
            double[] col = inputs[k];
            if (col.Length != rows && col.Length != 1)
            {
                throw new ArgumentException($"column {k} has {col.Length} rows, not {rows}", nameof(inputs));
            }

            columns[k] = col.Length == rows ? col : Enumerable.Repeat(col[0], rows).ToArray();
        }

        var handles = new List<GCHandle>();
        try
        {
            var pointers = new nint[wanted];
            for (int k = 0; k < wanted; k++)
            {
                handles.Add(GCHandle.Alloc(columns[k], GCHandleType.Pinned));
                pointers[k] = handles[^1].AddrOfPinnedObject();
            }

            double[] output = new double[rows];
            handles.Add(GCHandle.Alloc(output, GCHandleType.Pinned));
            nint[] outputs = [handles[^1].AddrOfPinnedObject()];
            int code = statistics is null
                ? Native.BulkCall((uint)id, (nuint)rows, pointers, (nuint)wanted, outputs, 1, status, null)
                : statistics.Run(stats => Native.BulkCall((uint)id, (nuint)rows, pointers, (nuint)wanted, outputs, 1, status, stats));
            if (code != 0)
            {
                throw new ArgumentException(BulkStatistics.Message(code));
            }

            output.CopyTo(result, 0);
        }
        finally
        {
            foreach (GCHandle h in handles)
            {
                h.Free();
            }
        }
    }
}
