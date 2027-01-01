package com.ricemath.mie;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java coverage, replay, error, memory and concurrency checks. */
public final class BindingTest {
    private BindingTest() {}

    private static void check(boolean success, String message) {
        if (!success) throw new AssertionError(message);
    }

    private static String camel(String name) {
        var match = Pattern.compile("_([a-z0-9])").matcher(name);
        return match.replaceAll(part -> part.group(1).toUpperCase(Locale.ROOT));
    }

    private static Method method(String name, boolean single) {
        return Arrays.stream(Mie.class.getDeclaredMethods())
            .filter(m -> m.getName().equals(camel(name)))
            .filter(m -> m.getParameterTypes()[0] == (single ? float.class : double.class)
                || m.getParameterTypes()[0] == (single ? float[].class : double[].class)
                || m.getParameterTypes()[0] == (single ? Mie.ComplexF32.class : Mie.Complex.class))
            .findFirst().orElseThrow(() -> new AssertionError("missing overload " + name + " " + single));
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_mie.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var names = Pattern.compile("\\brm_mie_(\\w+)\\(").matcher(header);
        Set<String> covered = new HashSet<>();
        Set<String> every = new HashSet<>();
        while (names.find()) {
            every.add(names.group(1));
        }
        for (String name : every) {
            // The _ratio and _i64 forms come with their own task; a name counts when its plain function is there.
            if ((name.endsWith("_ratio") || name.endsWith("_i64")) && every.contains(name.substring(0, name.lastIndexOf('_')))) {
                continue;
            }
            boolean single = name.endsWith("_f32");
            String base = name.replaceFirst("_f32$", "");
            if (Set.of("version", "error_kind", "error_kind_name").contains(base)) {
                check(Arrays.stream(Mie.class.getMethods()).anyMatch(m -> m.getName().equals(camel(base))), name);
            } else {
                method(base, single);
            }
            check(page.contains("### " + camel(base) + "\n"), "page missing " + name);
            covered.add(name);
        }
        check(covered.size() == 91, "unexpected header count: " + covered.size());
        check(page.contains("<!-- user-page -->") && page.contains("## Release notes"), "page structure");
        System.out.println("coverage: " + covered.size() + " C functions have typed Java methods and documentation");
    }

    private static double number(String bits) {
        return Double.longBitsToDouble(Long.parseUnsignedLong(bits, 16));
    }

    private static Object scalar(double value, boolean single) {
        if (single) return Float.valueOf((float) value);
        return Double.valueOf(value);
    }

    private static Object array(double[] values, boolean single) {
        if (!single) return values;
        float[] result = new float[values.length];
        for (int i = 0; i < values.length; i++) result[i] = (float) values[i];
        return result;
    }

    private static Object complex(double re, double im, boolean single) {
        if (single) return new Mie.ComplexF32((float) re, (float) im);
        return new Mie.Complex(re, im);
    }

    private static double element(Object array, int index) {
        return array instanceof float[] f ? f[index] : ((double[]) array)[index];
    }

    private static void replayRow(String[] row) throws Exception {
        boolean single = row[1].equals("f32");
        String name = row[2];
        Method function = method(name, single);
        double[] input = Arrays.stream(row[4].split(",")).mapToDouble(BindingTest::number).toArray();
        List<Object> args = new ArrayList<>();
        if (name.startsWith("mean_")) {
            int n = (int) input[2];
            args.add(array(Arrays.copyOfRange(input, 3, 3 + n), single));
            args.add(array(Arrays.copyOfRange(input, 3 + n, input.length), single));
            args.add(complex(input[0], input[1], single));
        } else {
            int at = 0;
            for (Class<?> type : function.getParameterTypes()) {
                if (type == double.class || type == float.class) args.add(scalar(input[at++], single));
                else if (type == Mie.Complex.class || type == Mie.ComplexF32.class) {
                    args.add(complex(input[at], input[at + 1], single));
                    at += 2;
                } else {
                    int count = 0;
                    try { count = Math.toIntExact(single ? Mie.terms((float) input[0]) : Mie.terms(input[0])); }
                    catch (MieException expected) { /* Let the called function validate x first. */ }
                    args.add(array(new double[2 * count], single));
                }
            }
        }
        int code = Integer.parseInt(row[6]);
        Object result;
        try {
            result = function.invoke(null, args.toArray());
        } catch (InvocationTargetException failure) {
            if (!(failure.getCause() instanceof MieException error)) throw failure;
            check(code != 0, "unexpected native error " + error);
            check(error.kind == MieException.kindOf(code), "error kind");
            int position = (code >>> 8) - 1;
            if (name.startsWith("mean_") && position >= 0) position = new int[] {0, 2, 4, 5, 7}[position];
            check(error.position == position, "error position " + error.position + " expected " + position);
            check(error.field.equals(row[8].equals("-") ? "" : row[8]), "error field " + error.field);
            check(!error.reason.isEmpty(), "empty error reason");
            return;
        }
        check(code == 0, "missing native error " + code);
        double[] actual;
        if (name.endsWith("coefficients")) {
            if (row[5].equals("-")) {
                int n = ((Number) result).intValue();
                actual = new double[1 + 4 * n];
                actual[0] = n;
                for (int i = 0; i < 2 * n; i++) {
                    actual[1 + i] = element(args.get(2), i);
                    actual[1 + 2 * n + i] = element(args.get(3), i);
                }
            } else {
                String[] select = row[5].split(":");
                Object output = args.get(select[1].equals("a") || select[1].equals("c") ? 2 : 3);
                int index = 2 * (Integer.parseInt(select[0]) - 1);
                actual = new double[] {((Number) result).doubleValue(), element(output, index), element(output, index + 1)};
            }
        } else if (result instanceof Mie.Complex c) actual = new double[] {c.re(), c.im()};
        else if (result instanceof Mie.ComplexF32 c) actual = new double[] {c.re(), c.im()};
        else actual = new double[] {((Number) result).doubleValue()};
        String[] expected = row[7].split(",");
        check(actual.length == expected.length, "result length");
        for (int i = 0; i < actual.length; i++) {
            check(Double.doubleToLongBits(actual[i]) == Double.doubleToLongBits(number(expected[i])),
                "bits at " + i + ": " + Double.toHexString(actual[i]) + " expected " + Double.toHexString(number(expected[i])));
        }
    }

