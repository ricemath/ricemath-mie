package com.ricemath.mie;

/**
 * A complex input with a standard deviation for each part.
 *
 * @param re the real part
 * @param im the imaginary part
 */
public record MeasuredComplex(Measured re, Measured im) {
    /**
     * An exact complex input.
     *
     * @param value the value
     * @return the value with both standard deviations zero
     */
    public static MeasuredComplex exact(Mie.Complex value) {
        return new MeasuredComplex(Measured.exact(value.re()), Measured.exact(value.im()));
    }
}
