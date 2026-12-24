package com.ricemath.mie;

import java.util.Arrays;
import java.util.List;

/**
 * The result of a propagation call. Read the value, standard deviation and gradient only
 * when {@link #isAvailable()} is true; otherwise the readers throw the native failure.
 *
 * @param available false when the native library reports the output as unavailable
 * @param value the value
 * @param stdDev the standard deviation
 * @param gradient the partial derivatives, one per input in call order
 * @param warnings native warnings, in order; empty when there is none
 * @param failure the exception thrown on a read of an unavailable output, or null
 */
public record MeasuredResult(boolean available, double value, double stdDev, double[] gradient,
                             List<Warning> warnings, MieException failure) {
    /**
     * A native warning.
     *
     * @param kind the note kind: 1 near_limit
     * @param input the affected input name, or an empty text
     * @param text the native text
     */
    public record Warning(int kind, String input, String text) {
        @Override public String toString() {
            return (kind == 1 ? "near_limit" : "note " + kind) + " " + input + ": " + text;
        }
    }

    /** Tells whether the output can be read.
     * @return true when value, standard deviation and gradient can be read */
    public boolean isAvailable() { return available; }

    private void require() { if (!available) throw failure; }

    /** Reads the value.
     * @return the value
     * @throws MieException when the output is unavailable */
    @Override public double value() { require(); return value; }

    /** Reads the standard deviation.
     * @return the standard deviation
     * @throws MieException when the output is unavailable */
    @Override public double stdDev() { require(); return stdDev; }

    /** Reads the gradient.
     * @return a copy of the gradient
     * @throws MieException when the output is unavailable */
    @Override public double[] gradient() { require(); return gradient.clone(); }

    @Override public String toString() {
        return (available ? "value=" + value + ", stdDev=" + stdDev + ", gradient="
            + Arrays.toString(gradient) : "unavailable " + failure.field + ": " + failure.reason)
            + (warnings.isEmpty() ? "" : ", warnings=" + warnings);
    }
}