    private static Set<String> replay(Path file) throws Exception {
        int count = 0;
        boolean end = false;
        Set<String> functions = new HashSet<>();
        for (String line : Files.readAllLines(file)) {
            check(!end, "record after END");
            if (line.startsWith("END ")) {
                check(count == Integer.parseInt(line.substring(4)), "END count");
                end = true;
                continue;
            }
            String[] row = line.split("\t", -1);
            check(row.length == 9 && row[0].equals("R"), "invalid replay record");
            try { replayRow(row); }
            catch (Throwable error) { throw new AssertionError(row[1] + " " + row[2] + " " + row[3], error); }
            functions.add(row[2]);
            count++;
        }
        check(end && count > 0, "incomplete replay stream");
        System.out.println("replay: " + count + " rows, " + functions.size() + " functions, identical result bits and errors");
        return functions;
    }

    private static void errorsAndMemory() {
        try {
            Mie.qExt(0.0, new Mie.Complex(1.33, 0));
            throw new AssertionError("invalid x accepted");
        } catch (MieException error) {
            check(error.kind == MieException.Kind.INVALID_INPUT && error.field.equals("x"), "invalid input detail");
            check(error.getMessage().contains("INVALID_INPUT") && error.getMessage().contains(error.reason), "error message");
        }
        double[] sentinel = {17, 19};
        try {
            Mie.coefficients(2.0, new Mie.Complex(1.5, 0), sentinel, new double[0]);
            throw new AssertionError("short buffer accepted");
        } catch (MieException error) {
            check(error.set == 0 && error.expected == 0 && error.found == 0 && error.expectedValue == 0 && error.foundValue == 0, "count detail " + error);
            check(error.field.equals("a") && error.index == 0, "buffer field");
            check(sentinel[0] == 17 && sentinel[1] == 19, "failed call mutated output");
        }
        check(Mie.errorKind(257) == MieException.Kind.INVALID_INPUT, "errorKind");
        check(Mie.errorKindName(257).equals("invalid_input"), "errorKindName");
        check(!Mie.version().isBlank(), "version");
        check(Mie.qExt(2.0, new Mie.Complex(1.5, 0)) > 0, "recovery after error");
        System.out.println("errors and memory: OK");
    }

    private static void threads() throws Exception {
        long expected = Double.doubleToLongBits(Mie.qExt(2.0, new Mie.Complex(1.5, 0.01)));
        try (var executor = Executors.newFixedThreadPool(4)) {
            List<Callable<Boolean>> jobs = new ArrayList<>();
            for (int t = 0; t < 4; t++) jobs.add(() -> {
                for (int i = 0; i < 100; i++) {
                    check(Double.doubleToLongBits(Mie.qExt(2.0, new Mie.Complex(1.5, 0.01))) == expected, "thread result");
                    errorsAndMemoryQuietly();
                }
                return true;
            });
            for (var future : executor.invokeAll(jobs)) check(future.get(), "thread completion");
        }
        System.out.println("four threads: OK");
    }

    private static void errorsAndMemoryQuietly() {
        try { Mie.sizeParameter(-1.0, 1.0, 1.0); }
        catch (MieException error) { check(error.field.equals("radius"), "thread-local error"); return; }
        throw new AssertionError("thread invalid input accepted");
    }

    /** Run all binding checks.
     * @param args native replay streams
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        coverage();
        Set<String> replayed = new HashSet<>();
        for (String file : args) replayed.addAll(replay(Path.of(file)));
        check(replayed.size() == 44, "every numerical function must be replayed");
        errorsAndMemory();
        threads();
        check(args.length == 2, "both replay streams are required");
        double seconds = (System.nanoTime() - start) / 1e9;
        check(seconds < 60, "tests exceeded one minute");
        System.out.printf(Locale.ROOT, "Java binding tests: OK (%.2f s)%n", seconds);
    }
}
