package com.ricemath.mie;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** Mie scattering by a homogeneous sphere. All methods use call-local native memory. */
public final class Mie {
    private Mie() {}

    /** A double precision complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex(double re, double im) {}

    /** A single precision complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record ComplexF32(float re, float im) {}

    /** Get the native library version.
     * @return version string
     */
    public static String version() { return Native.version(); }

    /** Decode a C error code, for interoperability with existing C callers.
     * @param code encoded C error
     * @return the error kind
     */
    public static MieException.Kind errorKind(int code) { return Native.errorKind(code); }

    /** Get the native name for a C error kind.
     * @param code encoded C error
     * @return native kind name
     */
    public static String errorKindName(int code) { return Native.errorKindName(code); }

    private static long scratchLength(double x) {
        if (!Double.isFinite(x) || x < 0x1p-20 || x > 1e4) return 0;
        return workLen(x);
    }
    private static long scratchLength(float x) {
        if (!Float.isFinite(x) || x < 0x1p-20f || x > 1e4f) return 0;
        return workLen(x);
    }
    private static double max(double[] xs) {
        double result = 0;
        for (double x : xs) result = Math.max(result, x);
        return result;
    }
    private static float max(float[] xs) {
        float result = 0;
        for (float x : xs) result = Math.max(result, x);
        return result;
    }

