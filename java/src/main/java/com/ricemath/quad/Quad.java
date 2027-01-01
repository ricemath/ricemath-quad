package com.ricemath.quad;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.nio.file.*;
import java.io.*;
import java.util.*;
import static java.lang.foreign.ValueLayout.*;

/** Numerical integration over the ricemath C library. Calls own their native memory. */
// FFM operations are restricted by Java; all addresses and lifetimes follow the C header.
@SuppressWarnings("restricted")
public final class Quad {
    private Quad() {}
    /** Reasons reported by the C library.
     */
    public enum Status {
        /** converged. */ CONVERGED,
        /** subdivision limit. */ SUBDIVISION_LIMIT,
        /** roundoff. */ ROUNDOFF,
        /** bad integrand. */ BAD_INTEGRAND,
        /** no convergence. */ NO_CONVERGENCE,
        /** divergent. */ DIVERGENT,
        /** evaluation limit. */ EVALUATION_LIMIT,
        /** unknown. */ UNKNOWN
    }
    /** Reasons reported by the C library.
     */
    public enum ErrorKind {
        /** success. */ SUCCESS,
        /** unused. */ UNUSED,
        /** non finite value. */ NON_FINITE_VALUE,
        /** invalid input. */ INVALID_INPUT,
        /** reserved. */ RESERVED,
        /** null pointer. */ NULL_POINTER,
        /** panic. */ PANIC,
        /** unknown error. */ UNKNOWN_ERROR
    }
    /** Options in double precision.
     * @param epsabs absolute tolerance in integral units
     * @param epsrel relative tolerance, dimensionless
     * @param maxEvaluations unsigned callback budget
     */
    public record Options(double epsabs, double epsrel, int maxEvaluations) {}
    /** Integral in double precision.
     * @param value estimated integral
     * @param abserr absolute error estimate
     * @param evaluations callback count
     * @param steps refinement count
     * @param status stop reason
     */
    public record Integral(double value, double abserr, long evaluations, long steps, Status status) {}
    /** Rule in double precision.
     * @param result estimated integral
     * @param abserr absolute error estimate
     * @param resabs integral of the absolute curve
     * @param resasc absolute deviation estimate
     * @param evaluations callback count
     */
    public record Rule(double result, double abserr, double resabs, double resasc, long evaluations) {}
    /** Extrapolation in double precision.
     * @param value estimated limit
     * @param abserr absolute error estimate
     */
    public record Extrapolation(double value, double abserr) {}
    /** A real-valued integrand.
     */
    @FunctionalInterface
    public interface Function {
        /** Evaluates the curve.
         * @param x sample coordinate
         * @return curve value
         */
        double apply(double x);
    }
    /** Options in float precision.
     * @param epsabs absolute tolerance in integral units
     * @param epsrel relative tolerance, dimensionless
     * @param maxEvaluations unsigned callback budget
     */
    public record OptionsF32(float epsabs, float epsrel, int maxEvaluations) {}
    /** Integral in float precision.
     * @param value estimated integral
     * @param abserr absolute error estimate
     * @param evaluations callback count
     * @param steps refinement count
     * @param status stop reason
     */
    public record IntegralF32(float value, float abserr, long evaluations, long steps, Status status) {}
    /** Rule in float precision.
     * @param result estimated integral
     * @param abserr absolute error estimate
     * @param resabs integral of the absolute curve
     * @param resasc absolute deviation estimate
     * @param evaluations callback count
     */
    public record RuleF32(float result, float abserr, float resabs, float resasc, long evaluations) {}
    /** Extrapolation in float precision.
     * @param value estimated limit
     * @param abserr absolute error estimate
     */
    public record ExtrapolationF32(float value, float abserr) {}
    /** A real-valued integrand.
     */
    @FunctionalInterface
    public interface FunctionF32 extends Function {
        /** Adapts a double sample to float precision.
         * @param x sample coordinate
         * @return curve value in float precision
         */
        @Override default double apply(double x) { return apply((float) x); }
        /** Evaluates the curve.
         * @param x sample coordinate
         * @return curve value
         */
        float apply(float x);
    }
    /** A real-valued integrand of several variables.
     */
    @FunctionalInterface
    public interface FunctionN {
        /** Evaluates the integrand.
         * @param x point coordinates, one per dimension
         * @return integrand value
         */
        double apply(double[] x);
    }
    /** A float integrand of several variables.
     */
    @FunctionalInterface
    public interface FunctionNF32 {
        /** Evaluates the integrand.
         * @param x point coordinates, one per dimension
         * @return integrand value
         */
        float apply(float[] x);
    }

