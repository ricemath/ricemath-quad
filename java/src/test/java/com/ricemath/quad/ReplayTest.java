package com.ricemath.quad;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import static java.lang.foreign.ValueLayout.*;

/** Replays the same fixture calls and exact result bits as the Python binding. */
@SuppressWarnings("restricted") // FFM test callbacks use the declared catalog C signatures.
public final class ReplayTest {
    private ReplayTest() {}
    /** The library of the property, or else the file that the jar holds for this platform. */
    private static Path libraryPath() throws java.io.IOException {
        String property = System.getProperty("ricemath.quad.lib");
        if (property != null && !property.isBlank()) return Path.of(property);
        String file = System.mapLibraryName("ricemath_quad_capi");
        try (java.io.InputStream in = ReplayTest.class.getResourceAsStream("/native/" + Quad.platform() + "/" + file)) {
            if (in == null) throw new java.io.IOException("no jar library for " + Quad.platform() + " and no ricemath.quad.lib");
            Path dir = Files.createTempDirectory("ricemath-replay-");
            Path packed = dir.resolve(file);
            Files.copy(in, packed);
            dir.toFile().deleteOnExit();
            packed.toFile().deleteOnExit();
            return packed;
        }
    }
    private static double number(String bits, boolean single) {
        return single ? Float.intBitsToFloat((int) Long.parseUnsignedLong(bits, 16))
            : Double.longBitsToDouble(Long.parseUnsignedLong(bits, 16));
    }
    private static Object scalar(double x, boolean single) {
        if (single) return Float.valueOf((float) x);
        return Double.valueOf(x);
    }
    private static Object array(String text, boolean single) {
        String[] parts = text.equals("-") ? new String[0] : text.split(",");
        if (single) {
            float[] values = new float[parts.length];
            for (int i = 0; i < parts.length; i++) values[i] = (float) number(parts[i], true);
            return values;
        }
        double[] values = new double[parts.length];
        for (int i = 0; i < parts.length; i++) values[i] = number(parts[i], false);
        return values;
    }
    private static Object call(String name, boolean single, List<Object> args) throws Exception {
        for (Method method : Quad.class.getMethods()) {
            if (!method.getName().equals(name) || method.getParameterCount() != args.size()) continue;
            Class<?> first = method.getParameterTypes()[0];
            boolean f32 = first == Quad.FunctionF32.class || first == float[].class;
            if (f32 != single) continue;
            try { return method.invoke(null, args.toArray()); }
            catch (InvocationTargetException e) {
                if (e.getCause() instanceof QuadException q) throw q;
                throw e;
            }
        }
        throw new AssertionError("missing method " + name);
    }
    private static List<String> fields(Object value) throws Exception {
        List<String> result = new ArrayList<>();
        if (value.getClass().isRecord()) {
            for (RecordComponent part : value.getClass().getRecordComponents())
                result.addAll(fields(part.getAccessor().invoke(value)));
        } else if (value instanceof Double d) result.add(String.format("%016x", Double.doubleToRawLongBits(d)));
        else if (value instanceof Float f) result.add(String.format("%08x", Float.floatToRawIntBits(f)));
        else if (value instanceof Enum<?> e) result.add(Integer.toString(e.ordinal()));
        else result.add(value.toString());
        return result;
    }
    private static String camel(String text) {
        String[] parts = text.split("_");
        StringBuilder out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) out.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        return out.toString();
    }
    /** Runs the full fixture replay.
     * @param args catalog_results.tsv
     * @throws Exception if a call disagrees
     */
    public static void main(String[] args) throws Exception {
        Map<String, String[]> problems = new HashMap<>();
        int count = 0;
        int expectedCount = -1;
        Set<String> routines = new HashSet<>();
        try (Arena arena = Arena.ofConfined()) {
            var lib = SymbolLookup.libraryLookup(libraryPath(), arena);
            MethodHandle f64 = Linker.nativeLinker().downcallHandle(lib.find("rm_quad_catalog_f").orElseThrow(),
                FunctionDescriptor.of(JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));
            MethodHandle f32 = Linker.nativeLinker().downcallHandle(lib.find("rm_quad_catalog_f_f32").orElseThrow(),
                FunctionDescriptor.of(JAVA_FLOAT, JAVA_FLOAT, ADDRESS));
            MemorySegment context = arena.allocate(JAVA_INT);
            Quad.Function callback = x -> {
                try { return (double) f64.invokeExact(x, context); }
                catch (Throwable e) { throw new AssertionError(e); }
            };
            Quad.FunctionF32 callbackF32 = x -> {
                try { return (float) f32.invokeExact(x, context); }
                catch (Throwable e) { throw new AssertionError(e); }
            };
            for (String line : Files.readAllLines(Path.of(args[0]))) {
                if (expectedCount >= 0) throw new AssertionError("data after END");
                String[] row = line.split("\t");
                if (row[0].equals("P")) { problems.put(row[1], row); continue; }
                if (row[0].equals("END")) { expectedCount = Integer.parseInt(row[1]); continue; }
                boolean single = row[1].equals("f32");
                List<Object> values = new ArrayList<>();
                String name;
                int codeIndex;
                if (row[0].equals("C")) {
                    String[] p = problems.get(row[2]);
                    context.set(JAVA_INT, 0, Integer.parseInt(row[2]));
                    name = row[3];
                    values.add(single ? callbackF32 : callback);
                    if (!name.equals("sinh_sinh")) {
                        values.add(scalar(number(p[4], false), single));
                        values.add(scalar(number(p[5], false), single));
                    }
                    if (name.equals("qag")) values.add(2);
                    if (Set.of("qag", "qags", "qagi").contains(name)) values.add(50);
                    double ea = number(row[4], single), er = number(row[5], single);
                    int budget = Integer.parseInt(row[6]);
                    values.add(single ? new Quad.OptionsF32((float) ea, (float) er, budget) : new Quad.Options(ea, er, budget));
                    codeIndex = 7;
                } else if (row[0].equals("S")) {
                    name = row[2];
                    if (name.equals("trapezoid_x")) values.add(array(row[4], single));
                    values.add(array(row[5], single));
                    if (!name.equals("trapezoid_x")) values.add(scalar(number(row[3], single), single));
                    codeIndex = 6;
                } else if (row[0].equals("Q")) {
                    name = "epsilon_limit"; values.add(array(row[2], single)); codeIndex = 3;
                } else throw new AssertionError("unknown row " + row[0]);
                routines.add(name + single);
                int code = 0;
                List<String> actual = List.of();
                try { actual = fields(call(camel(name), single, values)); }
                catch (QuadException e) { code = e.kind.ordinal(); }
                if (code != Integer.parseInt(row[codeIndex])) throw new AssertionError("code: " + line + " got " + code);
                List<String> expected = Arrays.asList(row).subList(codeIndex + 1, row.length);
                if (code == 0 && !actual.equals(expected)) throw new AssertionError(line + " got " + actual);
                count++;
            }
        }
        if (problems.size() != 82 || count != 986 || count != expectedCount || routines.size() != 24)
            throw new AssertionError("incomplete replay " + count + " routines " + routines.size());
        System.out.println("Java replay OK: " + count + " fixture calls, exact bits in both precisions");
    }
}
