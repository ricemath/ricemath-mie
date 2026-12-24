package com.ricemath.mie;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Checks of the Measured records and the propagation binding. */
public final class UncertainTest {
    private UncertainTest() {}

    private static void check(boolean success, String message) {
        if (!success) throw new AssertionError(message);
    }

    private static MieException.Kind rejected(double dev) {
        try {
            new Measured(1.0, dev);
        } catch (MieException error) {
            check("std_dev".equals(error.field), "field " + error.field);
            return error.kind;
        }
        throw new AssertionError("accepted " + dev);
    }

    public static void main(String[] args) {
        // Construct measured and exact inputs.
        Measured m = new Measured(2.5, 0.0);
        check(m.value() == 2.5 && m.stdDev() == 0.0, "zero std_dev kept");
        check(new Measured(1.0, 0.25).stdDev() == 0.25, "std_dev kept");
        check(Measured.exact(3.0).equals(new Measured(3.0, 0.0)), "exact");
        // Reject invalid standard deviations.
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            check(rejected(bad) == MieException.Kind.BAD_STD_DEV, "kind " + bad);
        }
        // Preserve native propagation results (size_parameter = 2 pi r n / wavelength).
        String[] names = {"radius", "wavelength", "n_medium"};
        MeasuredResult r = Uncertain.propagate("size_parameter", names,
            new Measured(0.5, 0.01), new Measured(0.55, 0.0), Measured.exact(1.0));
        check(r.isAvailable() && r.warnings().isEmpty(), "available");
        double x = Mie.sizeParameter(0.5, 0.55, 1.0);
        check(r.value() == x, "value");
        double[] g = r.gradient();
        check(g.length == 3 && Math.abs(g[0] - x / 0.5) < 1e-12 && Math.abs(g[1] + x / 0.55) < 1e-12
            && Math.abs(g[2] - x) < 1e-12, "gradient order");
        check(Math.abs(r.stdDev() - Math.abs(g[0]) * 0.01) < 1e-12, "std_dev");
        // Native errors keep reason and name.
        try {
            Uncertain.propagate("size_parameter", names, new Measured(-1.0, 0.0),
                Measured.exact(0.55), Measured.exact(1.0));
            check(false, "no error");
        } catch (MieException error) {
            check(error.kind == MieException.Kind.INVALID_INPUT && !error.reason.isEmpty()
                && !error.field.isEmpty(), "native error " + error);
        }
        // Surface native warnings: one WARNING log record per call.
        List<LogRecord> records = new ArrayList<>();
        Logger logger = Logger.getLogger("com.ricemath.mie.Uncertain");
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) { records.add(record); }
            @Override public void flush() {}
            @Override public void close() {}
        };
        logger.addHandler(handler);
        MeasuredResult w = Uncertain.convert(1.0, 0.1, 1 + 256 * 2, new double[] {1.0, 2.0, 3.0}, names);
        logger.removeHandler(handler);
        check(w.isAvailable() && w.warnings().size() == 1, "warning kept");
        check(w.warnings().get(0).input().equals("wavelength") && w.warnings().get(0).kind() == 1, "warning input");
        check(w.toString().contains("wavelength"), "toString names input");
        check(records.size() == 1 && records.get(0).getLevel() == Level.WARNING, "one WARNING");
        // Unavailable output.
        MeasuredResult u = Uncertain.convert(Double.NaN, Double.NaN, 2 + 256 * 3, new double[3], names);
        check(!u.isAvailable(), "unavailable");
        try {
            u.value();
            check(false, "read of unavailable output");
        } catch (MieException error) {
            check(error.kind == MieException.Kind.UNAVAILABLE && error.field.equals("n_medium")
                && !error.reason.isEmpty(), "unavailable failure " + error);
        }
        System.out.println("uncertain: Measured records and propagation binding agree");
    }
}
