package com.ricemath.nbody;

import java.nio.file.Files;
import java.nio.file.Path;

/** Offline tests of the uncertain overloads; failures throw regardless of the VM assertion setting. */
public final class UncertainTest {
    private UncertainTest() { }

    static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    static double[] list(String s) {
        String[] p = s.split(",");
        double[] a = new double[p.length];
        for (int i = 0; i < p.length; i++) a[i] = Double.parseDouble(p[i]);
        return a;
    }

    static void close(double got, double want, String what) {
        double scale = Math.max(Math.abs(want), Double.MIN_NORMAL);
        require(Math.abs(got - want) <= 1e-9 * scale, what + ": got " + got + ", want " + want);
    }

    static Measured[] measured(double[] v, double[] u) {
        Measured[] m = new Measured[v.length];
        for (int i = 0; i < v.length; i++) m[i] = new Measured(v[i], u[i]);
        return m;
    }

    // Given plain calls with double and float arguments, when compiled and run, then no overload is ambiguous
    // and the bits are the plain ones.
    static void plainCalls() {
        double d = NBody.hillRadius(1.0, 0.1, 1e-3, 1.0);
        float f = NBody.hillRadius(1.0f, 0.1f, 1e-3f, 1.0f);
        double w = NBody.changeoverWeight(0.5, 1.0);
        float wf = NBody.changeoverWeight(0.5f, 1.0f);
        double dw = NBody.changeoverWeightDerivative(0.5, 1.0);
        float dwf = NBody.changeoverWeightDerivative(0.5f, 1.0f);
        double m = NBody.mutualHillRadius(1.0, 1.1, 1e-3, 1e-3, 1.0);
        float mf = NBody.mutualHillRadius(1.0f, 1.1f, 1e-3f, 1e-3f, 1.0f);
        double[] h = NBody.henonUnitsHm86(2.0, 3.0, 1.0);
        float[] hf = NBody.henonUnitsHm86(2.0f, 3.0f, 1.0f);
        require(d > 0 && f > 0 && w > 0 && wf > 0 && dw > 0 && dwf > 0 && m > 0 && mf > 0, "plain values");
        require(h.length == 3 && hf.length == 3, "plain henon");
        Uncertain u = NBody.hillRadius(Measured.exact(1.0), Measured.exact(0.1), Measured.exact(1e-3),
            Measured.exact(1.0));
        require(Double.doubleToRawLongBits(u.value()) == Double.doubleToRawLongBits(d), "value bits");
        require(u.stdDev() == 0.0, "exact inputs give std_dev 0");
        System.out.println("plainCalls: PASS");
    }

    // Given the reference table, when the overloads run, then value, std_dev and gradient agree with it.
    static void reference() throws Exception {
        int rows = 0;
        String[] lines = Files.readString(Path.of("tests/data/uncertain_reference.tsv")).split("\n");
        for (int k = 2; k < lines.length; k++) {
            if (lines[k].isBlank()) continue;
            String[] f = lines[k].split("\t");
            double[] v = list(f[2]), u = list(f[3]), grad = list(f[5]);
            double value = Double.parseDouble(f[4]), sd = Double.parseDouble(f[6]);
            Measured[] m = measured(v, u);
            String what = f[0] + " case " + f[1];
            Uncertain r;
            double plain;
            switch (f[0]) {
                case "hill_radius" -> {
                    r = NBody.hillRadius(m[0], m[1], m[2], m[3]);
                    plain = NBody.hillRadius(v[0], v[1], v[2], v[3]);
                }
                case "changeover_weight" -> {
                    r = NBody.changeoverWeight(m[0], m[1]);
                    plain = NBody.changeoverWeight(v[0], v[1]);
                }
                case "changeover_weight_derivative" -> {
                    r = NBody.changeoverWeightDerivative(m[0], m[1]);
                    plain = NBody.changeoverWeightDerivative(v[0], v[1]);
                }
                case "mutual_hill_radius" -> {
                    r = NBody.mutualHillRadius(m[0], m[1], m[2], m[3], m[4]);
                    plain = NBody.mutualHillRadius(v[0], v[1], v[2], v[3], v[4]);
                }
                default -> {
                    UnitSystemUncertain s = NBody.henonUnitsHm86(m[0], m[1], m[2]);
                    double[] p = NBody.henonUnitsHm86(v[0], v[1], v[2]);
                    switch (f[0]) {
                        case "henon_units_hm86_length" -> { r = s.length(); plain = p[0]; }
                        case "henon_units_hm86_mass" -> { r = s.mass(); plain = p[1]; }
                        default -> { r = s.time(); plain = p[2]; }
                    }
                }
            }
            require(Double.doubleToRawLongBits(r.value()) == Double.doubleToRawLongBits(plain), what + ": bits");
            close(r.value(), value, what);
            close(r.stdDev(), sd, what);
            double[] g = r.gradient();
            require(g.length == grad.length, what + ": gradient length");
            for (int i = 0; i < g.length; i++) {
                if (grad[i] == 0.0) require(g[i] == 0.0, what + " gradient " + i);
                else close(g[i], grad[i], what + " gradient " + i);
            }
            rows++;
        }
        require(rows == 14, "rows " + rows);
        System.out.println("reference: PASS (" + rows + " rows)");
    }

