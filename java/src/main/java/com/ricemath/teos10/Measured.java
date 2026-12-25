package com.ricemath.teos10;

/**
 * A number with a standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Makes a measured number.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @throws Teos10Exception with kind INVALID_STD_DEV when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0.0) {
            throw new Teos10Exception(ErrorKind.INVALID_STD_DEV, -1, null, null, null, null, stdDev,
                    "stdDev", "stdDev must be finite and not negative");
        }
    }

    /**
     * Makes a number with no uncertainty.
     *
     * @param x the value
     * @return the number with stdDev 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
