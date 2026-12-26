package com.ricemath.teos10;

/**
 * The options value of {@link Bulk#callWithStats}. The default value asks for the summary only. The
 * statistics describe the results of the formula, not the uncertainty of the inputs.
 *
 * @param limits the rows below each limit and at or above it are counted; may be empty
 * @param histLow the low edge of the histogram (included); used when {@code histBins} is more than 0
 * @param histHigh the high edge of the histogram (excluded)
 * @param histBins the number of equal bins; 0 for no histogram
 * @param groups the group number (0, 1, 2, ...) of each row of the whole file, or null for no groups
 * @param groupCount the number of groups; used when {@code groups} is not null
 * @param firstRow the row number of row 0 of this call in the whole file
 */
public record BulkOptions(double[] limits, double histLow, double histHigh, int histBins, int[] groups,
        int groupCount, long firstRow) {
    /** Options that ask for the summary only. */
    public static final BulkOptions NONE = new BulkOptions(new double[0], 0.0, 0.0, 0, null, 0, 0L);

    /**
     * Returns the same options with these limits.
     *
     * @param newLimits the limits
     * @return the new options
     */
    public BulkOptions withLimits(double... newLimits) {
        return new BulkOptions(newLimits.clone(), histLow, histHigh, histBins, groups, groupCount, firstRow);
    }

    /**
     * Returns the same options with a histogram.
     *
     * @param low the low edge (included)
     * @param high the high edge (excluded)
     * @param bins the number of bins
     * @return the new options
     */
    public BulkOptions withHistogram(double low, double high, int bins) {
        return new BulkOptions(limits, low, high, bins, groups, groupCount, firstRow);
    }

    /**
     * Returns the same options with groups.
     *
     * @param ids the group number of each row of the whole file
     * @param count the number of groups
     * @return the new options
     */
    public BulkOptions withGroups(int[] ids, int count) {
        return new BulkOptions(limits, histLow, histHigh, histBins, ids.clone(), count, firstRow);
    }

    /**
     * Returns the same options with the row number of row 0.
     *
     * @param row the row number of row 0 in the whole file
     * @return the new options
     */
    public BulkOptions withFirstRow(long row) {
        return new BulkOptions(limits, histLow, histHigh, histBins, groups, groupCount, row);
    }
}
