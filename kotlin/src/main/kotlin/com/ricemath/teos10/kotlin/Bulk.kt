// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
// Change the generator or the Java sources, then run the generator again.

package com.ricemath.teos10.kotlin

import com.ricemath.teos10.Bulk as JavaBulk

/** Bulk calls: one call of the C library for a whole column of rows. */
object Bulk {
    /** Status of a row that is good. */
    const val STATUS_OK: Int = 0

    /**
     * Runs the plain function `name` for every row.
     *
     * C library functions: `rm_teos10_bulk_function_id`, `rm_teos10_bulk_input_count`,
     * `rm_teos10_bulk_call`.
     *
     * @param name the name of the plain function, in snake case
     * @param inputs one column for each input of the function
     * @param out the result column; its length is the number of rows
     * @param status the status code of each row; same length as `out`
     * @throws IllegalArgumentException when the name is unknown
     *     or the columns do not fit
     */
    @JvmStatic
    fun call(name: String, inputs: Array<DoubleArray>, out: DoubleArray, status: IntArray) {
        JavaBulk.call(name, inputs, out, status)
    }

    /**
     * Runs the function for every row and returns the statistics of the C library.
     *
     * C library functions: `rm_teos10_bulk_stats_size`,
     * `rm_teos10_bulk_call_stats`,
     * `rm_teos10_bulk_stats_merge`.
     *
     * @param name the name of the plain function, in snake case
     * @param inputs one column for each input of the function
     * @param out the result column; its length is the number of rows
     * @param status the status code of each row; same length as `out`
     * @param options the statistics to calculate; the summary only by default
     * @return the statistics of the rows of this call
     * @throws IllegalArgumentException when the name is unknown,
     *     the columns do not fit or the options are bad
     */
    @JvmStatic
    fun callWithStats(
        name: String,
        inputs: Array<DoubleArray>,
        out: DoubleArray,
        status: IntArray,
        options: BulkOptions = BulkOptions.NONE,
    ): BulkStatistics =
        JavaBulk.callWithStats(name, inputs, out, status, options)
}
