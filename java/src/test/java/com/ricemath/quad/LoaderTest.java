package com.ricemath.quad;

import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;

/** Tests loader precedence and diagnostics in fresh JVMs. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String arch;
    private static void run(String classpath, String property, String env, String path, boolean success) throws Exception {
        List<String> cmd = new ArrayList<>();
        cmd.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        cmd.add("--enable-native-access=ALL-UNNAMED");
        cmd.add("-Djava.library.path=" + path);
        if (arch != null) cmd.add("-Dos.arch=" + arch);
        if (property != null) cmd.add("-Dricemath.quad.lib=" + property);
        Collections.addAll(cmd, "-cp", classpath, LoaderTest.class.getName(), "probe");
        ProcessBuilder builder = new ProcessBuilder(cmd).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_QUAD_LIB");
        if (env != null) builder.environment().put("RICEMATH_QUAD_LIB", env);
        Process child = builder.start();
        if (!child.waitFor(10, TimeUnit.SECONDS)) { child.destroyForcibly(); throw new AssertionError("loader timed out"); }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (success ? child.exitValue() != 0 : child.exitValue() == 0)
            throw new AssertionError("loader result " + cmd + " " + output);
        if (!success && (!output.contains("ricemath.quad.lib") || (arch != null && !output.contains(arch)) || !output.contains(System.mapLibraryName("ricemath_quad_capi")) || output.contains("ExceptionInInitializerError")))
            throw new AssertionError("missing loader guidance " + output);
    }
    /** Runs isolated loader tests.
     * @param args probe for a child JVM, or the packed test jar
     * @throws Exception on loader failure
     */
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("probe")) { System.out.println(Quad.version()); return; }
        String lib = System.getProperty("ricemath.quad.lib");
        String cp = System.getProperty("java.class.path");
        String missing = Path.of("target/java/no-such-native-library").toAbsolutePath().toString();
        if (lib != null && !lib.isBlank()) {
            run(cp, lib, missing, missing, true); // Property takes precedence over the environment.
            run(cp, null, lib, missing, true);
            run(cp, missing, lib, missing, true);
            run(cp, "", lib, missing, true);
            run(cp, null, null, Path.of(lib).getParent().toString(), true);
            run(cp, missing, null, missing, false);
            run(cp, null, missing, missing, false);
        }
        run(args[0], null, null, missing, true); // The test jar contains the native resource.
        // A platform that the jar does not hold: the error names the platform and the property.
        arch = "riscv64";
        run(args[0], null, null, missing, false);
        arch = "sparcv9"; // No native linker on any system.
        run(args[0], null, null, missing, false);
        arch = null;
        System.out.println("Java loader OK: property, environment, jar, system path and missing library");
    }
}
