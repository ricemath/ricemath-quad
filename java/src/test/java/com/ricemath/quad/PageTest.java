package com.ricemath.quad;

import java.nio.file.*;
import java.util.regex.Pattern;

/** Checks complete runnable examples and every C function on the Java user page. */
public final class PageTest {
    private PageTest() {}
    /** Runs documentation checks.
     * @param args unused
     * @throws Exception on a missing documented function or example
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        if (!page.contains("<!-- user-page -->") || !page.contains("## Release notes")) throw new AssertionError("page structure");
        String header = Files.readString(Path.of("capi/include/ricemath_quad.h")).replaceAll("(?s)/\\*.*?\\*/", "");
        var entries = Pattern.compile("\\b(rm_quad_\\w+)\\s*\\(").matcher(header);
        while (entries.find()) {
            String base = entries.group(1).substring(8).replaceFirst("_f32$", "");
            String[] words = base.split("_");
            StringBuilder name = new StringBuilder(words[0]);
            for (int i = 1; i < words.length; i++) name.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
            if (!page.contains(name + "(")) throw new AssertionError("undocumented: " + entries.group(1));
        }
        var blocks = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        if (!blocks.find()) throw new AssertionError("no example");
        Path example = Path.of("target/java/Example.java");
        Files.writeString(example, blocks.group(1));
        Process compiler = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "javac").toString(),
            "--release", "22", "-Xlint:all", "-Werror", "-cp", "target/java", "-d", "target/java", example.toString()).inheritIO().start();
        if (compiler.waitFor() != 0) throw new AssertionError("example compile");
        Process run = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Dricemath.quad.lib=" + System.getProperty("ricemath.quad.lib"),
            "-cp", "target/java", "Example").redirectError(ProcessBuilder.Redirect.INHERIT).start();
        String output = new String(run.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (run.waitFor() != 0 || !output.equals("area: 2.666667" + System.lineSeparator()) || !page.contains(output.strip()))
            throw new AssertionError("example output: " + output);
        if (!blocks.find()) throw new AssertionError("no error example");
        Files.writeString(example, "import com.ricemath.quad.Quad;\npublic class Example { public static void main(String[] args) {\n" + blocks.group(1) + "\n} }\n");
        compiler = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "javac").toString(),
            "--release", "22", "-Xlint:all", "-Werror", "-cp", "target/java", "-d", "target/java", example.toString()).inheritIO().start();
        if (compiler.waitFor() != 0) throw new AssertionError("error example compile");
        run = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Dricemath.quad.lib=" + System.getProperty("ricemath.quad.lib"),
            "-cp", "target/java", "Example").redirectError(ProcessBuilder.Redirect.INHERIT).start();
        output = new String(run.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (run.waitFor() != 0 || !output.equals("INVALID_INPUT pair" + System.lineSeparator()) || !page.contains(output.strip()))
            throw new AssertionError("error example output: " + output);
        System.out.println("Java page OK: every function and both executable examples");
    }
}
