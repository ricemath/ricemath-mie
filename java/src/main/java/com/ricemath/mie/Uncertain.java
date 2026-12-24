package com.ricemath.mie;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.util.List;
import static java.lang.foreign.ValueLayout.*;

/** The shared binding to the C {@code _propagate} functions. */
public final class Uncertain {
    private static final System.Logger LOG = System.getLogger("com.ricemath.mie.Uncertain");

    private Uncertain() {}

    /**
     * Propagates independent measured inputs through one native function.
     *
     * @param function the C name without prefix and suffix, for example {@code size_parameter}
     * @param names the input names, one per real input, in call order
     * @param inputs the measured inputs, one per name
     * @return the result; check {@link MeasuredResult#isAvailable()} before reading it
     * @throws MieException when the native call fails
     */
    public static MeasuredResult propagate(String function, String[] names, Measured... inputs) {
        if (names.length != inputs.length) {
            throw new IllegalArgumentException("names and inputs differ in length");
        }
        int n = inputs.length;
        double[] values = new double[n];
        double[] devs = new double[n];
        for (int i = 0; i < n; i++) {
            values[i] = inputs[i].value();
            devs[i] = inputs[i].stdDev();
        }
        return propagateAll(function, names, 1, values, devs, null)[0];
    }

    /**
     * Propagates inputs with an optional correlation matrix through one native function.
     *
     * @param function the C name without prefix and suffix
     * @param names the input names, one per real input, in call order
     * @param outputs the number of outputs of the native function
     * @param values the input values, one per name
     * @param stdDevs the input standard deviations, one per name
     * @param correlation a square matrix with one row per input, or null for independent inputs
     * @return one result per output; check {@link MeasuredResult#isAvailable()} before reading
     * @throws MieException when the native call fails or the matrix has the wrong shape
     */
    public static MeasuredResult[] propagateAll(String function, String[] names, int outputs,
                                                double[] values, double[] stdDevs, double[][] correlation) {
        int n = names.length;
        if (values.length != n || stdDevs.length != n) {
            throw new IllegalArgumentException("names, values and stdDevs differ in length");
        }
        double[] flat = null;
        if (correlation != null) {
            flat = new double[n * n];
            boolean square = correlation.length == n;
            for (int i = 0; square && i < n; i++) {
                square = correlation[i] != null && correlation[i].length == n;
                if (square) System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
            if (!square) {
                throw new MieException(7, 0, 0, 0, 0, 0.0, 0.0, "correlation",
                    "correlation must be a square matrix with one row per input");
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outValue = arena.allocate(outputs * 8L, 8);
            MemorySegment outDev = arena.allocate(outputs * 8L, 8);
            MemorySegment outNote = arena.allocate(outputs * 4L, 4);
            MemorySegment grad = arena.allocate(Math.max(1, outputs * n) * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_" + function + "_propagate", new MemoryLayout[] {
                ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS},
                Native.array(arena, values), Native.array(arena, stdDevs),
                flat == null ? MemorySegment.NULL : Native.array(arena, flat),
                outValue, outDev, outNote, grad, detail);
            Native.check(status, detail);
            MeasuredResult[] results = new MeasuredResult[outputs];
            for (int k = 0; k < outputs; k++) {
                results[k] = convert(outValue.get(JAVA_DOUBLE, k * 8L), outDev.get(JAVA_DOUBLE, k * 8L),
                    outNote.get(JAVA_INT, k * 4L), grad.asSlice(k * n * 8L, n * 8L).toArray(JAVA_DOUBLE), names);
            }
            return results;
        }
    }

    /** Builds a result from native output fields and logs one WARNING when there is a warning. */
    static MeasuredResult convert(double value, double stdDev, int note, double[] gradient, String[] names) {
        int kind = note & 255;
        int position = (note >>> 8) - 1;
        String input = position >= 0 && position < names.length ? names[position] : "";
        String text = note == 0 ? "" : Native.noteText(note);
        if (kind == 2) {
            return new MeasuredResult(false, Double.NaN, Double.NaN, gradient, List.of(),
                new MieException(8, 0, 0, 0, 0, 0.0, 0.0, input, text));
        }
        if (kind == 0) return new MeasuredResult(true, value, stdDev, gradient, List.of(), null);
        MeasuredResult.Warning warning = new MeasuredResult.Warning(kind, input, text);
        LOG.log(System.Logger.Level.WARNING, "ricemath-mie: " + warning);
        return new MeasuredResult(true, value, stdDev, gradient, List.of(warning), null);
    }
}
