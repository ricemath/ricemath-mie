package com.ricemath.mie;

import java.util.function.BiFunction;
import java.util.function.Function;

/** Checks of the measured overloads and the array propagation methods of every scoped function. */
public final class OverloadTest {
    private OverloadTest() {}

    private static void check(boolean success, String message) {
        if (!success) throw new AssertionError(message);
    }

    private static final Measured X = new Measured(0.3, 0.001);
    private static final MeasuredComplex M = new MeasuredComplex(new Measured(1.5, 0.002), new Measured(0.1, 0.003));
    private static final double[] XM_VALUES = {0.3, 1.5, 0.1};
    private static final double[] XM_DEVS = {0.001, 0.002, 0.003};

    private static void same(MeasuredResult a, MeasuredResult b, String name) {
        check(a.isAvailable() && b.isAvailable(), name + " available");
        check(a.value() == b.value() && a.stdDev() == b.stdDev(), name + " same value and deviation");
        check(java.util.Arrays.equals(a.gradient(), b.gradient()), name + " same gradient");
    }

    public static void main(String[] args) {
        // Cover every scoped method: the overload and the Propagate method agree.
        double[] u3 = {0.01, 0.0, 0.0};
        double[] v3 = {0.5, 0.55, 1.0};
        same(Mie.sizeParameter(new Measured(0.5, 0.01), Measured.exact(0.55), Measured.exact(1.0)),
            Mie.sizeParameterPropagate(v3, u3, null), "sizeParameter");
        same(Mie.radiusFromSizeParameter(new Measured(2.0, 0.01), Measured.exact(0.55), Measured.exact(1.0)),
            Mie.radiusFromSizeParameterPropagate(new double[] {2.0, 0.55, 1.0}, u3, null), "radiusFromSizeParameter");
        same(Mie.wavelengthFromSizeParameter(new Measured(2.0, 0.01), Measured.exact(0.5), Measured.exact(1.0)),
            Mie.wavelengthFromSizeParameterPropagate(new double[] {2.0, 0.5, 1.0}, u3, null), "wavelengthFromSizeParameter");
        same(Mie.crossSection(new Measured(2.0, 0.01), Measured.exact(0.5)),
            Mie.crossSectionPropagate(new double[] {2.0, 0.5}, new double[] {0.01, 0.0}, null), "crossSection");
        same(Mie.efficiencyFromCrossSection(new Measured(2.0, 0.01), Measured.exact(0.5)),
            Mie.efficiencyFromCrossSectionPropagate(new double[] {2.0, 0.5}, new double[] {0.01, 0.0}, null), "efficiencyFromCrossSection");
        same(Mie.massExtinctionCoefficient(new Measured(2.0, 0.01), Measured.exact(0.5), Measured.exact(1000.0)),
            Mie.massExtinctionCoefficientPropagate(new double[] {2.0, 0.5, 1000.0}, u3, null), "massExtinctionCoefficient");
        same(Mie.henyeyGreensteinPhase(new Measured(0.3, 0.01), new Measured(0.2, 0.01)),
            Mie.henyeyGreensteinPhasePropagate(new double[] {0.3, 0.2}, new double[] {0.01, 0.01}, null), "henyeyGreensteinPhase");
        same(Mie.henyeyGreensteinSample(new Measured(0.3, 0.01), new Measured(0.2, 0.01)),
            Mie.henyeyGreensteinSamplePropagate(new double[] {0.3, 0.2}, new double[] {0.01, 0.01}, null), "henyeyGreensteinSample");
        same(Mie.rayleighPhase(new Measured(0.2, 0.01)),
            Mie.rayleighPhasePropagate(new double[] {0.2}, new double[] {0.01}, null), "rayleighPhase");
        same(Mie.rayleighPhaseSample(new Measured(0.2, 0.01)),
            Mie.rayleighPhaseSamplePropagate(new double[] {0.2}, new double[] {0.01}, null), "rayleighPhaseSample");
        BiFunction<Measured, MeasuredComplex, MeasuredResult>[] over = overloads();
        @SuppressWarnings("unchecked")
        Function<double[][], MeasuredResult>[] arrays = new Function[] {
            a -> Mie.rayleighQScaPropagate(a[0], a[1], null), a -> Mie.rayleighQAbsPropagate(a[0], a[1], null),
            a -> Mie.rayleighQExtPropagate(a[0], a[1], null), a -> Mie.rayleighQBackPropagate(a[0], a[1], null),
            a -> Mie.rayleighQExtSecondOrderPropagate(a[0], a[1], null),
            a -> Mie.anomalousDiffractionQExtPropagate(a[0], a[1], null),
            a -> Mie.anomalousDiffractionQAbsPropagate(a[0], a[1], null)};
        for (int i = 0; i < over.length; i++) {
            same(over[i].apply(X, M), arrays[i].apply(new double[][] {XM_VALUES, XM_DEVS}), "x,m function " + i);
            // Preserve nominal bits.
            check(over[i].apply(X, M).value() == nominal(i), "nominal bits " + i);
            // Exact inputs give zero deviation.
            check(over[i].apply(Measured.exact(0.3), MeasuredComplex.exact(new Mie.Complex(1.5, 0.1))).stdDev() == 0.0,
                "exact " + i);
        }
        MeasuredResult[] ri = Mie.relativeIndex(M, new Measured(1.33, 0.01));
        Mie.Complex plain = Mie.relativeIndex(new Mie.Complex(1.5, 0.1), 1.33);
        check(ri.length == 2 && ri[0].value() == plain.re() && ri[1].value() == plain.im(), "relativeIndex bits");
        MeasuredResult[] ra = Mie.relativeIndexPropagate(new double[] {1.5, 0.1, 1.33}, new double[] {0.002, 0.003, 0.01}, null);
        same(ri[0], ra[0], "relativeIndex re");
        same(ri[1], ra[1], "relativeIndex im");
        // Propagate independent and linked inputs: variance = sum g_i g_j u_i u_j r_ij.
        double[] u = {0.01, 0.02, 0.0};
        double[][] r = {{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}};
        MeasuredResult indep = Mie.sizeParameterPropagate(v3, u, null);
        MeasuredResult identity = Mie.sizeParameterPropagate(v3, u, new double[][] {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}});
        check(indep.stdDev() == identity.stdDev(), "omitted correlation is the identity");
        MeasuredResult linked = Mie.sizeParameterPropagate(v3, u, r);
        double[] g = linked.gradient();
        double var = 0.0;
        for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) var += g[i] * g[j] * u[i] * u[j] * r[i][j];
        check(Math.abs(linked.stdDev() - Math.sqrt(var)) <= 1e-12 * Math.sqrt(var), "linked variance");
        // A wrongly shaped matrix and a bad matrix are rejected.
        try {
            Mie.sizeParameterPropagate(v3, u, new double[][] {{1.0}});
            check(false, "shape accepted");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.BAD_CORRELATION, "shape kind " + e.kind);
        }
        try {
            Mie.sizeParameterPropagate(v3, u, new double[][] {{1, 2, 0}, {2, 1, 0}, {0, 0, 1}});
            check(false, "bad matrix accepted");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.BAD_CORRELATION, "matrix kind " + e.kind);
        }
        // Proximity is a warning; an invalid nominal input is an error.
        MeasuredResult near = Mie.henyeyGreensteinPhase(new Measured(0.99, 0.01), new Measured(0.0, 0.0));
        check(near.isAvailable() && near.warnings().size() == 1 && near.warnings().get(0).kind() == 1
            && near.warnings().get(0).input().equals("g"), "near limit names g: " + near);
        try {
            Mie.henyeyGreensteinPhase(new Measured(1.5, 0.0), Measured.exact(0.0));
            check(false, "invalid nominal accepted");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.INVALID_INPUT && !e.reason.isEmpty() && !e.field.isEmpty(), "invalid " + e);
        }
        // Corner at the threshold: a seam within two deviations keeps a result with near_limit.
        MeasuredResult seam = Mie.henyeyGreensteinSample(new Measured(0.001, 0.0005), new Measured(0.5, 0.0));
        check(seam.isAvailable() && seam.warnings().size() == 1, "seam near_limit: " + seam);
        // Complete gradients across nearby seams: sampling gradient of the largest side.
        MeasuredResult both = Mie.henyeyGreensteinSamplePropagate(new double[] {0.0005, 0.5},
            new double[] {0.0004, 0.0}, new double[][] {{1, 0}, {0, 1}});
        check(both.isAvailable() && both.gradient().length == 2, "nearby seams gradient");
        // A single-output call with no usable output raises the binding exception.
        try {
            Mie.henyeyGreensteinSample(new Measured(0.5, 0.0), new Measured(0.0, 0.05));
            check(false, "unavailable output accepted");
        } catch (MieException e) {
            check(e.kind == MieException.Kind.UNAVAILABLE || e.kind == MieException.Kind.INVALID_INPUT, "kind " + e.kind);
        }
        System.out.println("overloads: measured overloads and array propagation agree");
    }

    @SuppressWarnings("unchecked")
    private static BiFunction<Measured, MeasuredComplex, MeasuredResult>[] overloads() {
        return new BiFunction[] {
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::rayleighQSca,
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::rayleighQAbs,
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::rayleighQExt,
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::rayleighQBack,
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::rayleighQExtSecondOrder,
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::anomalousDiffractionQExt,
            (BiFunction<Measured, MeasuredComplex, MeasuredResult>) Mie::anomalousDiffractionQAbs};
    }

    private static double nominal(int i) {
        Mie.Complex m = new Mie.Complex(1.5, 0.1);
        return switch (i) {
            case 0 -> Mie.rayleighQSca(0.3, m);
            case 1 -> Mie.rayleighQAbs(0.3, m);
            case 2 -> Mie.rayleighQExt(0.3, m);
            case 3 -> Mie.rayleighQBack(0.3, m);
            case 4 -> Mie.rayleighQExtSecondOrder(0.3, m);
            case 5 -> Mie.anomalousDiffractionQExt(0.3, m);
            default -> Mie.anomalousDiffractionQAbs(0.3, m);
        };
    }
}