    // Given a bad std_dev, a bad input or a near-limit input, when the method runs, then the exception names
    // the reason, or the result carries the near_limit warning.
    static void errorsAndWarnings() {
        try {
            new Measured(1.0, -1.0);
            throw new AssertionError("negative std_dev accepted");
        } catch (NBodyException e) {
            require(e.kind() == ErrorKind.BAD_STD_DEV && e.getMessage().contains("std_dev"), "bad std_dev");
        }
        try {
            new Measured(1.0, Double.NaN);
            throw new AssertionError("NaN std_dev accepted");
        } catch (NBodyException e) {
            require(e.field().equals("std_dev"), "NaN std_dev");
        }
        try {
            NBody.hillRadiusPropagate(new double[] {1.0, 0.1, 1e-3, 1.0}, new double[] {0.0, 0.0, Double.POSITIVE_INFINITY, 0.0},
                null);
            throw new AssertionError("infinite std_dev accepted");
        } catch (NBodyException e) {
            require(e.kind() == ErrorKind.BAD_STD_DEV, "infinite std_dev kind");
        }
        try {
            NBody.hillRadius(Measured.exact(1.0), Measured.exact(1.5), Measured.exact(1e-3), Measured.exact(1.0));
            throw new AssertionError("e out of range accepted");
        } catch (NBodyException e) {
            require(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("e"), "plain error kept: " + e.getMessage());
        }
        try {
            NBody.henonUnitsHm86Propagate(new double[] {1, 1, 1}, new double[] {0, 0, 0}, new double[][] {{1, 2, 0}, {2, 1, 0}, {0, 0, 1}});
            throw new AssertionError("bad correlation accepted");
        } catch (NBodyException e) {
            require(e.kind() == ErrorKind.BAD_CORRELATION, "correlation kind: " + e.kind());
        }
        // e = 0.95 with std_dev 0.05 reaches e = 1.05 within 2 std_dev: near_limit names the input.
        Uncertain u = NBody.hillRadius(Measured.exact(1.0), new Measured(0.95, 0.05), Measured.exact(1e-3),
            Measured.exact(1.0));
        require(u.isAvailable() && u.warnings().size() == 1 && u.warnings().get(0).contains("near_limit")
            && u.warnings().get(0).contains("e"), "near_limit warning: " + u.warnings());
        require(u.toString().contains("near_limit"), "toString shows warnings");
        Uncertain plain = NBody.hillRadius(Measured.exact(1.0), Measured.exact(0.5), Measured.exact(1e-3),
            Measured.exact(1.0));
        require(plain.warnings().isEmpty(), "no warning inside the range");
        System.out.println("errorsAndWarnings: PASS");
    }

    public static void main(String[] args) throws Exception {
        plainCalls();
        reference();
        errorsAndWarnings();
        System.out.println("UncertainTest: PASS");
    }
}
