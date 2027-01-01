package com.ricemath.teos10;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;

/** The bulk call: one call into the C library for a whole column of data. */
public final class Bulk {
    /** Status of a row with its value. */
    public static final int STATUS_OK = 0;
    /** Status of a row with an invalid input. */
    public static final int STATUS_INVALID_INPUT = 1;
    /** Status of a row without a finite value. */
    public static final int STATUS_NO_VALUE = 2;
    /** Status of a row whose iteration did not converge. */
    public static final int STATUS_NO_CONVERGENCE = 3;

    private static final MethodHandle FUNCTION_ID = Native.handleLong("rm_teos10_bulk_function_id");
    private static final MethodHandle OUTPUT_COUNT = Native.handle("rm_teos10_bulk_output_count", "i");
    private static final MethodHandle INPUT_COUNT = Native.handle("rm_teos10_bulk_input_count", "i");
    private static final MethodHandle CALL = Native.handle("rm_teos10_bulk_call", "inpnpnp");

    private Bulk() {
    }

    /**
     * Returns the number of result columns of a bulk function.
     *
     * @param name the plain function name, in snake case
     * @return the result count, or -1 for an unknown name
     */
    public static int outputCount(String name) {
        try (Arena arena = Arena.ofConfined()) {
            long id = (long) FUNCTION_ID.invoke(arena.allocateFrom(name, StandardCharsets.UTF_8));
            return id < 0 ? -1 : (int) OUTPUT_COUNT.invoke((int) id);
        } catch (RuntimeException e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    /**
     * Runs the plain function {@code name} for every row with one call of the C library. A column
     * of length 1 is used for every row. The number of rows is {@code out.length}. A bad row has
     * NaN in {@code out} and its code in {@code status}; a good row has 0.
     *
     * @param name the name of the plain function, in snake case
     * @param inputs one column for each input of the function
     * @param out the result column
     * @param status the status code of each row; same length as {@code out}
     * @throws IllegalArgumentException when the name is unknown or the columns do not fit
     */
    public static void call(String name, double[][] inputs, double[] out, int[] status) {
        int rows = out.length;
        if (status.length != rows) {
            throw new IllegalArgumentException("status has " + status.length + " rows, out has " + rows);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment cName = arena.allocateFrom(name, StandardCharsets.UTF_8);
            long id = (long) FUNCTION_ID.invoke(cName);
            if (id < 0) {
                throw new IllegalArgumentException("unknown bulk function " + name);
            }
            int wanted = (int) INPUT_COUNT.invoke((int) id);
            if (wanted != inputs.length) {
                throw new IllegalArgumentException(name + " has " + wanted + " inputs, got " + inputs.length);
            }
            MemorySegment in = arena.allocate(8L * Math.max(1, wanted), 8);
            for (int k = 0; k < wanted; k++) {
                double[] col = inputs[k];
                if (col.length != rows && col.length != 1) {
                    throw new IllegalArgumentException("column " + k + " has " + col.length + " rows");
                }
                MemorySegment seg = arena.allocate(8L * Math.max(1, rows), 8);
                for (int i = 0; i < rows; i++) {
                    seg.setAtIndex(ValueLayout.JAVA_DOUBLE, i, col.length == 1 ? col[0] : col[i]);
                }
                in.setAtIndex(ValueLayout.ADDRESS, k, seg);
            }
            MemorySegment res = arena.allocate(8L * Math.max(1, rows), 8);
            MemorySegment outs = arena.allocate(8L, 8);
            outs.set(ValueLayout.ADDRESS, 0L, res);
            MemorySegment st = arena.allocate(4L * Math.max(1, rows), 4);
            int code = (int) CALL.invoke((int) id, (long) rows, in, (long) wanted, outs, 1L, st);
            if (code != 0) {
                throw new IllegalArgumentException("bulk call failed with code " + code);
            }
            for (int i = 0; i < rows; i++) {
                out[i] = res.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
                status[i] = st.getAtIndex(ValueLayout.JAVA_INT, i);
            }
        } catch (IllegalArgumentException e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    /**
     * The second form of {@link #call}: it runs the function for every row (the same rules) and also
     * returns the statistics that {@code options} asks for. The C library calculates the statistics.
     * The present method {@link #call} does not change. A bad call throws and writes nothing.
     *
     * @param name the name of the plain function, in snake case
     * @param inputs one column for each input of the function
     * @param out the result column
     * @param status the status code of each row; same length as {@code out}
     * @param options the statistics to calculate; {@link BulkOptions#NONE} for the summary only
     * @return the statistics of the rows of this call
     * @throws IllegalArgumentException when the name is unknown, the columns do not fit or the options are bad
     */
    public static BulkStatistics callWithStats(String name, double[][] inputs, double[] out, int[] status,
            BulkOptions options) {
        int rows = out.length;
        if (status.length != rows) {
            throw new IllegalArgumentException("status has " + status.length + " rows, out has " + rows);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment cName = arena.allocateFrom(name, StandardCharsets.UTF_8);
            long id = (long) FUNCTION_ID.invoke(cName);
            if (id < 0) {
                throw new IllegalArgumentException("unknown bulk function " + name);
            }
            int wanted = (int) INPUT_COUNT.invoke((int) id);
            if (wanted != inputs.length) {
                throw new IllegalArgumentException(name + " has " + wanted + " inputs, got " + inputs.length);
            }
            MemorySegment in = arena.allocate(8L * Math.max(1, wanted), 8);
            for (int k = 0; k < wanted; k++) {
                double[] col = inputs[k];
                if (col.length != rows && col.length != 1) {
                    throw new IllegalArgumentException("column " + k + " has " + col.length + " rows");
                }
                MemorySegment seg = arena.allocate(8L * Math.max(1, rows), 8);
                for (int i = 0; i < rows; i++) {
                    seg.setAtIndex(ValueLayout.JAVA_DOUBLE, i, col.length == 1 ? col[0] : col[i]);
                }
                in.setAtIndex(ValueLayout.ADDRESS, k, seg);
            }
            MemorySegment res = arena.allocate(8L * Math.max(1, rows), 8);
            MemorySegment outs = arena.allocate(8L, 8);
            outs.set(ValueLayout.ADDRESS, 0L, res);
            MemorySegment st = arena.allocate(4L * Math.max(1, rows), 4);
            BulkStatistics.Limit[] limits = new BulkStatistics.Limit[options.limits().length];
            for (int i = 0; i < limits.length; i++) {
                limits[i] = new BulkStatistics.Limit(options.limits()[i], 0L, 0L);
            }
            BulkStatistics.Histogram hist = options.histBins() > 0
                    ? new BulkStatistics.Histogram(options.histLow(), options.histHigh(),
                            new long[options.histBins()], 0L, 0L)
                    : null;
            BulkStatistics.Summary[] groups = new BulkStatistics.Summary[options.groups() == null
                    ? 0 : options.groupCount()];
            java.util.Arrays.fill(groups, new BulkStatistics.Summary(0L, 0L, 0.0, 0.0, 0L, 0.0, 0L, 0.0));
            BulkStatistics start = new BulkStatistics(options.firstRow(),
                    new BulkStatistics.Summary(0L, 0L, 0.0, 0.0, 0L, 0.0, 0L, 0.0), limits, hist, groups);
            MemorySegment acc = start.toNative(arena, options.groups());
            int code = (int) BulkStatistics.CALL.invoke((int) id, (long) rows, in, (long) wanted, outs, 1L, st, acc);
            if (code != 0) {
                throw new IllegalArgumentException("bulk call failed with code " + code);
            }
            for (int i = 0; i < rows; i++) {
                out[i] = res.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
                status[i] = st.getAtIndex(ValueLayout.JAVA_INT, i);
            }
            return BulkStatistics.fromNative(acc);
        } catch (IllegalArgumentException e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }
}
