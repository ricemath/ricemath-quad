package com.ricemath.quad;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Replays the sampled-data reference file of tests/data and tests one invalid input. */
public final class SampledTest {
    private SampledTest() {}

    private static double[] list(String s) {
        return Arrays.stream(s.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static void close(double got, double want, double scale, String what) {
        if (!(Math.abs(got - want) <= 1e-13 * scale)) throw new AssertionError(what + ": " + got + " vs " + want);
    }

    private static void closeAll(double[] got, double[] want, double scale, String what) {
        if (got.length != want.length) throw new AssertionError(what + ": length");
        for (int i = 0; i < got.length; i++) close(got[i], want[i], scale, what + "[" + i + "]");
    }

    private static double maxAbs(double[] v) {
        return Arrays.stream(v).map(Math::abs).max().orElse(0.0);
    }

    /** Runs the replay.
     * @param args unused
     * @throws Exception if the file cannot be read or a value differs
     */
    public static void main(String[] args) throws Exception {
        int cases = 0;
        int peaks = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/sampled_cases.tsv"))) {
            if (line.startsWith("#")) continue;
            String[] r = line.split("\t");
            if (r[0].equals("case")) {
                double[] x = list(r[2]);
                double[] y = list(r[3]);
                double[] uy = list(r[4]);
                double[] ux = list(r[5]);
                double scale = Double.parseDouble(r[12]);
                String n = r[1];
                double[] wt = list(r[7]);
                double[] ws = list(r[9]);
                closeAll(Quad.weightsTrapezoidX(x), wt, maxAbs(wt), n);
                closeAll(Quad.weightsSimpsonX(x), ws, maxAbs(ws), n);
                close(Quad.simpsonX(x, y), Double.parseDouble(r[10]), scale, n);
                closeAll(Quad.cumulativeTrapezoidX(x, y), list(r[8]), scale, n);
                closeAll(Quad.cumulativeSimpsonX(x, y), list(r[11]), scale, n);
                double u13 = Double.parseDouble(r[13]);
                close(Quad.trapezoidXU(x, y, uy).uncertainty(), u13, u13, n);
                var s = Quad.simpsonXU(x, y, uy);
                double u14 = Double.parseDouble(r[14]);
                close(s.value(), Double.parseDouble(r[10]), scale, n);
                close(s.uncertainty(), u14, u14, n);
                double u17 = Double.parseDouble(r[17]);
                close(Quad.trapezoidXyU(x, ux, y, uy).uncertainty(), u17, u17, n);
                double u16 = Double.parseDouble(r[16]);
                close(Quad.integralUWithCommon(wt, y, uy, 0.05).uncertainty(), u16, u16, n);
                if (!r[6].equals("-")) {
                    double u15 = Double.parseDouble(r[15]);
                    close(Quad.integralUCov(wt, y, list(r[6])).uncertainty(), u15, Math.max(u15, 1e-3), n);
                }
                cases++;
            } else if (r[0].equals("peak")) {
                var p = Quad.peakAreaWithBaseline(list(r[2]), list(r[3]), list(r[4]),
                    Integer.parseInt(r[5]), Integer.parseInt(r[6]), Integer.parseInt(r[7]));
                close(p.value(), Double.parseDouble(r[8]), Double.parseDouble(r[9]), r[1]);
                close(p.uncertainty(), Double.parseDouble(r[10]), Double.parseDouble(r[10]), r[1]);
                peaks++;
            }
        }
        if (cases != 40 || peaks != 10) throw new AssertionError("reference rows missing");
        // The float overload runs through the same export.
        var f = Quad.trapezoidXU(new float[] {0f, 1f, 3f}, new float[] {1f, 2f, 4f}, new float[] {0.1f, 0.1f, 0.1f});
        if (Math.abs(f.value() - 7.5f) > 1e-6) throw new AssertionError("float value");
        try {
            Quad.simpsonX(new double[] {0, 1, 1}, new double[] {1, 1, 1});
            throw new AssertionError("no exception for equal coordinates");
        } catch (QuadException expected) {
            // The error crossed the C call as a code, not as an exception.
        }
        System.out.println("Java sampled OK: " + cases + " cases, " + peaks + " peaks");
    }
}
