package com.ricemath.mie;

/**
 * A value with its standard deviation.
 *
 * @param value the measured value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation.
     * @throws MieException of kind BAD_STD_DEV when it is negative, infinite or NaN */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new MieException(6, 16, 0, 0, 0, 0.0, stdDev,
                "std_dev", "standard deviation must be finite and not negative");
        }
    }

    /**
     * An exact input.
     *
     * @param x the value
     * @return the value with standard deviation zero
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
