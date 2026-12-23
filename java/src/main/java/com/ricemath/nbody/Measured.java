package com.ricemath.nbody;

/**
 * A number with a standard deviation, in the unit of the number.
 *
 * <p>For a temperature the standard deviation is a difference. A standard deviation of 0 is an
 * exact input.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws NBodyException of kind {@link ErrorKind#BAD_STD_DEV} when stdDev is negative,
     *     infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new NBodyException(ErrorKind.BAD_STD_DEV, "std_dev",
                "std_dev is negative, infinite or NaN");
        }
    }

    /**
     * Makes an exact input (standard deviation 0).
     *
     * @param x the value
     * @return the measured number
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