    /** Number of terms of the series for size parameter x.
     * @param x input x
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long terms(double x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_terms", new MemoryLayout[] {JAVA_DOUBLE, ADDRESS, ADDRESS}, x, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Number of terms of the series for size parameter x.
     * @param x input x
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long terms(float x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_terms_f32", new MemoryLayout[] {JAVA_FLOAT, ADDRESS, ADDRESS}, x, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Length of the work buffer for size parameter x.
     * @param x input x
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long workLen(double x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_work_len", new MemoryLayout[] {JAVA_DOUBLE, ADDRESS, ADDRESS}, x, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Length of the work buffer for size parameter x.
     * @param x input x
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long workLen(float x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_work_len_f32", new MemoryLayout[] {JAVA_FLOAT, ADDRESS, ADDRESS}, x, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Mie coefficients a_n, b_n; out gets n_max.
     * @param x input x
     * @param m input m
     * @param a interleaved real/imaginary output pairs
     * @param b interleaved real/imaginary output pairs
     * @return number of coefficients written
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long coefficients(double x, Complex m, double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            if ((b.length & 1) != 0) throw new IllegalArgumentException("b must have interleaved real/imaginary pairs");
            if ((a.length & 1) != 0) throw new IllegalArgumentException("a must have interleaved real/imaginary pairs");
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment aMemory = Native.array(arena, a);
            MemorySegment bMemory = Native.array(arena, b);
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_coefficients", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, aMemory, (long) a.length / 2, bMemory, (long) b.length / 2, out, detail);
            Native.check(status, detail);
            MemorySegment.copy(aMemory, JAVA_DOUBLE, 0, a, 0, a.length);
            MemorySegment.copy(bMemory, JAVA_DOUBLE, 0, b, 0, b.length);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Mie coefficients a_n, b_n; out gets n_max.
     * @param x input x
     * @param m input m
     * @param a interleaved real/imaginary output pairs
     * @param b interleaved real/imaginary output pairs
     * @return number of coefficients written
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long coefficients(float x, ComplexF32 m, float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            if ((b.length & 1) != 0) throw new IllegalArgumentException("b must have interleaved real/imaginary pairs");
            if ((a.length & 1) != 0) throw new IllegalArgumentException("a must have interleaved real/imaginary pairs");
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment aMemory = Native.array(arena, a);
            MemorySegment bMemory = Native.array(arena, b);
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_coefficients_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, aMemory, (long) a.length / 2, bMemory, (long) b.length / 2, out, detail);
            Native.check(status, detail);
            MemorySegment.copy(aMemory, JAVA_FLOAT, 0, a, 0, a.length);
            MemorySegment.copy(bMemory, JAVA_FLOAT, 0, b, 0, b.length);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Size parameter from radius, wavelength and medium index.
     * @param radius input radius
     * @param wavelength input wavelength
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double sizeParameter(double radius, double wavelength, double nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_size_parameter", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, radius, wavelength, nMedium, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Size parameter from radius, wavelength and medium index.
     * @param radius input radius
     * @param wavelength input wavelength
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float sizeParameter(float radius, float wavelength, float nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_size_parameter_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, radius, wavelength, nMedium, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Relative refractive index of a particle in a medium.
     * @param m input m
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static Complex relativeIndex(Complex m, double nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(Native.COMPLEX);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_relative_index", new MemoryLayout[] {Native.COMPLEX, JAVA_DOUBLE, ADDRESS, ADDRESS}, mMemory, nMedium, out, detail);
            Native.check(status, detail);
            return new Complex(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }

    /** Relative refractive index of a particle in a medium.
     * @param m input m
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static ComplexF32 relativeIndex(ComplexF32 m, float nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(Native.COMPLEX_F32);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_relative_index_f32", new MemoryLayout[] {Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, ADDRESS}, mMemory, nMedium, out, detail);
            Native.check(status, detail);
            return new ComplexF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }

    /** Cross section from an efficiency and a radius.
     * @param q input q
     * @param radius input radius
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double crossSection(double q, double radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_cross_section", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, q, radius, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Cross section from an efficiency and a radius.
     * @param q input q
     * @param radius input radius
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float crossSection(float q, float radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_cross_section_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, q, radius, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh scattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighQSca(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_sca", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh scattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighQSca(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_sca_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh absorption efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighQAbs(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_abs", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh absorption efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighQAbs(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_abs_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh extinction efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighQExt(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_ext", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh extinction efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighQExt(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_ext_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Extinction efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double qExt(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_ext", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Extinction efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float qExt(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_ext_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Scattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double qSca(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_sca", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Scattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float qSca(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_sca_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Absorption efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double qAbs(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_abs", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Absorption efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float qAbs(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_abs_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Mean scattering cosine.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double asymmetry(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_asymmetry", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Mean scattering cosine.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float asymmetry(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_asymmetry_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Radiation pressure efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double qPr(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_pr", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Radiation pressure efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float qPr(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_pr_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Backscattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double qBack(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_back", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Backscattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float qBack(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_back_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Perpendicular complex scattering amplitude at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static Complex amplitudeS1(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_amplitude_s1", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return new Complex(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }

    /** Perpendicular complex scattering amplitude at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static ComplexF32 amplitudeS1(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX_F32);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_amplitude_s1_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return new ComplexF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }

    /** Parallel complex scattering amplitude at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static Complex amplitudeS2(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_amplitude_s2", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return new Complex(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }

    /** Parallel complex scattering amplitude at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static ComplexF32 amplitudeS2(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX_F32);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_amplitude_s2_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return new ComplexF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }

    /** Mueller intensity element S11 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double muellerS11(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s11", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Mueller intensity element S11 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float muellerS11(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s11_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Mueller element S12 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double muellerS12(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s12", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Mueller element S12 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float muellerS12(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s12_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Mueller element S33 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double muellerS33(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s33", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Mueller element S33 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float muellerS33(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s33_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Mueller element S34 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double muellerS34(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s34", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Mueller element S34 at cosine mu.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float muellerS34(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mueller_s34_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Phase function at cosine mu, with integral 1 over the sphere.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double phaseFunction(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_phase_function", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Phase function at cosine mu, with integral 1 over the sphere.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float phaseFunction(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_phase_function_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Degree of linear polarization, positive perpendicular to the scattering plane.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double linearPolarization(double x, Complex m, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_linear_polarization", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Degree of linear polarization, positive perpendicular to the scattering plane.
     * @param x input x
     * @param m input m
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float linearPolarization(float x, ComplexF32 m, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_linear_polarization_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, JAVA_FLOAT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, mu, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Internal field coefficients c_n, d_n; out gets n_max.
     * @param x input x
     * @param m input m
     * @param a interleaved real/imaginary output pairs
     * @param b interleaved real/imaginary output pairs
     * @return number of coefficients written
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long internalCoefficients(double x, Complex m, double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            if ((b.length & 1) != 0) throw new IllegalArgumentException("b must have interleaved real/imaginary pairs");
            if ((a.length & 1) != 0) throw new IllegalArgumentException("a must have interleaved real/imaginary pairs");
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment aMemory = Native.array(arena, a);
            MemorySegment bMemory = Native.array(arena, b);
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_internal_coefficients", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, aMemory, (long) a.length / 2, bMemory, (long) b.length / 2, out, detail);
            Native.check(status, detail);
            MemorySegment.copy(aMemory, JAVA_DOUBLE, 0, a, 0, a.length);
            MemorySegment.copy(bMemory, JAVA_DOUBLE, 0, b, 0, b.length);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Internal field coefficients c_n, d_n; out gets n_max.
     * @param x input x
     * @param m input m
     * @param a interleaved real/imaginary output pairs
     * @param b interleaved real/imaginary output pairs
     * @return number of coefficients written
     * @throws MieException if the native calculation rejects the inputs
     */
    public static long internalCoefficients(float x, ComplexF32 m, float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            if ((b.length & 1) != 0) throw new IllegalArgumentException("b must have interleaved real/imaginary pairs");
            if ((a.length & 1) != 0) throw new IllegalArgumentException("a must have interleaved real/imaginary pairs");
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment aMemory = Native.array(arena, a);
            MemorySegment bMemory = Native.array(arena, b);
            MemorySegment out = arena.allocate(JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_internal_coefficients_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, aMemory, (long) a.length / 2, bMemory, (long) b.length / 2, out, detail);
            Native.check(status, detail);
            MemorySegment.copy(aMemory, JAVA_FLOAT, 0, a, 0, a.length);
            MemorySegment.copy(bMemory, JAVA_FLOAT, 0, b, 0, b.length);
            return out.get(JAVA_LONG, 0);
        }
    }

    /** Forward complex scattering amplitude.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static Complex forwardAmplitude(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_forward_amplitude", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return new Complex(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }

    /** Forward complex scattering amplitude.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static ComplexF32 forwardAmplitude(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX_F32);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_forward_amplitude_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return new ComplexF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }

    /** Backward complex scattering amplitude.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static Complex backAmplitude(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_back_amplitude", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return new Complex(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }

    /** Backward complex scattering amplitude.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static ComplexF32 backAmplitude(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(Native.COMPLEX_F32);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_back_amplitude_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return new ComplexF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }

    /** Extinction efficiency from the optical theorem.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double qExtOpticalTheorem(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_ext_optical_theorem", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Extinction efficiency from the optical theorem.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float qExtOpticalTheorem(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_q_ext_optical_theorem_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Lidar ratio, extinction over backscatter.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double lidarRatio(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_lidar_ratio", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Lidar ratio, extinction over backscatter.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float lidarRatio(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_lidar_ratio_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Single scattering albedo.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double singleScatteringAlbedo(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_single_scattering_albedo", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Single scattering albedo.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float singleScatteringAlbedo(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(x);
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_single_scattering_albedo_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, x, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Extinction efficiency in the anomalous diffraction approximation.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double anomalousDiffractionQExt(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_anomalous_diffraction_q_ext", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Extinction efficiency in the anomalous diffraction approximation.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float anomalousDiffractionQExt(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_anomalous_diffraction_q_ext_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Absorption efficiency in the anomalous diffraction approximation.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double anomalousDiffractionQAbs(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_anomalous_diffraction_q_abs", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Absorption efficiency in the anomalous diffraction approximation.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float anomalousDiffractionQAbs(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_anomalous_diffraction_q_abs_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Weighted mean extinction efficiency over the sizes xs.
     * @param xs input xs
     * @param weights input weights
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double meanQExt(double[] xs, double[] weights, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xsMemory = Native.array(arena, xs);
            MemorySegment weightsMemory = Native.array(arena, weights);
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(max(xs));
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mean_q_ext", new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, xsMemory, (long) xs.length, weightsMemory, (long) weights.length, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Weighted mean extinction efficiency over the sizes xs.
     * @param xs input xs
     * @param weights input weights
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float meanQExt(float[] xs, float[] weights, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xsMemory = Native.array(arena, xs);
            MemorySegment weightsMemory = Native.array(arena, weights);
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(max(xs));
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mean_q_ext_f32", new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, xsMemory, (long) xs.length, weightsMemory, (long) weights.length, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Weighted mean scattering efficiency over the sizes xs.
     * @param xs input xs
     * @param weights input weights
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double meanQSca(double[] xs, double[] weights, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xsMemory = Native.array(arena, xs);
            MemorySegment weightsMemory = Native.array(arena, weights);
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(max(xs));
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mean_q_sca", new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, xsMemory, (long) xs.length, weightsMemory, (long) weights.length, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Weighted mean scattering efficiency over the sizes xs.
     * @param xs input xs
     * @param weights input weights
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float meanQSca(float[] xs, float[] weights, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xsMemory = Native.array(arena, xs);
            MemorySegment weightsMemory = Native.array(arena, weights);
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(max(xs));
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mean_q_sca_f32", new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, xsMemory, (long) xs.length, weightsMemory, (long) weights.length, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Weighted mean absorption efficiency over the sizes xs.
     * @param xs input xs
     * @param weights input weights
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double meanQAbs(double[] xs, double[] weights, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xsMemory = Native.array(arena, xs);
            MemorySegment weightsMemory = Native.array(arena, weights);
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            long workCount = scratchLength(max(xs));
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX.byteSize(), Native.COMPLEX.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mean_q_abs", new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, Native.COMPLEX, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, xsMemory, (long) xs.length, weightsMemory, (long) weights.length, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Weighted mean absorption efficiency over the sizes xs.
     * @param xs input xs
     * @param weights input weights
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float meanQAbs(float[] xs, float[] weights, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xsMemory = Native.array(arena, xs);
            MemorySegment weightsMemory = Native.array(arena, weights);
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            long workCount = scratchLength(max(xs));
            MemorySegment work = arena.allocate(Math.max(1, workCount) * Native.COMPLEX_F32.byteSize(), Native.COMPLEX_F32.byteAlignment());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mean_q_abs_f32", new MemoryLayout[] {ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, Native.COMPLEX_F32, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS}, xsMemory, (long) xs.length, weightsMemory, (long) weights.length, mMemory, work, workCount, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Henyey-Greenstein phase function at cosine mu for asymmetry g.
     * @param g input g
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double henyeyGreensteinPhase(double g, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_henyey_greenstein_phase", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, g, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Henyey-Greenstein phase function at cosine mu for asymmetry g.
     * @param g input g
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float henyeyGreensteinPhase(float g, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_henyey_greenstein_phase_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, g, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Henyey-Greenstein scattering cosine sampled from u for asymmetry g.
     * @param g input g
     * @param u input u
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double henyeyGreensteinSample(double g, double u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_henyey_greenstein_sample", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, g, u, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Henyey-Greenstein scattering cosine sampled from u for asymmetry g.
     * @param g input g
     * @param u input u
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float henyeyGreensteinSample(float g, float u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_henyey_greenstein_sample_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, g, u, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh phase function at cosine mu.
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighPhase(double mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_phase", new MemoryLayout[] {JAVA_DOUBLE, ADDRESS, ADDRESS}, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh phase function at cosine mu.
     * @param mu input mu
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighPhase(float mu) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_phase_f32", new MemoryLayout[] {JAVA_FLOAT, ADDRESS, ADDRESS}, mu, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh scattering cosine sampled from u.
     * @param u input u
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighPhaseSample(double u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_phase_sample", new MemoryLayout[] {JAVA_DOUBLE, ADDRESS, ADDRESS}, u, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh scattering cosine sampled from u.
     * @param u input u
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighPhaseSample(float u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_phase_sample_f32", new MemoryLayout[] {JAVA_FLOAT, ADDRESS, ADDRESS}, u, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Radius from size parameter, wavelength and medium index.
     * @param x input x
     * @param wavelength input wavelength
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double radiusFromSizeParameter(double x, double wavelength, double nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_radius_from_size_parameter", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, x, wavelength, nMedium, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Radius from size parameter, wavelength and medium index.
     * @param x input x
     * @param wavelength input wavelength
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float radiusFromSizeParameter(float x, float wavelength, float nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_radius_from_size_parameter_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, x, wavelength, nMedium, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Wavelength from size parameter, radius and medium index.
     * @param x input x
     * @param radius input radius
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double wavelengthFromSizeParameter(double x, double radius, double nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_wavelength_from_size_parameter", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, x, radius, nMedium, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Wavelength from size parameter, radius and medium index.
     * @param x input x
     * @param radius input radius
     * @param nMedium input nMedium
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float wavelengthFromSizeParameter(float x, float radius, float nMedium) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_wavelength_from_size_parameter_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, x, radius, nMedium, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Efficiency from a cross section and a radius.
     * @param c input c
     * @param radius input radius
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double efficiencyFromCrossSection(double c, double radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_efficiency_from_cross_section", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, c, radius, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Efficiency from a cross section and a radius.
     * @param c input c
     * @param radius input radius
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float efficiencyFromCrossSection(float c, float radius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_efficiency_from_cross_section_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, c, radius, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Mass extinction coefficient from efficiency, radius and density.
     * @param qExt input qExt
     * @param radius input radius
     * @param density input density
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double massExtinctionCoefficient(double qExt, double radius, double density) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mass_extinction_coefficient", new MemoryLayout[] {JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS}, qExt, radius, density, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Mass extinction coefficient from efficiency, radius and density.
     * @param qExt input qExt
     * @param radius input radius
     * @param density input density
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float massExtinctionCoefficient(float qExt, float radius, float density) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_mass_extinction_coefficient_f32", new MemoryLayout[] {JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS}, qExt, radius, density, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh backscattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighQBack(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_back", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh backscattering efficiency.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighQBack(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_back_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    /** Rayleigh extinction efficiency with the second-order term.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static double rayleighQExtSecondOrder(double x, Complex m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX);
            mMemory.set(JAVA_DOUBLE, 0, m.re());
            mMemory.set(JAVA_DOUBLE, 8, m.im());
            MemorySegment out = arena.allocate(JAVA_DOUBLE);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_ext_second_order", new MemoryLayout[] {JAVA_DOUBLE, Native.COMPLEX, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }

    /** Rayleigh extinction efficiency with the second-order term.
     * @param x input x
     * @param m input m
     * @return the calculated value
     * @throws MieException if the native calculation rejects the inputs
     */
    public static float rayleighQExtSecondOrder(float x, ComplexF32 m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment mMemory = arena.allocate(Native.COMPLEX_F32);
            mMemory.set(JAVA_FLOAT, 0, m.re());
            mMemory.set(JAVA_FLOAT, 4, m.im());
            MemorySegment out = arena.allocate(JAVA_FLOAT);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = Native.invoke("rm_mie_rayleigh_q_ext_second_order_f32", new MemoryLayout[] {JAVA_FLOAT, Native.COMPLEX_F32, ADDRESS, ADDRESS}, x, mMemory, out, detail);
            Native.check(status, detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    private static final String[] X_M = {"x", "m_re", "m_im"};

    private static MeasuredResult xm(String function, Measured x, MeasuredComplex m) {
        return Uncertain.propagate(function, X_M, x, m.re(), m.im());
    }

    private static MeasuredResult one(String function, String[] names, double[] values, double[] stdDevs,
                                      double[][] correlation) {
        return Uncertain.propagateAll(function, names, 1, values, stdDevs, correlation)[0];
    }

    /** Size parameter with uncertainty.
     * @param radius measured radius
     * @param wavelength measured wavelength
     * @param nMedium measured medium index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult sizeParameter(Measured radius, Measured wavelength, Measured nMedium) {
        return Uncertain.propagate("size_parameter", SIZE_NAMES, radius, wavelength, nMedium);
    }

    private static final String[] SIZE_NAMES = {"radius", "wavelength", "n_medium"};

    /** Size parameter from arrays: inputs radius, wavelength, n_medium.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult sizeParameterPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("size_parameter", SIZE_NAMES, values, stdDevs, correlation);
    }

    /** Relative index with uncertainty; the two results are the real and imaginary parts.
     * @param m measured particle index
     * @param nMedium measured medium index
     * @return the real and the imaginary result
     * @throws MieException if the native calculation rejects the inputs or every output is unavailable */
    public static MeasuredResult[] relativeIndex(MeasuredComplex m, Measured nMedium) {
        return relativeIndexPropagate(new double[] {m.re().value(), m.im().value(), nMedium.value()},
            new double[] {m.re().stdDev(), m.im().stdDev(), nMedium.stdDev()}, null);
    }

    /** Relative index from arrays: inputs m_re, m_im, n_medium; two results (real, imaginary).
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the real and the imaginary result
     * @throws MieException if the native calculation rejects the inputs or every output is unavailable */
    public static MeasuredResult[] relativeIndexPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Uncertain.propagateAll("relative_index", new String[] {"m_re", "m_im", "n_medium"}, 2,
            values, stdDevs, correlation);
    }

    /** Cross section with uncertainty.
     * @param q measured efficiency
     * @param radius measured radius
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult crossSection(Measured q, Measured radius) {
        return Uncertain.propagate("cross_section", Q_RADIUS, q, radius);
    }

    private static final String[] Q_RADIUS = {"q", "radius"};

    /** Cross section from arrays: inputs q, radius.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult crossSectionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("cross_section", Q_RADIUS, values, stdDevs, correlation);
    }

    private static final String[] X_WAVELENGTH_N = {"x", "wavelength", "n_medium"};

    /** Radius from size parameter with uncertainty.
     * @param x measured size parameter
     * @param wavelength measured wavelength
     * @param nMedium measured medium index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult radiusFromSizeParameter(Measured x, Measured wavelength, Measured nMedium) {
        return Uncertain.propagate("radius_from_size_parameter", X_WAVELENGTH_N, x, wavelength, nMedium);
    }

    /** Radius from size parameter, from arrays: inputs x, wavelength, n_medium.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult radiusFromSizeParameterPropagate(double[] values, double[] stdDevs,
                                                                  double[][] correlation) {
        return one("radius_from_size_parameter", X_WAVELENGTH_N, values, stdDevs, correlation);
    }

    private static final String[] X_RADIUS_N = {"x", "radius", "n_medium"};

    /** Wavelength from size parameter with uncertainty.
     * @param x measured size parameter
     * @param radius measured radius
     * @param nMedium measured medium index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult wavelengthFromSizeParameter(Measured x, Measured radius, Measured nMedium) {
        return Uncertain.propagate("wavelength_from_size_parameter", X_RADIUS_N, x, radius, nMedium);
    }

    /** Wavelength from size parameter, from arrays: inputs x, radius, n_medium.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult wavelengthFromSizeParameterPropagate(double[] values, double[] stdDevs,
                                                                      double[][] correlation) {
        return one("wavelength_from_size_parameter", X_RADIUS_N, values, stdDevs, correlation);
    }

    private static final String[] C_RADIUS = {"c", "radius"};

    /** Efficiency from cross section with uncertainty.
     * @param c measured cross section
     * @param radius measured radius
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult efficiencyFromCrossSection(Measured c, Measured radius) {
        return Uncertain.propagate("efficiency_from_cross_section", C_RADIUS, c, radius);
    }

    /** Efficiency from cross section, from arrays: inputs c, radius.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult efficiencyFromCrossSectionPropagate(double[] values, double[] stdDevs,
                                                                     double[][] correlation) {
        return one("efficiency_from_cross_section", C_RADIUS, values, stdDevs, correlation);
    }

    private static final String[] MASS_NAMES = {"q_ext", "radius", "density"};

    /** Mass extinction coefficient with uncertainty.
     * @param qExt measured extinction efficiency
     * @param radius measured radius
     * @param density measured density
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult massExtinctionCoefficient(Measured qExt, Measured radius, Measured density) {
        return Uncertain.propagate("mass_extinction_coefficient", MASS_NAMES, qExt, radius, density);
    }

    /** Mass extinction coefficient from arrays: inputs q_ext, radius, density.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult massExtinctionCoefficientPropagate(double[] values, double[] stdDevs,
                                                                    double[][] correlation) {
        return one("mass_extinction_coefficient", MASS_NAMES, values, stdDevs, correlation);
    }

    /** Rayleigh scattering efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQSca(Measured x, MeasuredComplex m) { return xm("rayleigh_q_sca", x, m); }

    /** Rayleigh scattering efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQScaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("rayleigh_q_sca", X_M, values, stdDevs, correlation);
    }

    /** Rayleigh absorption efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQAbs(Measured x, MeasuredComplex m) { return xm("rayleigh_q_abs", x, m); }

    /** Rayleigh absorption efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQAbsPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("rayleigh_q_abs", X_M, values, stdDevs, correlation);
    }

    /** Rayleigh extinction efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQExt(Measured x, MeasuredComplex m) { return xm("rayleigh_q_ext", x, m); }

    /** Rayleigh extinction efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQExtPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("rayleigh_q_ext", X_M, values, stdDevs, correlation);
    }

    /** Rayleigh backscattering efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQBack(Measured x, MeasuredComplex m) { return xm("rayleigh_q_back", x, m); }

    /** Rayleigh backscattering efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQBackPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("rayleigh_q_back", X_M, values, stdDevs, correlation);
    }

    /** Second-order Rayleigh extinction efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQExtSecondOrder(Measured x, MeasuredComplex m) {
        return xm("rayleigh_q_ext_second_order", x, m);
    }

    /** Second-order Rayleigh extinction efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighQExtSecondOrderPropagate(double[] values, double[] stdDevs,
                                                                  double[][] correlation) {
        return one("rayleigh_q_ext_second_order", X_M, values, stdDevs, correlation);
    }

    /** Anomalous diffraction extinction efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult anomalousDiffractionQExt(Measured x, MeasuredComplex m) {
        return xm("anomalous_diffraction_q_ext", x, m);
    }

    /** Anomalous diffraction extinction efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult anomalousDiffractionQExtPropagate(double[] values, double[] stdDevs,
                                                                   double[][] correlation) {
        return one("anomalous_diffraction_q_ext", X_M, values, stdDevs, correlation);
    }

    /** Anomalous diffraction absorption efficiency with uncertainty.
     * @param x measured size parameter
     * @param m measured index
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult anomalousDiffractionQAbs(Measured x, MeasuredComplex m) {
        return xm("anomalous_diffraction_q_abs", x, m);
    }

    /** Anomalous diffraction absorption efficiency from arrays: inputs x, m_re, m_im.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult anomalousDiffractionQAbsPropagate(double[] values, double[] stdDevs,
                                                                   double[][] correlation) {
        return one("anomalous_diffraction_q_abs", X_M, values, stdDevs, correlation);
    }

    private static final String[] G_MU = {"g", "mu"};

    /** Henyey-Greenstein phase function with uncertainty.
     * @param g measured asymmetry parameter
     * @param mu measured cosine of the angle
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult henyeyGreensteinPhase(Measured g, Measured mu) {
        return Uncertain.propagate("henyey_greenstein_phase", G_MU, g, mu);
    }

    /** Henyey-Greenstein phase function from arrays: inputs g, mu.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult henyeyGreensteinPhasePropagate(double[] values, double[] stdDevs,
                                                                double[][] correlation) {
        return one("henyey_greenstein_phase", G_MU, values, stdDevs, correlation);
    }

    private static final String[] G_U = {"g", "u"};

    /** Henyey-Greenstein sampled cosine with uncertainty.
     * @param g measured asymmetry parameter
     * @param u measured uniform number
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult henyeyGreensteinSample(Measured g, Measured u) {
        return Uncertain.propagate("henyey_greenstein_sample", G_U, g, u);
    }

    /** Henyey-Greenstein sampled cosine from arrays: inputs g, u.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult henyeyGreensteinSamplePropagate(double[] values, double[] stdDevs,
                                                                 double[][] correlation) {
        return one("henyey_greenstein_sample", G_U, values, stdDevs, correlation);
    }

    /** Rayleigh phase function with uncertainty.
     * @param mu measured cosine of the angle
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighPhase(Measured mu) {
        return Uncertain.propagate("rayleigh_phase", new String[] {"mu"}, mu);
    }

    /** Rayleigh phase function from arrays: input mu.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighPhasePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return one("rayleigh_phase", new String[] {"mu"}, values, stdDevs, correlation);
    }

    /** Rayleigh sampled cosine with uncertainty.
     * @param u measured uniform number
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighPhaseSample(Measured u) {
        return Uncertain.propagate("rayleigh_phase_sample", new String[] {"u"}, u);
    }

    /** Rayleigh sampled cosine from arrays: input u.
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param correlation a square matrix, or null for independent inputs
     * @return the result with its standard deviation and gradient
     * @throws MieException if the native calculation rejects the inputs */
    public static MeasuredResult rayleighPhaseSamplePropagate(double[] values, double[] stdDevs,
                                                              double[][] correlation) {
        return one("rayleigh_phase_sample", new String[] {"u"}, values, stdDevs, correlation);
    }
}
