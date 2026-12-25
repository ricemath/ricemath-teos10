package com.ricemath.teos10;

import java.util.Arrays;
import java.util.List;

/**
 * One output of a propagation call. Reading the value or the standard deviation of an
 * unavailable output throws {@link Teos10Exception} with the reason.
 *
 * @param value the value
 * @param stdDev the standard deviation
 * @param gradient the derivatives of the output with respect to each input
 * @param warnings the warnings of the output
 * @param available false when the output cannot be given
 * @param reason the reason when the output is not available, else an empty text
 */
public record Result(double value, double stdDev, double[] gradient, List<String> warnings,
        boolean available, String reason) {
    /**
     * Makes a result and copies its arrays.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the gradient, or null
     * @param warnings the warnings
     * @param available false when the output cannot be given
     * @param reason the reason when not available
     */
    public Result {
        gradient = gradient == null ? new double[0] : gradient.clone();
        warnings = List.copyOf(warnings);
        reason = reason == null ? "" : reason;
    }

    private void need() {
        if (!available) {
            throw new Teos10Exception(ErrorKind.STD_DEV_UNAVAILABLE, -1, null, null, null, null, null,
                    "", reason);
        }
    }

    /**
     * Returns the value.
     *
     * @return the value
     * @throws Teos10Exception when the output is not available
     */
    @Override
    public double value() {
        need();
        return value;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     * @throws Teos10Exception when the output is not available
     */
    @Override
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Returns a copy of the gradient.
     *
     * @return the gradient
     * @throws Teos10Exception when the output is not available
     */
    @Override
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    /**
     * Tells if the output can be read.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return available;
    }

    @Override
    public String toString() {
        if (!available) {
            return "Result[unavailable: " + reason + ", warnings=" + warnings + "]";
        }
        return "Result[value=" + value + ", stdDev=" + stdDev + ", gradient=" + Arrays.toString(gradient)
                + ", warnings=" + warnings + "]";
    }
}
