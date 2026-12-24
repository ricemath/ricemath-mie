package com.ricemath.mie;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

final class Native {
    static final MemoryLayout COMPLEX = MemoryLayout.structLayout(JAVA_DOUBLE, JAVA_DOUBLE);
    static final MemoryLayout COMPLEX_F32 = MemoryLayout.structLayout(JAVA_FLOAT, JAVA_FLOAT);
    static final MemoryLayout DETAIL = MemoryLayout.structLayout(JAVA_INT, JAVA_INT,
        JAVA_LONG, JAVA_LONG, JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE,
        MemoryLayout.sequenceLayout(32, JAVA_BYTE), MemoryLayout.sequenceLayout(128, JAVA_BYTE));
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    /** Platform folder name: os (linux, macos, windows) and arch (x86_64, aarch64). */
    static String platform() {
        return platformName(System.getProperty("os.name"), System.getProperty("os.arch"));
    }

    static String platformName() { return platform(); }

    static String platformName(String osName, String osArch) {
        String os = osName.toLowerCase(java.util.Locale.ROOT);
        os = os.contains("linux") ? "linux" : os.contains("mac") || os.contains("darwin") ? "macos"
            : os.contains("windows") ? "windows" : os.replace(' ', '-');
        String arch = osArch.toLowerCase(java.util.Locale.ROOT);
        arch = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("arm64") || arch.equals("aarch64") ? "aarch64" : arch;
        return os + "-" + arch;
    }

    // FFM boundary: paths name the native library and its lifetime is process-wide.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_mie_capi");
        String configured = System.getProperty("ricemath.mie.lib");
        if (configured == null || configured.isBlank()) configured = System.getenv("RICEMATH_MIE_LIB");
        try {
            if (configured != null && !configured.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(configured).toAbsolutePath(), Arena.global());
            }
            String platform = platform();
            String resource = "/native/" + platform + "/" + filename;
            try (InputStream stream = Native.class.getResourceAsStream(resource)) {
                if (stream != null) {
                    Path directory = Files.createTempDirectory("ricemath-mie-");
                    Path file = directory.resolve(filename);
                    directory.toFile().deleteOnExit();
                    file.toFile().deleteOnExit();
                    Files.copy(stream, file, StandardCopyOption.REPLACE_EXISTING);
                    return SymbolLookup.libraryLookup(file, Arena.global());
                }
            }
            System.loadLibrary("ricemath_mie_capi");
            return SymbolLookup.loaderLookup();
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            UnsatisfiedLinkError failure = new UnsatisfiedLinkError("Cannot load " + filename
                + " for platform " + platformName() + " (the jar holds no native/" + platformName()
                + "/" + filename + "); set -Dricemath.mie.lib=/absolute/path/" + filename
                + " or RICEMATH_MIE_LIB (Java native access must be enabled)");
            failure.initCause(error);
            throw failure;
        }
    }

    // FFM boundary: layouts and argument lists come from the C header.
    @SuppressWarnings("restricted")
    static int invoke(String name, MemoryLayout[] layouts, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find(key).orElseThrow(() -> new UnsatisfiedLinkError(key)),
            FunctionDescriptor.of(JAVA_INT, layouts)));
        try {
            return (int) handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native invocation failed: " + name, error);
        }
    }

    // FFM boundary: the C API returns static, terminated strings.
    @SuppressWarnings("restricted")
    private static String stringCall(String name, Integer code) {
        FunctionDescriptor descriptor = code == null ? FunctionDescriptor.of(ADDRESS)
            : FunctionDescriptor.of(ADDRESS, JAVA_INT);
        MethodHandle handle = LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
        try {
            MemorySegment string = (MemorySegment) (code == null ? handle.invoke() : handle.invoke(code.intValue()));
            return string.reinterpret(1024).getString(0);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(name, error);
        }
    }

    static String noteText(int note) { return stringCall("rm_mie_note_text", note); }
    static String version() { return stringCall("rm_mie_version", null); }
    static String errorKindName(int code) { return stringCall("rm_mie_error_kind_name", code); }
    static MieException.Kind errorKind(int code) {
        return MieException.kindOf(invoke("rm_mie_error_kind", new MemoryLayout[] {JAVA_INT}, code));
    }

    static void check(int status, MemorySegment detail) {
        if (status != 0) throw new MieException(detail.get(JAVA_INT, 0), detail.get(JAVA_INT, 4),
            detail.get(JAVA_LONG, 8), detail.get(JAVA_LONG, 16), detail.get(JAVA_LONG, 24),
            detail.get(JAVA_DOUBLE, 32), detail.get(JAVA_DOUBLE, 40),
            detail.asSlice(48, 32).getString(0), detail.asSlice(80, 128).getString(0));
    }

    static MemorySegment array(Arena arena, double[] array) {
        MemorySegment memory = arena.allocate(Math.max(1, array.length) * 8L, 8);
        MemorySegment.copy(array, 0, memory, JAVA_DOUBLE, 0, array.length);
        return memory;
    }
    static MemorySegment array(Arena arena, float[] array) {
        MemorySegment memory = arena.allocate(Math.max(1, array.length) * 4L, 4);
        MemorySegment.copy(array, 0, memory, JAVA_FLOAT, 0, array.length);
        return memory;
    }
}