    private static final SymbolLookup LIB = load();
    private static final Linker LINKER = linker();
    private static final ValueLayout SIZE = LINKER.canonicalLayouts().get("size_t") instanceof ValueLayout v ? v : JAVA_LONG;
    private static Linker linker() {
        try { return Linker.nativeLinker(); }
        catch (UnsupportedOperationException e) {
            throw new UnsatisfiedLinkError("No native linker for platform " + platform() + "; set -Dricemath.quad.lib=/path/ or RICEMATH_QUAD_LIB: " + e.getMessage());
        }
    }
    /** Names the platform as the jar folder names it: os-arch, for example linux-x86_64. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        os = os.contains("linux") ? "linux" : os.contains("mac") || os.contains("darwin") ? "macos"
            : os.contains("windows") ? "windows" : os.replace(' ', '_');
        arch = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.replace(' ', '_');
        return os + "-" + arch;
    }
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_quad_capi");
        String platform = platform();
        List<Throwable> failures = new ArrayList<>();
        for (String path : new String[]{System.getProperty("ricemath.quad.lib"), System.getenv("RICEMATH_QUAD_LIB")}) {
            if (path == null || path.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(path), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        try (InputStream in = Quad.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-quad-");
                Path packed = dir.resolve(file);
                dir.toFile().deleteOnExit();
                packed.toFile().deleteOnExit();
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    packed.toFile().delete();
                    dir.toFile().delete();
                }));
                Files.copy(in, packed);
                return SymbolLookup.libraryLookup(packed, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        try {
            System.loadLibrary("ricemath_quad_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) { failures.add(e); }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
            + ": the jar holds no native/" + platform + "/" + file
            + "; set -Dricemath.quad.lib=/path/" + file + " or RICEMATH_QUAD_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }
    static Object invoke(String name, MemoryLayout result, Object... args) {
        MemoryLayout[] layouts = Arrays.stream(args).map(x -> {
            if (x instanceof Integer) return JAVA_INT;
            if (x instanceof Long) return JAVA_LONG;
            if (x instanceof Float) return JAVA_FLOAT;
            if (x instanceof Double) return JAVA_DOUBLE;
            return ADDRESS;
        }).toArray(MemoryLayout[]::new);
        try {
            return LINKER.downcallHandle(LIB.find("rm_quad_" + name).orElseThrow(),
                FunctionDescriptor.of(result, layouts)).invokeWithArguments(args);
        } catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new AssertionError("Native invocation failed", e); }
    }
    private static String text(String name, Object... args) {
        return ((MemorySegment) invoke(name, ADDRESS, args)).reinterpret(1024).getString(0);
    }
    private static Object size(int n) {
        if (SIZE.byteSize() == 4) return Integer.valueOf(n);
        return Long.valueOf(n);
    }
    private static final class Call implements AutoCloseable {
        final Arena arena = Arena.ofConfined();
        final MemorySegment out = arena.allocate(64, 8);
        final MemorySegment detail = arena.allocate(208, 8);
        final boolean single;
        final Object function;
        Throwable failure;
        Call(boolean single, Object function) { this.single = single; this.function = function; }
        double sample(double x, MemorySegment context) {
            if (failure != null) return Double.NaN;
            try { return ((Function) function).apply(x); }
            catch (Throwable e) { failure = e; return Double.NaN; }
        }
        float sampleF32(float x, MemorySegment context) {
            if (failure != null) return Float.NaN;
            try { return ((FunctionF32) function).apply(x); }
            catch (Throwable e) { failure = e; return Float.NaN; }
        }
        MemorySegment callback() {
            Objects.requireNonNull(function, "f");
            try {
                Class<?> t = single ? float.class : double.class;
                var handle = MethodHandles.lookup().findVirtual(Call.class, single ? "sampleF32" : "sample",
                    MethodType.methodType(t, t, MemorySegment.class)).bindTo(this);
                return LINKER.upcallStub(handle, FunctionDescriptor.of(single ? JAVA_FLOAT : JAVA_DOUBLE,
                    single ? JAVA_FLOAT : JAVA_DOUBLE, ADDRESS), arena);
            } catch (ReflectiveOperationException e) { throw new AssertionError(e); }
        }
        double sampleN(MemorySegment x, long n, MemorySegment context) {
            if (failure != null) return Double.NaN;
            try {
                double[] p = x.reinterpret(8 * n).toArray(JAVA_DOUBLE);
                return ((FunctionN) function).apply(p);
            } catch (Throwable e) { failure = e; return Double.NaN; }
        }
        float sampleNF32(MemorySegment x, long n, MemorySegment context) {
            if (failure != null) return Float.NaN;
            try {
                float[] p = x.reinterpret(4 * n).toArray(JAVA_FLOAT);
                return ((FunctionNF32) function).apply(p);
            } catch (Throwable e) { failure = e; return Float.NaN; }
        }
        MemorySegment callbackN() {
            Objects.requireNonNull(function, "f");
            try {
                Class<?> t = single ? float.class : double.class;
                Class<?> sz = SIZE.byteSize() == 4 ? int.class : long.class;
                var handle = MethodHandles.lookup().findVirtual(Call.class, single ? "sampleNF32" : "sampleN",
                    MethodType.methodType(t, MemorySegment.class, long.class, MemorySegment.class)).bindTo(this)
                    .asType(MethodType.methodType(t, MemorySegment.class, sz, MemorySegment.class));
                return LINKER.upcallStub(handle, FunctionDescriptor.of(single ? JAVA_FLOAT : JAVA_DOUBLE,
                    ADDRESS, SIZE, ADDRESS), arena);
            } catch (ReflectiveOperationException e) { throw new AssertionError(e); }
        }
        MemorySegment array(Object values) {
            Objects.requireNonNull(values, "array");
            if (values instanceof double[] d) return arena.allocateFrom(JAVA_DOUBLE, d);
            return arena.allocateFrom(JAVA_FLOAT, (float[]) values);
        }
        MemorySegment options(Object value) {
            Objects.requireNonNull(value, "options");
            MemorySegment m = arena.allocate(single ? 12 : 24, single ? 4 : 8);
            if (value instanceof Options o) {
                m.set(JAVA_DOUBLE, 0, o.epsabs()); m.set(JAVA_DOUBLE, 8, o.epsrel());
                m.set(JAVA_INT, 16, o.maxEvaluations());
            } else {
                OptionsF32 o = (OptionsF32) value;
                m.set(JAVA_FLOAT, 0, o.epsabs()); m.set(JAVA_FLOAT, 4, o.epsrel());
                m.set(JAVA_INT, 8, o.maxEvaluations());
            }
            return m;
        }
        void run(String name, Object... args) {
            List<Object> all = new ArrayList<>(Arrays.asList(args));
            all.add(out); all.add(detail);
            int code = (int) invoke(name + (single ? "_f32" : ""), JAVA_INT, all.toArray());
            if (failure instanceof RuntimeException e) throw e;
            if (failure instanceof Error e) throw e;
            if (failure != null) throw new AssertionError(failure);
            if (code != 0) throw new QuadException(code, detail);
        }
        void runTo(String name, MemorySegment buf, Object... args) {
            List<Object> all = new ArrayList<>(Arrays.asList(args));
            all.add(buf); all.add(detail);
            int code = (int) invoke(name + (single ? "_f32" : ""), JAVA_INT, all.toArray());
            if (code != 0) throw new QuadException(code, detail);
        }
        long unsigned(long offset) { return Integer.toUnsignedLong(out.get(JAVA_INT, offset)); }
        @Override public void close() { arena.close(); }
    }
    /** Returns the default tolerances and callback budget.
     * @return default options
     */
    public static Options optionsDefault() {
        try (Call c = new Call(false, null)) {
            int code = (int) invoke("options_default", JAVA_INT, c.out);
            if (code != 0) throw new QuadException(code, c.detail);
            return new Options(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.out.get(JAVA_INT, 16));
        }
    }
    /** Calls the gauss-legendre rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param n order
     * @return the computed value and any error estimate
     */
    public static double gaussLegendre(Function f, double a, double b, int n) {
        try (Call c = new Call(false, f)) {
            c.run("gauss_legendre", c.callback(), MemorySegment.NULL, a, b, n);
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the gauss-kronrod rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param pair pair key, 1 to 6
     * @return the computed value and any error estimate
     */
    public static Rule gaussKronrod(Function f, double a, double b, int pair) {
        try (Call c = new Call(false, f)) {
            c.run("gauss_kronrod", c.callback(), MemorySegment.NULL, a, b, pair);
            return new Rule(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.out.get(JAVA_DOUBLE, 16), c.out.get(JAVA_DOUBLE, 24), c.unsigned(32));
        }
    }
    /** Calls the qag rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param pair pair key, 1 to 6
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral qag(Function f, double a, double b, int pair, int limit, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("qag", c.callback(), MemorySegment.NULL, a, b, pair, limit, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the qags rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral qags(Function f, double a, double b, int limit, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("qags", c.callback(), MemorySegment.NULL, a, b, limit, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the qagi rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral qagi(Function f, double a, double b, int limit, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("qagi", c.callback(), MemorySegment.NULL, a, b, limit, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the Cauchy principal value of f(x) / (x - c) from a to b; f leaves out the factor 1 / (x - c).
     * @param f curve without the factor, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate, above a
     * @param c pole inside the range, in input units, not equal to a or b
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral cauchyPv(Function f, double a, double b, double c, int limit, Options options) {
        try (Call c0 = new Call(false, f)) {
            c0.run("cauchy_pv", c0.callback(), MemorySegment.NULL, a, b, c, limit, c0.options(options));
            return new Integral(c0.out.get(JAVA_DOUBLE, 0), c0.out.get(JAVA_DOUBLE, 8), c0.unsigned(16), c0.unsigned(20), Status.values()[c0.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the Cauchy principal value of f(x) / (x - c) over the whole line.
     * @param f curve without the factor, in output units per input unit
     * @param c pole, in input units
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral cauchyPvInfinite(Function f, double c, int limit, Options options) {
        try (Call c0 = new Call(false, f)) {
            c0.run("cauchy_pv_infinite", c0.callback(), MemorySegment.NULL, c, limit, c0.options(options));
            return new Integral(c0.out.get(JAVA_DOUBLE, 0), c0.out.get(JAVA_DOUBLE, 8), c0.unsigned(16), c0.unsigned(20), Status.values()[c0.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the qagp rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param points ordered interior break points
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral qagp(Function f, double a, double b, double[] points, int limit, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("qagp", c.callback(), MemorySegment.NULL, a, b, c.array(points), size(points.length), limit, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the tanh-sinh rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral tanhSinh(Function f, double a, double b, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("tanh_sinh", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the exp-sinh rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral expSinh(Function f, double a, double b, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("exp_sinh", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the sinh-sinh rule.
     * @param f curve, in output units per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral sinhSinh(Function f, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("sinh_sinh", c.callback(), MemorySegment.NULL, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the romberg rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral romberg(Function f, double a, double b, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("romberg", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the adaptive-simpson rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral adaptiveSimpson(Function f, double a, double b, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("adaptive_simpson", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the trapezoid rule.
     * @param y sample values
     * @param dx sample spacing in input units
     * @return the computed value and any error estimate
     */
    public static double trapezoid(double[] y, double dx) {
        try (Call c = new Call(false, null)) {
            c.run("trapezoid", c.array(y), size(y.length), dx);
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the trapezoid-x rule.
     * @param x sample coordinates
     * @param y sample values
     * @return the computed value and any error estimate
     */
    public static double trapezoidX(double[] x, double[] y) {
        if (x.length != y.length) throw new IllegalArgumentException("x and y lengths differ");
        try (Call c = new Call(false, null)) {
            c.run("trapezoid_x", c.array(x), c.array(y), size(y.length));
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the simpson rule.
     * @param y sample values
     * @param dx sample spacing in input units
     * @return the computed value and any error estimate
     */
    public static double simpson(double[] y, double dx) {
        try (Call c = new Call(false, null)) {
            c.run("simpson", c.array(y), size(y.length), dx);
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the epsilon-limit rule.
     * @param terms sample values
     * @return the computed value and any error estimate
     */
    public static Extrapolation epsilonLimit(double[] terms) {
        try (Call c = new Call(false, null)) {
            c.run("epsilon_limit", c.array(terms), size(terms.length));
            return new Extrapolation(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the default tolerances and callback budget.
     * @return default options
     */
    public static OptionsF32 optionsDefaultF32() {
        try (Call c = new Call(true, null)) {
            int code = (int) invoke("options_default_f32", JAVA_INT, c.out);
            if (code != 0) throw new QuadException(code, c.detail);
            return new OptionsF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.out.get(JAVA_INT, 8));
        }
    }
    /** Calls the gauss-legendre rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param n order
     * @return the computed value and any error estimate
     */
    public static float gaussLegendre(FunctionF32 f, float a, float b, int n) {
        try (Call c = new Call(true, f)) {
            c.run("gauss_legendre", c.callback(), MemorySegment.NULL, a, b, n);
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the gauss-kronrod rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param pair pair key, 1 to 6
     * @return the computed value and any error estimate
     */
    public static RuleF32 gaussKronrod(FunctionF32 f, float a, float b, int pair) {
        try (Call c = new Call(true, f)) {
            c.run("gauss_kronrod", c.callback(), MemorySegment.NULL, a, b, pair);
            return new RuleF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.out.get(JAVA_FLOAT, 8), c.out.get(JAVA_FLOAT, 12), c.unsigned(16));
        }
    }
    /** Calls the qag rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param pair pair key, 1 to 6
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 qag(FunctionF32 f, float a, float b, int pair, int limit, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("qag", c.callback(), MemorySegment.NULL, a, b, pair, limit, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the qags rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 qags(FunctionF32 f, float a, float b, int limit, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("qags", c.callback(), MemorySegment.NULL, a, b, limit, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the qagi rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 qagi(FunctionF32 f, float a, float b, int limit, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("qagi", c.callback(), MemorySegment.NULL, a, b, limit, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the Cauchy principal value of f(x) / (x - c) from a to b; f leaves out the factor 1 / (x - c).
     * @param f curve without the factor, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate, above a
     * @param c pole inside the range, in input units, not equal to a or b
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 cauchyPv(FunctionF32 f, float a, float b, float c, int limit, OptionsF32 options) {
        try (Call c0 = new Call(true, f)) {
            c0.run("cauchy_pv", c0.callback(), MemorySegment.NULL, a, b, c, limit, c0.options(options));
            return new IntegralF32(c0.out.get(JAVA_FLOAT, 0), c0.out.get(JAVA_FLOAT, 4), c0.unsigned(8), c0.unsigned(12), Status.values()[c0.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the Cauchy principal value of f(x) / (x - c) over the whole line.
     * @param f curve without the factor, in output units per input unit
     * @param c pole, in input units
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 cauchyPvInfinite(FunctionF32 f, float c, int limit, OptionsF32 options) {
        try (Call c0 = new Call(true, f)) {
            c0.run("cauchy_pv_infinite", c0.callback(), MemorySegment.NULL, c, limit, c0.options(options));
            return new IntegralF32(c0.out.get(JAVA_FLOAT, 0), c0.out.get(JAVA_FLOAT, 4), c0.unsigned(8), c0.unsigned(12), Status.values()[c0.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the qagp rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param points ordered interior break points
     * @param limit workspace capacity: 50, 200 or 1000
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 qagp(FunctionF32 f, float a, float b, float[] points, int limit, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("qagp", c.callback(), MemorySegment.NULL, a, b, c.array(points), size(points.length), limit, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the tanh-sinh rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 tanhSinh(FunctionF32 f, float a, float b, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("tanh_sinh", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the exp-sinh rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 expSinh(FunctionF32 f, float a, float b, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("exp_sinh", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the sinh-sinh rule.
     * @param f curve, in output units per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 sinhSinh(FunctionF32 f, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("sinh_sinh", c.callback(), MemorySegment.NULL, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the romberg rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 romberg(FunctionF32 f, float a, float b, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("romberg", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the adaptive-simpson rule.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 adaptiveSimpson(FunctionF32 f, float a, float b, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("adaptive_simpson", c.callback(), MemorySegment.NULL, a, b, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the trapezoid rule.
     * @param y sample values
     * @param dx sample spacing in input units
     * @return the computed value and any error estimate
     */
    public static float trapezoid(float[] y, float dx) {
        try (Call c = new Call(true, null)) {
            c.run("trapezoid", c.array(y), size(y.length), dx);
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the trapezoid-x rule.
     * @param x sample coordinates
     * @param y sample values
     * @return the computed value and any error estimate
     */
    public static float trapezoidX(float[] x, float[] y) {
        if (x.length != y.length) throw new IllegalArgumentException("x and y lengths differ");
        try (Call c = new Call(true, null)) {
            c.run("trapezoid_x", c.array(x), c.array(y), size(y.length));
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the simpson rule.
     * @param y sample values
     * @param dx sample spacing in input units
     * @return the computed value and any error estimate
     */
    public static float simpson(float[] y, float dx) {
        try (Call c = new Call(true, null)) {
            c.run("simpson", c.array(y), size(y.length), dx);
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the epsilon-limit rule.
     * @param terms sample values
     * @return the computed value and any error estimate
     */
    public static ExtrapolationF32 epsilonLimit(float[] terms) {
        try (Call c = new Call(true, null)) {
            c.run("epsilon_limit", c.array(terms), size(terms.length));
            return new ExtrapolationF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
    /** Returns gaussLegendreOrderCount.
     * @return the requested metadata
     */
    public static long gaussLegendreOrderCount() { return Integer.toUnsignedLong((int) invoke("gauss_legendre_order_count", JAVA_INT)); }
    /** Returns gaussLegendreOrder.
     * @param index zero-based index
     * @return the requested metadata
     */
    public static long gaussLegendreOrder(int index) { return Integer.toUnsignedLong((int) invoke("gauss_legendre_order", JAVA_INT, index)); }
    /** Returns pairPoints.
     * @param pair pair key, 1 to 6
     * @return the requested metadata
     */
    public static long pairPoints(int pair) { return Integer.toUnsignedLong((int) invoke("pair_points", JAVA_INT, pair)); }
    /** Returns version.
     * @return the requested metadata
     */
    public static String version() { return text("version"); }
    /** Returns codeName.
     * @param code error kind code
     * @return the requested metadata
     */
    public static String codeName(int code) { return text("code_name", code); }
    /** Returns errorKind.
     * @param code encoded C error
     * @return the requested metadata
     */
    public static ErrorKind errorKind(int code) { return ErrorKind.values()[(int) invoke("error_kind", JAVA_INT, code) < 8 ? (int) invoke("error_kind", JAVA_INT, code) : 7]; }
    /** Returns errorKindName.
     * @param code encoded C error
     * @return the requested metadata
     */
    public static String errorKindName(int code) { return text("error_kind_name", code); }
    /** Returns statusName.
     * @param status solver stop reason
     * @return the requested metadata
     */
    public static String statusName(Status status) { return text("status_name", status.ordinal()); }
    /** Calls the Ooura sine integral of f(x) sin(omega x) from 0 to infinity.
     * @param f curve, in output units per input unit
     * @param omega angular frequency, above zero, in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral oouraSin(Function f, double omega, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("ooura_sin", c.callback(), MemorySegment.NULL, omega, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the Ooura cosine integral of f(x) cos(omega x) from 0 to infinity.
     * @param f curve, in output units per input unit
     * @param omega angular frequency, above zero, in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral oouraCos(Function f, double omega, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("ooura_cos", c.callback(), MemorySegment.NULL, omega, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the Filon-type integral of f(x) sin(omega x) over a finite range.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param omega angular frequency in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral filonSin(Function f, double a, double b, double omega, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("filon_sin", c.callback(), MemorySegment.NULL, a, b, omega, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the Filon-type integral of f(x) cos(omega x) over a finite range.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param omega angular frequency in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral filonCos(Function f, double a, double b, double omega, Options options) {
        try (Call c = new Call(false, f)) {
            c.run("filon_cos", c.callback(), MemorySegment.NULL, a, b, omega, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the adaptive cubature on a box of 2 to 8 dimensions.
     * @param f integrand of the point
     * @param lower lower limit of each dimension
     * @param upper upper limit of each dimension
     * @param limit box list capacity: 25, 50 or 100
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static Integral cubature(FunctionN f, double[] lower, double[] upper, int limit, Options options) {
        Objects.requireNonNull(lower, "lower");
        Objects.requireNonNull(upper, "upper");
        try (Call c = new Call(false, f)) {
            c.run("cubature", c.callbackN(), MemorySegment.NULL, lower.length, c.array(lower), c.array(upper), limit, c.options(options));
            return new Integral(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8), c.unsigned(16), c.unsigned(20), Status.values()[c.out.get(JAVA_INT, 24)]);
        }
    }
    /** Calls the degree 2 rule on a triangle.
     * @param f integrand of the point
     * @param vertices corners row by row: 6 values
     * @return the integral over the shape
     */
    public static double triangleSym2(FunctionN f, double[] vertices) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(false, f)) {
            c.run("triangle_sym2", c.callbackN(), MemorySegment.NULL, c.array(vertices));
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the degree 2 rule on a tetrahedron.
     * @param f integrand of the point
     * @param vertices corners row by row: 12 values
     * @return the integral over the shape
     */
    public static double tetrahedronSym2(FunctionN f, double[] vertices) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(false, f)) {
            c.run("tetrahedron_sym2", c.callbackN(), MemorySegment.NULL, c.array(vertices));
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the Gauss rule on a triangle.
     * @param f integrand of the point
     * @param vertices corners row by row: 6 values
     * @param order Gauss order
     * @return the integral over the shape
     */
    public static double triangleGauss(FunctionN f, double[] vertices, int order) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(false, f)) {
            c.run("triangle_gauss", c.callbackN(), MemorySegment.NULL, c.array(vertices), order);
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the Gauss rule on a tetrahedron.
     * @param f integrand of the point
     * @param vertices corners row by row: 12 values
     * @param order Gauss order
     * @return the integral over the shape
     */
    public static double tetrahedronGauss(FunctionN f, double[] vertices, int order) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(false, f)) {
            c.run("tetrahedron_gauss", c.callbackN(), MemorySegment.NULL, c.array(vertices), order);
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Calls the Ooura sine integral of f(x) sin(omega x) from 0 to infinity.
     * @param f curve, in output units per input unit
     * @param omega angular frequency, above zero, in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 oouraSin(FunctionF32 f, float omega, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("ooura_sin", c.callback(), MemorySegment.NULL, omega, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the Ooura cosine integral of f(x) cos(omega x) from 0 to infinity.
     * @param f curve, in output units per input unit
     * @param omega angular frequency, above zero, in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 oouraCos(FunctionF32 f, float omega, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("ooura_cos", c.callback(), MemorySegment.NULL, omega, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the Filon-type integral of f(x) sin(omega x) over a finite range.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param omega angular frequency in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 filonSin(FunctionF32 f, float a, float b, float omega, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("filon_sin", c.callback(), MemorySegment.NULL, a, b, omega, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the Filon-type integral of f(x) cos(omega x) over a finite range.
     * @param f curve, in output units per input unit
     * @param a start coordinate
     * @param b end coordinate
     * @param omega angular frequency in radians per input unit
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 filonCos(FunctionF32 f, float a, float b, float omega, OptionsF32 options) {
        try (Call c = new Call(true, f)) {
            c.run("filon_cos", c.callback(), MemorySegment.NULL, a, b, omega, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the adaptive cubature on a box of 2 to 8 dimensions.
     * @param f integrand of the point
     * @param lower lower limit of each dimension
     * @param upper upper limit of each dimension
     * @param limit box list capacity: 25, 50 or 100
     * @param options accuracy and callback budget
     * @return the computed value and any error estimate
     */
    public static IntegralF32 cubature(FunctionNF32 f, float[] lower, float[] upper, int limit, OptionsF32 options) {
        Objects.requireNonNull(lower, "lower");
        Objects.requireNonNull(upper, "upper");
        try (Call c = new Call(true, f)) {
            c.run("cubature", c.callbackN(), MemorySegment.NULL, lower.length, c.array(lower), c.array(upper), limit, c.options(options));
            return new IntegralF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4), c.unsigned(8), c.unsigned(12), Status.values()[c.out.get(JAVA_INT, 16)]);
        }
    }
    /** Calls the degree 2 rule on a triangle.
     * @param f integrand of the point
     * @param vertices corners row by row: 6 values
     * @return the integral over the shape
     */
    public static float triangleSym2(FunctionNF32 f, float[] vertices) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(true, f)) {
            c.run("triangle_sym2", c.callbackN(), MemorySegment.NULL, c.array(vertices));
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the degree 2 rule on a tetrahedron.
     * @param f integrand of the point
     * @param vertices corners row by row: 12 values
     * @return the integral over the shape
     */
    public static float tetrahedronSym2(FunctionNF32 f, float[] vertices) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(true, f)) {
            c.run("tetrahedron_sym2", c.callbackN(), MemorySegment.NULL, c.array(vertices));
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the Gauss rule on a triangle.
     * @param f integrand of the point
     * @param vertices corners row by row: 6 values
     * @param order Gauss order
     * @return the integral over the shape
     */
    public static float triangleGauss(FunctionNF32 f, float[] vertices, int order) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(true, f)) {
            c.run("triangle_gauss", c.callbackN(), MemorySegment.NULL, c.array(vertices), order);
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Calls the Gauss rule on a tetrahedron.
     * @param f integrand of the point
     * @param vertices corners row by row: 12 values
     * @param order Gauss order
     * @return the integral over the shape
     */
    public static float tetrahedronGauss(FunctionNF32 f, float[] vertices, int order) {
        Objects.requireNonNull(vertices, "vertices");
        try (Call c = new Call(true, f)) {
            c.run("tetrahedron_gauss", c.callbackN(), MemorySegment.NULL, c.array(vertices), order);
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** A value and its standard uncertainty.
     * @param value the value
     * @param uncertainty the standard uncertainty
     */
    public record Uncertain(double value, double uncertainty) {}
    /** A float value and its standard uncertainty.
     * @param value the value
     * @param uncertainty the standard uncertainty
     */
    public record UncertainF32(float value, float uncertainty) {}
    private static void same(int... lengths) {
        for (int n : lengths) if (n != lengths[0]) throw new IllegalArgumentException("arrays must have equal lengths");
    }
    /** Returns the trapezoid weights for the coordinates x.
     * @param x samples
     * @return the result
     */
    public static double[] weightsTrapezoidX(double[] x) {
        same(x.length);
        try (Call c = new Call(false, null)) {
            MemorySegment buf = c.arena.allocate(8L * x.length, 8);
            c.runTo("weights_trapezoid_x", buf, c.array(x), size(x.length));
            return buf.toArray(JAVA_DOUBLE);
        }
    }
    /** Returns the running trapezoid integral at each coordinate.
     * @param x samples
     * @param y samples
     * @return the result
     */
    public static double[] cumulativeTrapezoidX(double[] x, double[] y) {
        same(x.length, y.length);
        try (Call c = new Call(false, null)) {
            MemorySegment buf = c.arena.allocate(8L * x.length, 8);
            c.runTo("cumulative_trapezoid_x", buf, c.array(x), c.array(y), size(x.length));
            return buf.toArray(JAVA_DOUBLE);
        }
    }
    /** Returns the running trapezoid integral for equal spacing dx.
     * @param y samples
     * @param dx scalar input
     * @return the result
     */
    public static double[] cumulativeTrapezoid(double[] y, double dx) {
        same(y.length);
        try (Call c = new Call(false, null)) {
            MemorySegment buf = c.arena.allocate(8L * y.length, 8);
            c.runTo("cumulative_trapezoid", buf, c.array(y), size(y.length), dx);
            return buf.toArray(JAVA_DOUBLE);
        }
    }
    /** Returns the Simpson weights for the coordinates x.
     * @param x samples
     * @return the result
     */
    public static double[] weightsSimpsonX(double[] x) {
        same(x.length);
        try (Call c = new Call(false, null)) {
            MemorySegment buf = c.arena.allocate(8L * x.length, 8);
            c.runTo("weights_simpson_x", buf, c.array(x), size(x.length));
            return buf.toArray(JAVA_DOUBLE);
        }
    }
    /** Returns the running Simpson integral at each coordinate.
     * @param x samples
     * @param y samples
     * @return the result
     */
    public static double[] cumulativeSimpsonX(double[] x, double[] y) {
        same(x.length, y.length);
        try (Call c = new Call(false, null)) {
            MemorySegment buf = c.arena.allocate(8L * x.length, 8);
            c.runTo("cumulative_simpson_x", buf, c.array(x), c.array(y), size(x.length));
            return buf.toArray(JAVA_DOUBLE);
        }
    }
    /** Returns the weights for the area between the limits a and b.
     * @param x samples
     * @param a scalar input
     * @param b scalar input
     * @return the result
     */
    public static double[] weightsBetween(double[] x, double a, double b) {
        same(x.length);
        try (Call c = new Call(false, null)) {
            MemorySegment buf = c.arena.allocate(8L * x.length, 8);
            c.runTo("weights_between", buf, c.array(x), size(x.length), a, b);
            return buf.toArray(JAVA_DOUBLE);
        }
    }
    /** Calls the Simpson rule with supplied coordinates.
     * @param x samples
     * @param y samples
     * @return the result
     */
    public static double simpsonX(double[] x, double[] y) {
        same(x.length, y.length);
        try (Call c = new Call(false, null)) {
            c.run("simpson_x", c.array(x), c.array(y), size(x.length));
            return c.out.get(JAVA_DOUBLE, 0);
        }
    }
    /** Returns the trapezoid integral and its standard uncertainty.
     * @param x samples
     * @param y samples
     * @param uY samples
     * @return the result
     */
    public static Uncertain trapezoidXU(double[] x, double[] y, double[] uY) {
        same(x.length, y.length, uY.length);
        try (Call c = new Call(false, null)) {
            c.run("trapezoid_x_u", c.array(x), c.array(y), c.array(uY), size(x.length));
            return new Uncertain(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the Simpson integral and its standard uncertainty.
     * @param x samples
     * @param y samples
     * @param uY samples
     * @return the result
     */
    public static Uncertain simpsonXU(double[] x, double[] y, double[] uY) {
        same(x.length, y.length, uY.length);
        try (Call c = new Call(false, null)) {
            c.run("simpson_x_u", c.array(x), c.array(y), c.array(uY), size(x.length), c.arena.allocate(8L * x.length, 8));
            return new Uncertain(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the weighted integral and its uncertainty for a covariance matrix (n * n values, row by row).
     * @param weights samples
     * @param y samples
     * @param cov covariance matrix, row by row
     * @return the result
     */
    public static Uncertain integralUCov(double[] weights, double[] y, double[] cov) {
        same(weights.length, y.length);
        if ((long) weights.length * weights.length != cov.length) throw new IllegalArgumentException("cov must hold n * n values");
        try (Call c = new Call(false, null)) {
            c.run("integral_u_cov", c.array(weights), c.array(y), c.array(cov), size(weights.length));
            return new Uncertain(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the weighted integral and its uncertainty with a common uncertainty.
     * @param weights samples
     * @param y samples
     * @param uY samples
     * @param uCommon scalar input
     * @return the result
     */
    public static Uncertain integralUWithCommon(double[] weights, double[] y, double[] uY, double uCommon) {
        same(weights.length, y.length, uY.length);
        try (Call c = new Call(false, null)) {
            c.run("integral_u_with_common", c.array(weights), c.array(y), c.array(uY), size(weights.length), uCommon);
            return new Uncertain(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the trapezoid integral and its uncertainty when x and y are uncertain.
     * @param x samples
     * @param uX samples
     * @param y samples
     * @param uY samples
     * @return the result
     */
    public static Uncertain trapezoidXyU(double[] x, double[] uX, double[] y, double[] uY) {
        same(x.length, uX.length, y.length, uY.length);
        try (Call c = new Call(false, null)) {
            c.run("trapezoid_xy_u", c.array(x), c.array(uX), c.array(y), c.array(uY), size(x.length));
            return new Uncertain(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the peak area over a straight baseline and its uncertainty.
     * @param x samples
     * @param y samples
     * @param uY samples
     * @param iStart first peak index
     * @param iEnd last peak index
     * @param nBase samples in each baseline window
     * @return the result
     */
    public static Uncertain peakAreaWithBaseline(double[] x, double[] y, double[] uY, int iStart, int iEnd, int nBase) {
        same(x.length, y.length, uY.length);
        try (Call c = new Call(false, null)) {
            c.run("peak_area_with_baseline", c.array(x), c.array(y), c.array(uY), size(x.length), size(iStart), size(iEnd), size(nBase));
            return new Uncertain(c.out.get(JAVA_DOUBLE, 0), c.out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Returns the trapezoid weights for the coordinates x.
     * @param x samples
     * @return the result
     */
    public static float[] weightsTrapezoidX(float[] x) {
        same(x.length);
        try (Call c = new Call(true, null)) {
            MemorySegment buf = c.arena.allocate(4L * x.length, 8);
            c.runTo("weights_trapezoid_x", buf, c.array(x), size(x.length));
            return buf.toArray(JAVA_FLOAT);
        }
    }
    /** Returns the running trapezoid integral at each coordinate.
     * @param x samples
     * @param y samples
     * @return the result
     */
    public static float[] cumulativeTrapezoidX(float[] x, float[] y) {
        same(x.length, y.length);
        try (Call c = new Call(true, null)) {
            MemorySegment buf = c.arena.allocate(4L * x.length, 8);
            c.runTo("cumulative_trapezoid_x", buf, c.array(x), c.array(y), size(x.length));
            return buf.toArray(JAVA_FLOAT);
        }
    }
    /** Returns the running trapezoid integral for equal spacing dx.
     * @param y samples
     * @param dx scalar input
     * @return the result
     */
    public static float[] cumulativeTrapezoid(float[] y, float dx) {
        same(y.length);
        try (Call c = new Call(true, null)) {
            MemorySegment buf = c.arena.allocate(4L * y.length, 8);
            c.runTo("cumulative_trapezoid", buf, c.array(y), size(y.length), dx);
            return buf.toArray(JAVA_FLOAT);
        }
    }
    /** Returns the Simpson weights for the coordinates x.
     * @param x samples
     * @return the result
     */
    public static float[] weightsSimpsonX(float[] x) {
        same(x.length);
        try (Call c = new Call(true, null)) {
            MemorySegment buf = c.arena.allocate(4L * x.length, 8);
            c.runTo("weights_simpson_x", buf, c.array(x), size(x.length));
            return buf.toArray(JAVA_FLOAT);
        }
    }
    /** Returns the running Simpson integral at each coordinate.
     * @param x samples
     * @param y samples
     * @return the result
     */
    public static float[] cumulativeSimpsonX(float[] x, float[] y) {
        same(x.length, y.length);
        try (Call c = new Call(true, null)) {
            MemorySegment buf = c.arena.allocate(4L * x.length, 8);
            c.runTo("cumulative_simpson_x", buf, c.array(x), c.array(y), size(x.length));
            return buf.toArray(JAVA_FLOAT);
        }
    }
    /** Returns the weights for the area between the limits a and b.
     * @param x samples
     * @param a scalar input
     * @param b scalar input
     * @return the result
     */
    public static float[] weightsBetween(float[] x, float a, float b) {
        same(x.length);
        try (Call c = new Call(true, null)) {
            MemorySegment buf = c.arena.allocate(4L * x.length, 8);
            c.runTo("weights_between", buf, c.array(x), size(x.length), a, b);
            return buf.toArray(JAVA_FLOAT);
        }
    }
    /** Calls the Simpson rule with supplied coordinates.
     * @param x samples
     * @param y samples
     * @return the result
     */
    public static float simpsonX(float[] x, float[] y) {
        same(x.length, y.length);
        try (Call c = new Call(true, null)) {
            c.run("simpson_x", c.array(x), c.array(y), size(x.length));
            return c.out.get(JAVA_FLOAT, 0);
        }
    }
    /** Returns the trapezoid integral and its standard uncertainty.
     * @param x samples
     * @param y samples
     * @param uY samples
     * @return the result
     */
    public static UncertainF32 trapezoidXU(float[] x, float[] y, float[] uY) {
        same(x.length, y.length, uY.length);
        try (Call c = new Call(true, null)) {
            c.run("trapezoid_x_u", c.array(x), c.array(y), c.array(uY), size(x.length));
            return new UncertainF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
    /** Returns the Simpson integral and its standard uncertainty.
     * @param x samples
     * @param y samples
     * @param uY samples
     * @return the result
     */
    public static UncertainF32 simpsonXU(float[] x, float[] y, float[] uY) {
        same(x.length, y.length, uY.length);
        try (Call c = new Call(true, null)) {
            c.run("simpson_x_u", c.array(x), c.array(y), c.array(uY), size(x.length), c.arena.allocate(4L * x.length, 8));
            return new UncertainF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
    /** Returns the weighted integral and its uncertainty for a covariance matrix (n * n values, row by row).
     * @param weights samples
     * @param y samples
     * @param cov covariance matrix, row by row
     * @return the result
     */
    public static UncertainF32 integralUCov(float[] weights, float[] y, float[] cov) {
        same(weights.length, y.length);
        if ((long) weights.length * weights.length != cov.length) throw new IllegalArgumentException("cov must hold n * n values");
        try (Call c = new Call(true, null)) {
            c.run("integral_u_cov", c.array(weights), c.array(y), c.array(cov), size(weights.length));
            return new UncertainF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
    /** Returns the weighted integral and its uncertainty with a common uncertainty.
     * @param weights samples
     * @param y samples
     * @param uY samples
     * @param uCommon scalar input
     * @return the result
     */
    public static UncertainF32 integralUWithCommon(float[] weights, float[] y, float[] uY, float uCommon) {
        same(weights.length, y.length, uY.length);
        try (Call c = new Call(true, null)) {
            c.run("integral_u_with_common", c.array(weights), c.array(y), c.array(uY), size(weights.length), uCommon);
            return new UncertainF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
    /** Returns the trapezoid integral and its uncertainty when x and y are uncertain.
     * @param x samples
     * @param uX samples
     * @param y samples
     * @param uY samples
     * @return the result
     */
    public static UncertainF32 trapezoidXyU(float[] x, float[] uX, float[] y, float[] uY) {
        same(x.length, uX.length, y.length, uY.length);
        try (Call c = new Call(true, null)) {
            c.run("trapezoid_xy_u", c.array(x), c.array(uX), c.array(y), c.array(uY), size(x.length));
            return new UncertainF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
    /** Returns the peak area over a straight baseline and its uncertainty.
     * @param x samples
     * @param y samples
     * @param uY samples
     * @param iStart first peak index
     * @param iEnd last peak index
     * @param nBase samples in each baseline window
     * @return the result
     */
    public static UncertainF32 peakAreaWithBaseline(float[] x, float[] y, float[] uY, int iStart, int iEnd, int nBase) {
        same(x.length, y.length, uY.length);
        try (Call c = new Call(true, null)) {
            c.run("peak_area_with_baseline", c.array(x), c.array(y), c.array(uY), size(x.length), size(iStart), size(iEnd), size(nBase));
            return new UncertainF32(c.out.get(JAVA_FLOAT, 0), c.out.get(JAVA_FLOAT, 4));
        }
    }
}
