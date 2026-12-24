package com.ricemath.mie;

import java.lang.reflect.Method;

/** Compatibility checks: plain double and float calls compile without casts and keep their types and errors. */
public final class CompatTest {
    private CompatTest() {}

    private static void check(boolean success, String message) {
        if (!success) throw new AssertionError(message);
    }

    private static Method method(String name, Class<?>... types) throws NoSuchMethodException {
        return Mie.class.getMethod(name, types);
    }

    /** Run the checks.
     * @param args unused
     * @throws Exception if a method is missing
     */
    public static void main(String[] args) throws Exception {
        // Plain double and float calls compile with no cast; the result type follows the argument type.
        double xd = Mie.sizeParameter(0.5, 0.55, 1.0);
        float xf = Mie.sizeParameter(0.5f, 0.55f, 1.0f);
        check(Math.abs(xd - xf) <= 1e-6 * xd, "float near double");
        double qd = Mie.qExt(xd, new Mie.Complex(1.33, 0.0));
        float qf = Mie.qExt(xf, new Mie.ComplexF32(1.33f, 0.0f));
        check(Math.abs(qd - qf) <= 1e-4 * qd, "qExt float near double");
        double rd = Mie.rayleighQSca(0.1, new Mie.Complex(1.5, 0.01));
        float rf = Mie.rayleighQSca(0.1f, new Mie.ComplexF32(1.5f, 0.01f));
        check(Math.abs(rd - rf) <= 1e-4 * rd, "rayleighQSca float near double");
        double hd = Mie.henyeyGreensteinPhase(0.7, 0.2);
        float hf = Mie.henyeyGreensteinPhase(0.7f, 0.2f);
        check(Math.abs(hd - hf) <= 1e-5 * hd, "henyeyGreensteinPhase float near double");
        // The plain result bits do not depend on the measured path.
        check(Mie.sizeParameter(0.5, 0.55, 1.0) == xd, "plain call repeats the same bits");
        check(Mie.sizeParameter(new Measured(0.5, 0.01), Measured.exact(0.55), Measured.exact(1.0)).value() == xd,
            "measured nominal equals plain bits");
        // Plain signatures and result types are unchanged.
        check(method("sizeParameter", double.class, double.class, double.class).getReturnType() == double.class, "d");
        check(method("sizeParameter", float.class, float.class, float.class).getReturnType() == float.class, "f");
        check(method("qExt", double.class, Mie.Complex.class).getReturnType() == double.class, "qExt d");
        check(method("qExt", float.class, Mie.ComplexF32.class).getReturnType() == float.class, "qExt f");
        check(method("crossSection", double.class, double.class).getReturnType() == double.class, "crossSection d");
        check(method("crossSection", float.class, float.class).getReturnType() == float.class, "crossSection f");
        check(method("rayleighQExt", double.class, Mie.Complex.class).getReturnType() == double.class, "rq d");
        check(method("rayleighQExt", float.class, Mie.ComplexF32.class).getReturnType() == float.class, "rq f");
        check(method("henyeyGreensteinSample", double.class, double.class).getReturnType() == double.class, "hs d");
        check(method("henyeyGreensteinSample", float.class, float.class).getReturnType() == float.class, "hs f");
        // The plain error is unchanged: reason, field and kind.
        try {
            Mie.qExt(0.0, new Mie.Complex(1.33, 0.0));
            check(false, "no error");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.INVALID_INPUT && e.field.equals("x")
                && e.reason.equals("must be finite and between 2^-20 and 1e4"), "plain error " + e);
        }
        try {
            Mie.qExt(0.0f, new Mie.ComplexF32(1.33f, 0.0f));
            check(false, "no float error");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.INVALID_INPUT && e.field.equals("x"), "float error " + e);
        }
        // Public failures of the measured path name the reason and the input.
        try {
            Mie.sizeParameter(new Measured(-1.0, 0.0), Measured.exact(0.55), Measured.exact(1.0));
            check(false, "no measured error");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.INVALID_INPUT && !e.reason.isEmpty() && e.field.equals("radius"),
                "measured error " + e);
        }
        try {
            Mie.rayleighQSca(new Measured(0.3, 0.0), MeasuredComplex.exact(new Mie.Complex(-1.0, 0.0)));
            check(false, "no complex error");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.INVALID_INPUT && !e.reason.isEmpty() && !e.field.isEmpty(),
                "complex error " + e);
        }
        // A corner of the input range gives the result with near_limit, not an error.
        MeasuredResult near = Mie.henyeyGreensteinPhase(new Measured(0.99, 0.01), Measured.exact(0.0));
        check(near.isAvailable() && near.warnings().size() == 1 && near.warnings().get(0).kind() == 1
            && near.warnings().get(0).input().equals("g"), "near_limit " + near);
        MeasuredResult corner = Mie.henyeyGreensteinSample(Measured.exact(0.5), new Measured(0.995, 0.005));
        check(corner.isAvailable() && corner.warnings().get(0).input().equals("u"), "near_limit u " + corner);
        // An unavailable output cannot be read silently.
        MeasuredResult none = Uncertain.convert(Double.NaN, Double.NaN, 2 + 256, new double[1],
            new String[] {"x"});
        check(!none.isAvailable(), "unavailable");
        try {
            none.stdDev();
            check(false, "silent read");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.UNAVAILABLE && !e.reason.isEmpty(), "unavailable " + e);
        }
        System.out.println("compat: plain double and float calls unchanged");
    }
}
