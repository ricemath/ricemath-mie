package com.ricemath.mie;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compile and run the complete examples printed on the Java user page. */
public final class PageTest {
    private PageTest() {}

    private static void example(String name, String source, String expected) throws Exception {
        Path directory = Path.of("target/java/page").toAbsolutePath();
        Files.createDirectories(directory);
        Path file = directory.resolve(name + ".java");
        Files.writeString(file, source);
        String classpath = Path.of("target/java/classes").toAbsolutePath().toString();
        int status = ToolProvider.getSystemJavaCompiler().run(null, null, null,
            "--release", "22", "-Xlint:all", "-Werror", "-cp", classpath,
            "-d", directory.toString(), file.toString());
        if (status != 0) throw new AssertionError("page example does not compile");
        String javaCommand = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        var process = new ProcessBuilder(List.of(javaCommand, "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.mie.lib=" + System.getProperty("ricemath.mie.lib"), "-cp",
            classpath + java.io.File.pathSeparator + directory, name)).redirectErrorStream(true).start();
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8).replace("\r\n", "\n");
        if (process.waitFor() != 0 || !output.equals(expected)) throw new AssertionError("page output: " + output);
    }

    /** Check both user-facing examples against their printed output.
     * @param args unused
     * @throws Exception if an example fails
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var programs = Pattern.compile("```java\n(.*?)```", Pattern.DOTALL).matcher(page);
        var outputs = Pattern.compile("```text\n(.*?)```", Pattern.DOTALL).matcher(page);
        if (!programs.find() || !outputs.find()) throw new AssertionError("missing example");
        example("Example", programs.group(1), outputs.group(1));
        if (!programs.find() || !outputs.find()) throw new AssertionError("missing error example");
        example("ErrorExample", "import com.ricemath.mie.Mie;\npublic final class ErrorExample {\n"
            + "public static void main(String[] args) {\n" + programs.group(1) + "\n}}\n", outputs.group(1));
        System.out.println("page examples: OK");
    }
}
