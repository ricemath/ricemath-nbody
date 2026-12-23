package com.ricemath.nbody;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** Calls the {@code _propagate} C functions and reads their outputs. Not part of the public API. */
final class Propagation {
    private static final System.Logger LOG = System.getLogger("com.ricemath.nbody");

    private Propagation() {
    }

    static double[] values(Measured... in) {
        double[] a = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            a[i] = in[i].value();
        }
        return a;
    }

    static double[] stdDevs(Measured... in) {
        double[] a = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            a[i] = in[i].stdDev();
        }
        return a;
    }

    /**
     * Runs one propagate function.
     *
     * @param symbol the C name, ending with _propagate
     * @param names the Java names of the inputs, in order
     * @param nOut the number of outputs
     * @param values the nominal values
     * @param stdDevs the standard deviations
     * @param corr the correlation matrix or null for the identity
     * @return one result for each output
     */
    static Uncertain[] run(String symbol, String[] names, int nOut, double[] values, double[] stdDevs,
        double[][] corr) {
        int n = names.length;
        if (values == null || stdDevs == null || values.length != n || stdDevs.length != n) {
            throw new NBodyException(ErrorKind.INVALID_INPUT, "values", "values and stdDevs need length " + n,
                (long) n, values == null ? null : (long) values.length);
        }
        for (double s : stdDevs) {
            if (!(s >= 0.0) || Double.isInfinite(s)) {
                throw new NBodyException(ErrorKind.BAD_STD_DEV, "std_dev",
                    "std_dev is negative, infinite or NaN");
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment corrS = MemorySegment.NULL;
            if (corr != null) {
                double[] flat = new double[n * n];
                if (corr.length != n) {
                    throw new NBodyException(ErrorKind.BAD_CORRELATION, "corr",
                        "corr must be " + n + " x " + n);
                }
                for (int i = 0; i < n; i++) {
                    if (corr[i] == null || corr[i].length != n) {
                        throw new NBodyException(ErrorKind.BAD_CORRELATION, "corr",
                            "corr must be " + n + " x " + n);
                    }
                    System.arraycopy(corr[i], 0, flat, i * n, n);
                }
                corrS = Native.in(arena, flat);
            }
            MemorySegment outV = Native.out(arena, nOut, 1, false);
            MemorySegment outS = Native.out(arena, nOut, 1, false);
            MemorySegment outN = arena.allocate(Math.max(8L, 4L * nOut), 8L);
            MemorySegment outG = Native.out(arena, (long) nOut * n, 1, false);
            MemorySegment detail = Native.detail(arena);
            int code = Native.call(symbol, Native.in(arena, values), Native.in(arena, stdDevs), corrS, outV, outS,
                outN, outG, detail);
            Native.check(code, detail);
            double[] v = Native.readD(outV, nOut);
            double[] s = Native.readD(outS, nOut);
            Uncertain[] r = new Uncertain[nOut];
            boolean warned = false;
            for (int k = 0; k < nOut; k++) {
                int note = outN.getAtIndex(ValueLayout.JAVA_INT, k);
                double[] g = new double[n];
                MemorySegment.copy(outG, ValueLayout.JAVA_DOUBLE, 8L * k * n, g, 0, n);
                List<String> w = new ArrayList<>();
                String reason = null;
                if ((note & 255) == 1) {
                    int pos = (note >> 8) - 1;
                    String in = pos >= 0 && pos < n ? names[pos] : "?";
                    w.add("near_limit: input " + in + " is within 2 standard deviations of a limit or a corner");
                    warned = true;
                } else if ((note & 255) == 2) {
                    reason = "output " + k + " is unavailable: the formula jumps within 2 standard deviations of the nominal point";
                }
                r[k] = new Uncertain(v[k], s[k], g, w, reason);
            }
            if (warned) {
                LOG.log(System.Logger.Level.WARNING, "{0}: near_limit warning; see warnings() of the result", symbol);
            }
            return r;
        }
    }

    /** Gives the first (only) output, or throws when it is unavailable. */
    static Uncertain single(String symbol, String[] names, double[] values, double[] stdDevs, double[][] corr) {
        return run(symbol, names, 1, values, stdDevs, corr)[0];
    }
}
