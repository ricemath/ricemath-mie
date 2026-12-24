package com.ricemath.mie;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Replays the uncertainty reference table through the measured overloads and the Propagate methods. */
public final class ReplayTest {
    private ReplayTest() {}

    private static void check(boolean success, String message) {
        if (!success) throw new AssertionError(message);
    }

    private static Measured[] measured(double[] v, double[] u) {
        Measured[] m = new Measured[v.length];
        for (int i = 0; i < v.length; i++) m[i] = new Measured(v[i], u[i]);
        return m;
    }

    private static MeasuredComplex complex(Measured[] m, int at) {
        return new MeasuredComplex(m[at], m[at + 1]);
    }

    private static MeasuredResult[] propagate(String name, double[] v, double[] u) {
        MeasuredResult r;
        switch (name) {
            case "size_parameter" -> r = Mie.sizeParameterPropagate(v, u, null);
            case "relative_index_re", "relative_index_im" -> { return Mie.relativeIndexPropagate(v, u, null); }
            case "rayleigh_phase" -> r = Mie.rayleighPhasePropagate(v, u, null);
            case "henyey_greenstein_phase" -> r = Mie.henyeyGreensteinPhasePropagate(v, u, null);
            case "henyey_greenstein_sample" -> r = Mie.henyeyGreensteinSamplePropagate(v, u, null);
            case "rayleigh_phase_sample" -> r = Mie.rayleighPhaseSamplePropagate(v, u, null);
            case "anomalous_diffraction_q_ext" -> r = Mie.anomalousDiffractionQExtPropagate(v, u, null);
            case "anomalous_diffraction_q_abs" -> r = Mie.anomalousDiffractionQAbsPropagate(v, u, null);
            case "cross_section" -> r = Mie.crossSectionPropagate(v, u, null);
            case "radius_from_size_parameter" -> r = Mie.radiusFromSizeParameterPropagate(v, u, null);
            case "wavelength_from_size_parameter" -> r = Mie.wavelengthFromSizeParameterPropagate(v, u, null);
            case "efficiency_from_cross_section" -> r = Mie.efficiencyFromCrossSectionPropagate(v, u, null);
            case "mass_extinction_coefficient" -> r = Mie.massExtinctionCoefficientPropagate(v, u, null);
            case "rayleigh_q_sca" -> r = Mie.rayleighQScaPropagate(v, u, null);
            case "rayleigh_q_abs" -> r = Mie.rayleighQAbsPropagate(v, u, null);
            case "rayleigh_q_ext" -> r = Mie.rayleighQExtPropagate(v, u, null);
            case "rayleigh_q_back" -> r = Mie.rayleighQBackPropagate(v, u, null);
            case "rayleigh_q_ext_second_order" -> r = Mie.rayleighQExtSecondOrderPropagate(v, u, null);
            default -> throw new AssertionError("unknown function " + name);
        }
        return new MeasuredResult[] {r};
    }

    private static MeasuredResult[] overload(String name, double[] v, double[] u) {
        Measured[] m = measured(v, u);
        MeasuredResult r;
        switch (name) {
            case "size_parameter" -> r = Mie.sizeParameter(m[0], m[1], m[2]);
            case "relative_index_re", "relative_index_im" -> { return Mie.relativeIndex(complex(m, 0), m[2]); }
            case "rayleigh_phase" -> r = Mie.rayleighPhase(m[0]);
            case "henyey_greenstein_phase" -> r = Mie.henyeyGreensteinPhase(m[0], m[1]);
            case "henyey_greenstein_sample" -> r = Mie.henyeyGreensteinSample(m[0], m[1]);
            case "rayleigh_phase_sample" -> r = Mie.rayleighPhaseSample(m[0]);
            case "anomalous_diffraction_q_ext" -> r = Mie.anomalousDiffractionQExt(m[0], complex(m, 1));
            case "anomalous_diffraction_q_abs" -> r = Mie.anomalousDiffractionQAbs(m[0], complex(m, 1));
            case "cross_section" -> r = Mie.crossSection(m[0], m[1]);
            case "radius_from_size_parameter" -> r = Mie.radiusFromSizeParameter(m[0], m[1], m[2]);
            case "wavelength_from_size_parameter" -> r = Mie.wavelengthFromSizeParameter(m[0], m[1], m[2]);
            case "efficiency_from_cross_section" -> r = Mie.efficiencyFromCrossSection(m[0], m[1]);
            case "mass_extinction_coefficient" -> r = Mie.massExtinctionCoefficient(m[0], m[1], m[2]);
            case "rayleigh_q_sca" -> r = Mie.rayleighQSca(m[0], complex(m, 1));
            case "rayleigh_q_abs" -> r = Mie.rayleighQAbs(m[0], complex(m, 1));
            case "rayleigh_q_ext" -> r = Mie.rayleighQExt(m[0], complex(m, 1));
            case "rayleigh_q_back" -> r = Mie.rayleighQBack(m[0], complex(m, 1));
            case "rayleigh_q_ext_second_order" -> r = Mie.rayleighQExtSecondOrder(m[0], complex(m, 1));
            default -> throw new AssertionError("unknown function " + name);
        }
        return new MeasuredResult[] {r};
    }

    /** Replay every row of the table.
     * @param args the path of the reference table
     * @throws Exception if the table cannot be read
     */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.isEmpty() || line.startsWith("#")) continue;
            String[] f = line.split("\t");
            double[] v = Arrays.stream(f[1].split(";")).mapToDouble(Double::parseDouble).toArray();
            int index = Integer.parseInt(f[2]);
            double want = Double.parseDouble(f[3]);
            double[] u = new double[v.length];
            for (int i = 0; i < v.length; i++) u[i] = 0.01 * Math.abs(v[i]);
            for (int form = 0; form < 2; form++) {
                MeasuredResult[] r = form == 0 ? overload(f[0], v, u) : propagate(f[0], v, u);
                MeasuredResult result = f[0].equals("relative_index_im") ? r[1] : r[0];
                check(result.isAvailable(), line + " available");
                double[] g = result.gradient();
                check(Math.abs(g[index] - want) <= 1e-9 * Math.max(Math.abs(want), 1e-12),
                    line + " gradient " + g[index]);
                double var = 0.0;
                for (int i = 0; i < g.length; i++) var += g[i] * g[i] * u[i] * u[i];
                check(Math.abs(result.stdDev() - Math.sqrt(var)) <= 1e-9 * Math.max(Math.sqrt(var), 1e-300),
                    line + " stdDev " + result.stdDev());
                check(Double.isFinite(result.value()), line + " value");
            }
            rows++;
        }
        check(rows > 40, "rows " + rows);
        System.out.println("replay: " + rows + " reference rows agree through overloads and Propagate");
    }
}
