package com.ricemath.quad;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Verifies that every public C entry has a Java method. */
public final class CoverageTest {
    private CoverageTest() {}
    /** Runs header coverage checks.
     * @param args unused
     * @throws Exception if a method is missing
     */
    public static void main(String[] args) throws Exception {
        var api = Class.forName("com.ricemath.quad.Quad");
        var names = Arrays.stream(api.getDeclaredMethods()).map(m -> m.getName()).toList();
        var header = Files.readString(Path.of("capi/include/ricemath_quad.h"));
        var matcher = Pattern.compile("\\b(rm_quad_\\w+)\\s*\\(").matcher(header.replaceAll("(?s)/\\*.*?\\*/", ""));
        int count = 0;
        while (matcher.find()) {
            String c = matcher.group(1);
            String base = c.substring(8).replaceFirst("_f32$", "");
            StringBuilder method = new StringBuilder();
            boolean upper = false;
            for (char ch : base.toCharArray()) {
                if (ch == '_') upper = true;
                else { method.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
            }
            // A no-argument default needs a distinct float name in Java.
            if (c.equals("rm_quad_options_default_f32")) method.append("F32");
            if (!names.contains(method.toString())) throw new AssertionError(c + " missing: " + method);
            if (c.endsWith("_f32") && !c.equals("rm_quad_options_default_f32")) {
                String name = method.toString();
                boolean present = Arrays.stream(api.getDeclaredMethods()).anyMatch(m ->
                    m.getName().equals(name) && m.getParameterCount() > 0 &&
                    (m.getParameterTypes()[0].getSimpleName().equals("FunctionF32") || m.getParameterTypes()[0].getSimpleName().equals("FunctionNF32") || m.getParameterTypes()[0] == float[].class));
                if (!present) throw new AssertionError("missing float overload " + c);
            }
            count++;
        }
        if (count < 40) throw new AssertionError("header parser missed declarations: " + count);
        System.out.println("Java coverage OK: " + count + " C functions");
    }
}
