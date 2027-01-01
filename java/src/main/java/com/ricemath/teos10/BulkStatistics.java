package com.ricemath.teos10;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;

/**
 * The statistics of one or more bulk calls, with named fields and {@link #merge}. The C library
 * counts and merges; no statistic is calculated in Java.
 *
 * @param firstRow the row number after the last row of the calls
 * @param summary the summary of all rows
 * @param limits the counts of each limit
 * @param histogram the histogram, or null
 * @param groups one summary for each group
 */
public record BulkStatistics(long firstRow, Summary summary, Limit[] limits, Histogram histogram,
        Summary[] groups) {
    /** The error code of the C library for parts that do not match. */
    private static final int MISMATCH = 11;
    private static final long SUMMARY = 64L;
    private static final long LIMIT = 24L;
    private static final long STRUCT = 176L;
    private static final MethodHandle SIZE = Native.handleSize("rm_teos10_bulk_stats_size");
    private static final MethodHandle SUMMARY_MERGE = Native.handle("rm_teos10_bulk_summary_merge", "pp");
    private static final MethodHandle MERGE = Native.handle("rm_teos10_bulk_stats_merge", "pp");
    static final MethodHandle CALL = Native.handle("rm_teos10_bulk_call_stats", "inpnpnpp");

    /**
     * The summary of the valid rows. A failed row is counted in {@code failed} and left out of every
     * other field. The smallest and largest values are valid when {@code count} is more than 0.
     *
     * @param count the rows with a finite value
     * @param failed the failed rows
     * @param mean the mean (0 when no row is valid)
     * @param m2 the sum of the squares of the differences from the mean
     * @param minRow the row number of the smallest value
     * @param min the smallest value
     * @param maxRow the row number of the largest value
     * @param max the largest value
     */
    public record Summary(long count, long failed, double mean, double m2, long minRow, double min,
            long maxRow, double max) {
        /**
         * Returns the sample variance.
         *
         * @return the sample variance, or NaN for fewer than two values
         */
        public double variance() {
            return count > 1 ? m2 / (count - 1) : Double.NaN;
        }

        /**
         * Returns the summary of these rows joined with another summary.
         *
         * @param other the summary of the other part
         * @return a new summary; both input summaries retain their values
         * @throws IllegalArgumentException when the C library rejects the merge
         */
        public Summary merge(Summary other) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment a = arena.allocate(SUMMARY, 8);
                MemorySegment b = arena.allocate(SUMMARY, 8);
                putSummary(a, 0L, this);
                putSummary(b, 0L, other);
                int code = (int) SUMMARY_MERGE.invoke(a, b);
                if (code != 0) {
                    throw new IllegalArgumentException("summary merge failed with code " + code);
                }
                return getSummary(a, 0L);
            } catch (RuntimeException e) {
                throw e;
            } catch (Throwable thrown) {
                throw Native.unexpected(thrown);
            }
        }
    }

    /**
     * The valid rows below a limit and at the limit or above it.
     *
     * @param limit the limit
     * @param below the rows below the limit
     * @param atOrAbove the rows at the limit or above
     */
    public record Limit(double limit, long below, long atOrAbove) {
    }

    /**
     * The counts of equal bins from {@code low} (included) to {@code high} (excluded).
     *
     * @param low the low edge
     * @param high the high edge
     * @param counts the count of each bin
     * @param below the rows below the low edge
     * @param above the rows at the high edge or above
     */
    public record Histogram(double low, double high, long[] counts, long below, long above) {
    }

    static void checkSize() {
        try {
            if ((long) SIZE.invoke() != STRUCT) {
                throw new IllegalStateException("unexpected size of the C statistics structure");
            }
        } catch (RuntimeException e) {
            throw e;
        } catch (Throwable t) {
            throw Native.unexpected(t);
        }
    }

    private static void putSummary(MemorySegment s, long at, Summary v) {
        s.set(ValueLayout.JAVA_LONG, at, v.count());
        s.set(ValueLayout.JAVA_LONG, at + 8, v.failed());
        s.set(ValueLayout.JAVA_DOUBLE, at + 16, v.mean());
        s.set(ValueLayout.JAVA_DOUBLE, at + 24, v.m2());
        s.set(ValueLayout.JAVA_LONG, at + 32, v.minRow());
        s.set(ValueLayout.JAVA_DOUBLE, at + 40, v.min());
        s.set(ValueLayout.JAVA_LONG, at + 48, v.maxRow());
        s.set(ValueLayout.JAVA_DOUBLE, at + 56, v.max());
    }

    private static Summary getSummary(MemorySegment s, long at) {
        return new Summary(s.get(ValueLayout.JAVA_LONG, at), s.get(ValueLayout.JAVA_LONG, at + 8),
                s.get(ValueLayout.JAVA_DOUBLE, at + 16), s.get(ValueLayout.JAVA_DOUBLE, at + 24),
                s.get(ValueLayout.JAVA_LONG, at + 32), s.get(ValueLayout.JAVA_DOUBLE, at + 40),
                s.get(ValueLayout.JAVA_LONG, at + 48), s.get(ValueLayout.JAVA_DOUBLE, at + 56));
    }

    /** Writes this value into a new C structure; {@code ids} are the group numbers of the rows. */
    MemorySegment toNative(Arena arena, int[] ids) {
        checkSize();
        MemorySegment s = arena.allocate(STRUCT, 8);
        s.set(ValueLayout.JAVA_LONG, 0L, STRUCT);
        s.set(ValueLayout.JAVA_LONG, 8L, firstRow);
        putSummary(s, 16L, summary);
        if (limits.length > 0) {
            MemorySegment l = arena.allocate(LIMIT * limits.length, 8);
            for (int i = 0; i < limits.length; i++) {
                l.set(ValueLayout.JAVA_DOUBLE, i * LIMIT, limits[i].limit());
                l.set(ValueLayout.JAVA_LONG, i * LIMIT + 8, limits[i].below());
                l.set(ValueLayout.JAVA_LONG, i * LIMIT + 16, limits[i].atOrAbove());
            }
            s.set(ValueLayout.ADDRESS, 80L, l);
            s.set(ValueLayout.JAVA_LONG, 88L, (long) limits.length);
        }
        if (histogram != null) {
            MemorySegment c = arena.allocate(8L * histogram.counts().length, 8);
            for (int i = 0; i < histogram.counts().length; i++) {
                c.setAtIndex(ValueLayout.JAVA_LONG, i, histogram.counts()[i]);
            }
            s.set(ValueLayout.JAVA_DOUBLE, 96L, histogram.low());
            s.set(ValueLayout.JAVA_DOUBLE, 104L, histogram.high());
            s.set(ValueLayout.ADDRESS, 112L, c);
            s.set(ValueLayout.JAVA_LONG, 120L, (long) histogram.counts().length);
            s.set(ValueLayout.JAVA_LONG, 128L, histogram.below());
            s.set(ValueLayout.JAVA_LONG, 136L, histogram.above());
        }
        if (ids != null && ids.length > 0) {
            MemorySegment g = arena.allocate(4L * ids.length, 4);
            for (int i = 0; i < ids.length; i++) {
                g.setAtIndex(ValueLayout.JAVA_INT, i, ids[i]);
            }
            s.set(ValueLayout.ADDRESS, 144L, g);
            s.set(ValueLayout.JAVA_LONG, 152L, (long) ids.length);
        }
        if (groups.length > 0) {
            MemorySegment g = arena.allocate(SUMMARY * groups.length, 8);
            for (int i = 0; i < groups.length; i++) {
                putSummary(g, i * SUMMARY, groups[i]);
            }
            s.set(ValueLayout.ADDRESS, 160L, g);
            s.set(ValueLayout.JAVA_LONG, 168L, (long) groups.length);
        }
        return s;
    }

    /** Reads a C structure that {@link #toNative} made (the arrays keep their places). */
    @SuppressWarnings("restricted")
    static BulkStatistics fromNative(MemorySegment s) {
        long nl = s.get(ValueLayout.JAVA_LONG, 88L);
        Limit[] ls = new Limit[(int) nl];
        if (nl > 0) {
            MemorySegment l = s.get(ValueLayout.ADDRESS, 80L).reinterpret(LIMIT * nl);
            for (int i = 0; i < nl; i++) {
                ls[i] = new Limit(l.get(ValueLayout.JAVA_DOUBLE, i * LIMIT),
                        l.get(ValueLayout.JAVA_LONG, i * LIMIT + 8), l.get(ValueLayout.JAVA_LONG, i * LIMIT + 16));
            }
        }
        Histogram h = null;
        long bins = s.get(ValueLayout.JAVA_LONG, 120L);
        if (bins > 0 && s.get(ValueLayout.ADDRESS, 112L).address() != 0L) {
            MemorySegment c = s.get(ValueLayout.ADDRESS, 112L).reinterpret(8L * bins);
            long[] counts = new long[(int) bins];
            for (int i = 0; i < bins; i++) {
                counts[i] = c.getAtIndex(ValueLayout.JAVA_LONG, i);
            }
            h = new Histogram(s.get(ValueLayout.JAVA_DOUBLE, 96L), s.get(ValueLayout.JAVA_DOUBLE, 104L), counts,
                    s.get(ValueLayout.JAVA_LONG, 128L), s.get(ValueLayout.JAVA_LONG, 136L));
        }
        long ng = s.get(ValueLayout.JAVA_LONG, 168L);
        Summary[] gs = new Summary[(int) ng];
        if (ng > 0) {
            MemorySegment g = s.get(ValueLayout.ADDRESS, 160L).reinterpret(SUMMARY * ng);
            for (int i = 0; i < ng; i++) {
                gs[i] = getSummary(g, i * SUMMARY);
            }
        }
        return new BulkStatistics(s.get(ValueLayout.JAVA_LONG, 8L), getSummary(s, 16L), ls, h, gs);
    }

    /**
     * Joins these statistics with {@code other} (the merge of two parts of a split run). The C
     * library merges. Both must have the same limits, histogram and number of groups. The value of
     * {@code firstRow} is the one of this object.
     *
     * @param other the statistics of the other part
     * @return the statistics of the joined input
     * @throws IllegalArgumentException when the parts do not match
     */
    public BulkStatistics merge(BulkStatistics other) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment a = toNative(arena, null);
            MemorySegment b = other.toNative(arena, null);
            int code = (int) MERGE.invoke(a, b);
            if (code == MISMATCH) {
                throw new IllegalArgumentException("the statistics do not match");
            }
            if (code != 0) {
                throw new IllegalArgumentException("statistics merge failed with code " + code);
            }
            BulkStatistics merged = fromNative(a);
            return new BulkStatistics(firstRow, merged.summary, merged.limits, merged.histogram, merged.groups);
        } catch (RuntimeException e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }
}
