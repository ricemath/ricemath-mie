package com.ricemath.mie;

/** Check loader paths in a fresh process, before native class initialization. */
public final class LoaderTest {
    private static void packaged() throws Exception {
        java.nio.file.Path jar = java.nio.file.Path.of("target/java/bundled-test.jar").toAbsolutePath();
        java.nio.file.Path classes = java.nio.file.Path.of("target/java/classes");
        try (var output = new java.util.jar.JarOutputStream(java.nio.file.Files.newOutputStream(jar));
             var files = java.nio.file.Files.walk(classes)) {
            for (var file : files.filter(java.nio.file.Files::isRegularFile).toList()) {
                output.putNextEntry(new java.util.jar.JarEntry(classes.relativize(file).toString().replace('\\', '/')));
                java.nio.file.Files.copy(file, output);
                output.closeEntry();
            }
            String resource = "native/" + platform(System.getProperty("os.name"), System.getProperty("os.arch"))
                + "/" + System.mapLibraryName("ricemath_mie_capi");
            output.putNextEntry(new java.util.jar.JarEntry(resource));
            java.nio.file.Files.copy(java.nio.file.Path.of(System.getProperty("ricemath.mie.lib")), output);
            output.closeEntry();
        }
        String command = java.nio.file.Path.of(System.getProperty("java.home"), "bin", "java").toString();
        var builder = new ProcessBuilder(command, "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
            "-Djava.library.path=/nonexistent", "-cp", jar + java.io.File.pathSeparator
                + java.nio.file.Path.of("target/java/test-classes").toAbsolutePath(),
            LoaderTest.class.getName(), "success").inheritIO();
        builder.environment().remove("RICEMATH_MIE_LIB");
        if (builder.start().waitFor() != 0) throw new AssertionError("jar resource loader");
        System.out.println("packaged library: OK");
    }

    private static String platform(String osName, String osArch) {
        String os = osName.toLowerCase(java.util.Locale.ROOT).contains("linux") ? "linux"
            : osName.toLowerCase(java.util.Locale.ROOT).contains("mac") ? "macos" : "windows";
        String arch = osArch.equals("amd64") || osArch.equals("x86_64") ? "x86_64" : "aarch64";
        return os + "-" + arch;
    }

    private LoaderTest() {}

    /** Exercise a configured loader path.
     * @param args success, failure, or packaged
     * @throws Exception if the packaged loader fails
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("packaged")) { packaged(); return; }
        try {
            if (Mie.version().isBlank()) throw new AssertionError("empty version");
            if (!args[0].equals("success")) throw new AssertionError("missing library accepted");
        } catch (UnsatisfiedLinkError error) {
            if (!args[0].equals("failure")) throw error;
            if (!error.getMessage().contains("ricemath.mie.lib")
                || !error.getMessage().contains(platform(System.getProperty("os.name"), System.getProperty("os.arch")))
                || !error.getMessage().contains(System.mapLibraryName("ricemath_mie_capi"))) {
                throw new AssertionError("incomplete loader diagnostic", error);
            }
        }
        System.out.println("loader " + args[0] + ": OK");
    }
}
