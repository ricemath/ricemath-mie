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
        try (Arena arena = Arena.ofConfined()) {
            double[] values = new double[n];
            double[] devs = new double[n];
            for (int i = 0; i < n; i++) {
                values[i] = inputs[i].value();
                devs[i] = inputs[i].stdDev();
            }
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment grad = arena.allocate(Math.max(1, n) * 8L, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_" + function + "_propagate", new MemoryLayout[] {
                ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS},
                Native.array(arena, values), Native.array(arena, devs), MemorySegment.NULL,
                out, out.asSlice(8, 8), out.asSlice(16, 4), grad, detail);
            Native.check(status, detail);
            return convert(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8), out.get(JAVA_INT, 16),
                grad.asSlice(0, n * 8L).toArray(JAVA_DOUBLE), names);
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
