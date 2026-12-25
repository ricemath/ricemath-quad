package com.ricemath.quad;

import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

/** Exercises public callbacks, errors, rule orders, break points and concurrent calls. */
public final class BehaviorTest {
    private BehaviorTest() {}
    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    private static void near(double actual, double expected, double tolerance) {
        check(Math.abs(actual - expected) <= tolerance, actual + " != " + expected);
    }
    private static void solve() {
        var o = Quad.optionsDefault();
        var f = Quad.optionsDefaultF32();
        near(Quad.qags(x -> x * x, 0.0, 1.0, 50, o).value(), 1.0 / 3, 1e-14);
        near(Quad.qags(x -> x * x, 0.0f, 1.0f, 50, f).value(), 1.0 / 3, 1e-6);
        near(Quad.qagp(x -> Math.abs(x - 0.25), 0.0, 1.0, new double[]{0.25}, 50, o).value(), 0.3125, 1e-14);
        near(Quad.qagp(x -> Math.abs(x - 0.25f), 0.0f, 1.0f, new float[]{0.25f}, 50, f).value(), 0.3125, 1e-6);
    }
    private static double parse(String t) {
        return t.equals("nan") ? Double.NaN : t.equals("inf") ? Double.POSITIVE_INFINITY : Double.parseDouble(t);
    }
    private static void principalValue() throws Exception {
        // Given the mpmath rows, when each call runs, then it is within 4 times the tolerance of the Rust test.
        int valid = 0, invalid = 0;
        for (String line : java.nio.file.Files.readAllLines(java.nio.file.Path.of("tests/fixtures/principal_value.tsv"))) {
            if (line.startsWith("#") || line.startsWith("routine")) continue;
            String[] p = line.split("\t");
            int n = Integer.parseInt(p[2]);
            double a = parse(p[3]), b = parse(p[4]), c = parse(p[5]), want = parse(p[6]);
            Quad.Function f = switch (p[1]) {
                case "const" -> x -> 1.0;
                case "pow" -> x -> Math.pow(x, n);
                case "exp" -> Math::exp;
                default -> x -> 1.0 / (1.0 + x * x);
            };
            var o = new Quad.Options(parse(p[7]), parse(p[8]), 200000);
            boolean infinite = p[0].equals("cpv_inf");
            if (p[9].equals("invalid")) {
                boolean rejected = false;
                try { if (infinite) Quad.cauchyPvInfinite(f, c, 200, o); else Quad.cauchyPv(f, a, b, c, 200, o); }
                catch (QuadException e) { rejected = true; }
                check(rejected, "invalid row accepted: " + line);
                invalid++;
                continue;
            }
            var r = infinite ? Quad.cauchyPvInfinite(f, c, 200, o) : Quad.cauchyPv(f, a, b, c, 200, o);
            near(r.value(), want, 4.0 * Math.max(o.epsabs(), o.epsrel() * Math.abs(want)) + 1e-12 * Math.max(1.0, Math.abs(want)));
            valid++;
        }
        check(valid >= 30 && invalid == 5, "rows " + valid + " " + invalid);
        near(Quad.cauchyPv(x -> 1.0, 0.0, 1.0, 0.25, 200, Quad.optionsDefault()).value(), 1.0986122886681098, 1e-9);
        near(Quad.cauchyPv(x -> 1.0f, 0.0f, 1.0f, 0.25f, 200, Quad.optionsDefaultF32()).value(), Math.log(3.0), 1e-4);
        near(Quad.cauchyPvInfinite(x -> 1.0f / (1.0f + x * x), 0.0f, 200, Quad.optionsDefaultF32()).value(), 0.0, 1e-4);
        // Given a callback that throws, then the exception comes back and does not cross the C call.
        boolean thrown = false;
        try { Quad.cauchyPv(x -> { throw new IllegalStateException("boom"); }, 0.0, 1.0, 0.5, 200, Quad.optionsDefault()); }
        catch (IllegalStateException e) { thrown = true; }
        check(thrown, "callback exception");
    }
    private static void oscillatingAndMulti() {
        var o = new Quad.Options(1e-11, 1e-11, 200000);
        var f = Quad.optionsDefaultF32();
        near(Quad.oouraSin(x -> 1.0 / x, 1.0, o).value(), Math.PI / 2, 1e-9);
        near(Quad.oouraCos(x -> 1.0 / (1.0 + x * x), 1.0, o).value(), Math.PI / 2 / Math.E, 1e-9);
        near(Quad.filonSin(x -> x, 0.0, 1.0, 10.0, o).value(), (Math.sin(10.0) - 10.0 * Math.cos(10.0)) / 100.0, 1e-9);
        near(Quad.filonCos(x -> 1.0, 0.0, 1.0, 10.0, o).value(), Math.sin(10.0) / 10.0, 1e-9);
        near(Quad.oouraSin(x -> 1.0f / x, 1.0f, f).value(), Math.PI / 2, 1e-3);
        near(Quad.filonSin(x -> 1.0f, 0.0f, 1.0f, 2.0f, f).value(), (1.0 - Math.cos(2.0)) / 2.0, 1e-5);
        boolean rejected = false;
        try { Quad.oouraSin(x -> x, 0.0, o); } catch (QuadException e) { rejected = true; }
        check(rejected, "ooura omega 0 must fail");
        var cube = Quad.cubature(x -> Math.exp(x[0] + x[1] + x[2]), new double[]{0, 0, 0}, new double[]{1, 1, 1}, 100,
            new Quad.Options(0.0, 1e-8, 1000000));
        near(cube.value(), Math.pow(Math.E - 1.0, 3), 1e-6);
        var cubeF = Quad.cubature(x -> x[0] * x[1], new float[]{0f, 0f}, new float[]{1f, 1f}, 50, f);
        near(cubeF.value(), 0.25, 1e-5);
        var tri = new double[]{0, 0, 1, 0, 0, 1};
        near(Quad.triangleSym2(x -> 1.0, tri), 0.5, 1e-14);
        near(Quad.triangleGauss(x -> x[0], tri, 4), 1.0 / 6, 1e-14);
        var tet = new double[]{0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1};
        near(Quad.tetrahedronSym2(x -> 1.0, tet), 1.0 / 6, 1e-14);
        near(Quad.tetrahedronGauss(x -> 1.0, tet, 4), 1.0 / 6, 1e-14);
        near(Quad.triangleSym2(x -> 1.0f, new float[]{0, 0, 1, 0, 0, 1}), 0.5, 1e-6);
        near(Quad.tetrahedronGauss(x -> 1.0f, new float[]{0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1}, 4), 1.0 / 6, 1e-6);
        boolean bad = false;
        try { Quad.cubature(x -> 1.0, new double[]{0.0}, new double[]{1.0}, 100, o); } catch (QuadException e) { bad = true; }
        check(bad, "one dimension must fail");
        bad = false;
        try { Quad.triangleGauss(x -> 1.0, tri, 0); } catch (QuadException e) { bad = true; }
        check(bad, "order 0 must fail");
        boolean thrown = false;
        try { Quad.cubature(x -> { throw new IllegalStateException("callback"); }, new double[]{0, 0}, new double[]{1, 1}, 50, o); }
        catch (IllegalStateException e) { thrown = true; }
        check(thrown, "callback exception must reach the caller");
    }
    /** Runs behavioral checks.
     * @param args unused
     * @throws Exception if a thread fails
     */
    public static void main(String[] args) throws Exception {
        solve();
        oscillatingAndMulti();
        principalValue();
        var options = Quad.optionsDefault();
        for (int i = 0; i < Quad.gaussLegendreOrderCount(); i++) {
            int n = (int) Quad.gaussLegendreOrder(i);
            near(Quad.gaussLegendre(x -> x, 0.0, 1.0, n), 0.5, 1e-14);
            near(Quad.gaussLegendre(x -> x, 0.0f, 1.0f, n), 0.5, 1e-6);
        }
        for (int pair = 1; pair <= 6; pair++) {
            var r = Quad.gaussKronrod(x -> x * x, 1.0, 0.0, pair);
            var f = Quad.gaussKronrod(x -> x * x, 0.0f, 1.0f, pair);
            near(r.result(), -1.0 / 3, 1e-14); near(f.result(), 1.0 / 3, 1e-6);
            check(r.evaluations() == Quad.pairPoints(pair), "point count");
        }
        try {
            Quad.qag(x -> x, 0.0, 1.0, 0, 50, options);
            throw new AssertionError("invalid pair accepted");
        } catch (QuadException e) {
            check(e.kind == Quad.ErrorKind.INVALID_INPUT && e.field.equals("pair"), e.toString());
            check(!e.reason.isEmpty() && e.getMessage().contains("expected=") && e.getMessage().contains("INVALID_INPUT"), "missing detail");
        }
        try {
            Quad.qags(x -> Double.NaN, 0.0, 1.0, 50, options);
            throw new AssertionError("NaN accepted");
        } catch (QuadException e) {
            check(e.kind == Quad.ErrorKind.NON_FINITE_VALUE && e.field.equals("f"), e.toString());
            check(Double.isNaN(e.foundValue), "non-finite detail");
        }
        try {
            Quad.qagp(x -> x, 0.0, 1.0, new double[]{2.0}, 50, options);
            throw new AssertionError("bad break point accepted");
        } catch (QuadException e) { check(e.kind == Quad.ErrorKind.INVALID_INPUT, "point error kind"); }
        try {
            Quad.trapezoidX(new double[]{0, 1}, new double[]{0});
            throw new AssertionError("mismatched slices accepted");
        } catch (IllegalArgumentException expected) { /* lengths are checked before C reads memory */ }
        for (boolean single : new boolean[]{false, true}) {
            RuntimeException marker = new IllegalStateException("callback marker");
            AtomicInteger calls = new AtomicInteger();
            try {
                if (single) Quad.qags(x -> { calls.incrementAndGet(); throw marker; }, 0f, 1f, 50, Quad.optionsDefaultF32());
                else Quad.qags(x -> { calls.incrementAndGet(); throw marker; }, 0.0, 1.0, 50, options);
                throw new AssertionError("callback exception lost");
            } catch (RuntimeException e) { check(e == marker && calls.get() == 1, "callback identity and immediate stop"); }
        }
        AssertionError marker = new AssertionError("callback error");
        try {
            Quad.qags(x -> { throw marker; }, 0.0, 1.0, 50, options);
            throw new AssertionError("callback error lost");
        } catch (AssertionError error) { check(error == marker, "callback Error identity"); }
        AtomicInteger calls = new AtomicInteger();
        near(Quad.qags(x -> { calls.incrementAndGet(); return x; }, 1.0, 1.0, 50, options).value(), 0, 0);
        check(calls.get() == 0, "empty interval called f");
        try {
            Quad.trapezoid(new double[0], 1.0);
            throw new AssertionError("empty data accepted");
        } catch (QuadException e) { check(e.kind == Quad.ErrorKind.INVALID_INPUT, "empty data error"); }
        near(Quad.trapezoid(new double[]{2.0}, 1.0), 0, 0);
        check(!Quad.version().isEmpty() && Quad.errorKind(3) == Quad.ErrorKind.INVALID_INPUT && !Quad.errorKindName(3).isEmpty(), "metadata");
        check(!Quad.codeName(3).isEmpty() && !Quad.statusName(Quad.Status.CONVERGED).isEmpty(), "names");
        ExecutorService pool = Executors.newFixedThreadPool(4);
        CountDownLatch ready = new CountDownLatch(4), start = new CountDownLatch(1);
        try {
            Future<?>[] jobs = new Future<?>[4];
            for (int i = 0; i < 4; i++) jobs[i] = pool.submit(() -> {
                ready.countDown();
                try { start.await(); } catch (InterruptedException e) { Thread.currentThread().interrupt(); throw new AssertionError(e); }
                for (int j = 0; j < 20; j++) solve();
            });
            check(ready.await(5, TimeUnit.SECONDS), "four workers ready"); start.countDown();
            for (var job : jobs) job.get(10, TimeUnit.SECONDS);
        } finally { start.countDown(); pool.shutdownNow(); }
        System.out.println("Java behavior OK: errors, callbacks, rules, QAGP and 4 threads");
    }
}
