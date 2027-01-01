package com.ricemath.nbody;

import java.nio.file.Files;
import java.nio.file.Path;
import java.lang.reflect.Method;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Pattern;

/** Offline tests; failures throw regardless of the VM assertion setting. */
public final class NBodyTest {
    private NBodyTest() { }

    static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    static Set<String> bindingExports(Set<String> exports) {
        Set<String> expected = new HashSet<>(exports);
        // Reason: the forms of this language come with its own task (docs/language-coverage.md).
        expected.removeIf(name -> {
            for (String suffix : new String[]{"_ratio", "_i64"}) {
                if (name.endsWith(suffix)
                        && exports.contains(name.substring(0, name.length() - suffix.length()))) return true;
            }
            return false;
        });
        return expected;
    }

    // Given deferred forms, when coverage selects exports, then only forms with a plain call are exempt.
    static void numberFormCoverageRules() {
        Set<String> exports = Set.of("rm_nbody_scale", "rm_nbody_scale_ratio", "rm_nbody_scale_i64",
                "rm_nbody_scale_f32", "rm_nbody_orphan_ratio", "rm_nbody_orphan_i64", "rm_nbody_virial_ratio");
        require(bindingExports(exports).equals(Set.of("rm_nbody_scale", "rm_nbody_scale_f32",
                "rm_nbody_orphan_ratio", "rm_nbody_orphan_i64", "rm_nbody_virial_ratio")),
                "coverage must retain plain, f32 and orphan exports");
        require(exports.size() == 7, "coverage must preserve its input");
        System.out.println("numberFormCoverageRules: PASS");
    }

    // Given all C headers, when public Java signatures are inspected, then every export has a method.
    static void apiCoverage() throws Exception {
        Set<String> expected = new HashSet<>();
        var pattern = Pattern.compile("\\b(rm_nbody_\\w+)\\s*\\([^;]*\\);");
        try (var files = Files.list(Path.of("capi/include"))) {
            for (Path file : files.filter(p -> p.toString().endsWith(".h")).toList()) {
                // Reason: uncertain call, next rows (the Java binding of the _u and _propagate calls).
                if (file.getFileName().toString().equals("ricemath_nbody_uncertain.h")) continue;
                var matches = pattern.matcher(Files.readString(file));
                while (matches.find()) expected.add(matches.group(1));
            }
        }
        Set<String> actual = new HashSet<>();
        for (Method method : NBody.class.getDeclaredMethods()) {
            if (!java.lang.reflect.Modifier.isPublic(method.getModifiers())) continue;
            // Reason: the Propagate methods call the uncertain header; UncertainTest covers them.
            if (method.getName().endsWith("Propagate")) continue;
            String snake = method.getName().replaceAll("([a-z0-9])([A-Z])", "$1_$2").toLowerCase(java.util.Locale.ROOT);
            boolean single = snake.endsWith("_f32");
            for (Class<?> type : method.getParameterTypes()) {
                single |= type == float.class || type == float[].class;
            }
            if (single && !snake.endsWith("_f32")) snake += "_f32";
            actual.add("rm_nbody_" + snake);
        }
        expected = bindingExports(expected);
        require(!expected.isEmpty(), "C exports must exist");
        Set<String> missing = new java.util.TreeSet<>(expected);
        missing.removeAll(actual);
        require(missing.isEmpty(), "missing Java methods: " + missing);
        actual.removeAll(expected);
        require(actual.isEmpty(), "Java methods absent from C headers: " + actual);
        System.out.println("apiCoverage: PASS (" + expected.size() + " C exports)");
    }

    static double number(String s) {
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    static double[] numbers(String s) {
        if (s.equals("-") || s.isEmpty()) return new double[0];
        return java.util.Arrays.stream(s.split(",")).mapToDouble(NBodyTest::number).toArray();
    }

    static Object precision(double[] values, boolean single) {
        if (!single) return values.clone();
        float[] out = new float[values.length];
        for (int j = 0; j < out.length; j++) out[j] = (float) values[j];
        return out;
    }

    static Object scalar(double value, boolean single) {
        if (single) return Float.valueOf((float) value);
        return Double.valueOf(value);
    }

    static double[] flatten(Object value) {
        if (value instanceof double[] d) return d;
        if (value instanceof float[] f) {
            double[] d = new double[f.length];
            for (int j = 0; j < f.length; j++) d[j] = f[j];
            return d;
        }
        if (value instanceof Number n) return new double[]{n.doubleValue()};
        if (value instanceof NBody.ClosestPair pair) return new double[]{pair.first(), pair.second(), pair.distance()};
        if (value instanceof NBody.ClosestApproach pair) return new double[]{pair.time(), pair.distance()};
        if (value instanceof NBody.CenterOfMass c) return concat(c.position(), c.velocity());
        if (value instanceof NBody.CenterOfMassF32 c) return concat(flatten(c.position()), flatten(c.velocity()));
        if (value instanceof NBody.JacobiResult c) return state(c.position(), c.velocity());
        if (value instanceof NBody.JacobiResultF32 c) return state(flatten(c.position()), flatten(c.velocity()));
        throw new AssertionError("unknown result " + value);
    }

    static double[] state(double[] pos, double[] vel) {
        double[] result = new double[pos.length + vel.length];
        for (int j = 0; j < pos.length / 3; j++) {
            System.arraycopy(pos, 3 * j, result, 6 * j, 3);
            System.arraycopy(vel, 3 * j, result, 6 * j + 3, 3);
        }
        return result;
    }

    static double[] concat(double[] a, double[] b) {
        double[] out = java.util.Arrays.copyOf(a, a.length + b.length);
        System.arraycopy(b, 0, out, a.length, b.length);
        return out;
    }

    static Object invoke(String name, Object... arguments) throws Exception {
        Class<?>[] types = new Class<?>[arguments.length];
        for (int j = 0; j < types.length; j++) {
            Object a = arguments[j];
            types[j] = a instanceof Double ? double.class : a instanceof Float ? float.class
                : a instanceof Long ? long.class : a instanceof Integer ? int.class : a.getClass();
        }
        try {
            return NBody.class.getMethod(name, types).invoke(null, arguments);
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof Exception cause) throw cause;
            throw e;
        }
    }

    static double[] replay(String function, String label, String arguments, double[] system, boolean single) throws Exception {
        int n = system.length / 7;
        double[] mu = new double[n], pos = new double[3 * n], vel = new double[3 * n];
        for (int j = 0; j < n; j++) {
            mu[j] = system[7 * j];
            System.arraycopy(system, 7 * j + 1, pos, 3 * j, 3);
            System.arraycopy(system, 7 * j + 4, vel, 3 * j, 3);
        }
        if (label.equals("short_pos")) pos = java.util.Arrays.copyOf(pos, Math.max(0, pos.length - 3));
        if (label.equals("short_vel")) vel = java.util.Arrays.copyOf(vel, Math.max(0, vel.length - 3));
        Object m = precision(mu, single), p = precision(pos, single), v = precision(vel, single);
        double[] args = numbers(arguments);
        if (label.equals("short_acc") || label.equals("short_out")) {
            // Work/output arrays are private in the public API; verify these C-only error cases at the bridge.
            try (var arena = java.lang.foreign.Arena.ofConfined()) {
                var ms = single ? Native.in(arena, (float[]) m) : Native.in(arena, (double[]) m);
                var ps = single ? Native.in(arena, (float[]) p) : Native.in(arena, (double[]) p);
                var vs = single ? Native.in(arena, (float[]) v) : Native.in(arena, (double[]) v);
                var out = Native.out(arena, n, 3, single);
                var detail = Native.detail(arena);
                String symbol = "rm_nbody_" + function + (single ? "_f32" : "");
                int code;
                if (function.equals("accelerations")) code = Native.call(symbol, ms, (long) n, ps, (long) n, scalar(args[0], single), out, (long) n - 1, detail);
                else if (label.equals("short_out")) code = Native.call(symbol, ms, (long) n, ps, (long) n, vs, (long) n, out, (long) n - 1, Native.out(arena, n, 3, single), (long) n - 1, detail);
                else code = Native.call(symbol, ms, (long) n, ps, (long) n, vs, (long) n, out, (long) n - 1, scalar(args[0], single), scalar(args[1], single), (int) args[2], detail);
                Native.check(code, detail);
                throw new AssertionError("C accepted short workspace");
            }
        }
        String name;
        var matcher = Pattern.compile("_([a-z0-9])").matcher(function);
        StringBuilder camel = new StringBuilder();
        while (matcher.find()) matcher.appendReplacement(camel, matcher.group(1).toUpperCase(java.util.Locale.ROOT));
        matcher.appendTail(camel);
        name = camel.toString();
        return switch (function) {
            case "accelerations" -> flatten(invoke(name, m, p, scalar(args[0], single)));
            case "energy", "virial_ratio" -> flatten(invoke(name, m, p, v, scalar(args[0], single)));
            case "momentum" -> flatten(invoke(name, m, v));
            case "angular_momentum", "center_of_mass", "to_jacobi", "from_jacobi" -> flatten(invoke(name, m, p, v));
            case "to_center_of_mass_frame" -> {
                invoke(name, m, p, v);
                yield state(flatten(p), flatten(v));
            }
            case "min_free_fall_time" -> flatten(invoke(name, m, p));
            case "min_crossing_time" -> flatten(invoke(name, p, v));
            case "closest_pair" -> flatten(invoke(name, p));
            case "hill_radius" -> flatten(invoke(name, scalar(args[0], single), scalar(args[1], single),
                scalar(args[2], single), scalar(args[3], single)));
            case "linear_closest_approach" -> flatten(invoke(name,
                precision(java.util.Arrays.copyOfRange(args, 0, 3), single),
                precision(java.util.Arrays.copyOfRange(args, 3, 6), single),
                precision(java.util.Arrays.copyOfRange(args, 6, 9), single),
                precision(java.util.Arrays.copyOfRange(args, 9, 12), single), scalar(args[12], single)));
            case "leapfrog_kdk", "leapfrog_dkd", "yoshida4", "yoshida6", "triple_jump6", "triple_jump8" -> {
                invoke(name, m, p, v, scalar(args[0], single), scalar(args[1], single), (long) args[2]);
                yield state(flatten(p), flatten(v));
            }
            default -> throw new AssertionError("unhandled reference function " + function);
        };
    }

    // Given generated O/X references, when both precisions run, then original per-row bounds hold.
    static void fixtureReplay() throws Exception {
        var systems = new java.util.HashMap<String, double[]>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/systems.tsv"))) {
            if (line.startsWith("#") || line.startsWith("system")) continue;
            String[] fields = line.split("\t");
            systems.put(fields[0], numbers(fields[2]));
        }
        int checked = 0;
        for (boolean single : new boolean[]{false, true}) {
            var lines = new java.util.ArrayList<String>();
            // The common reference files are read in place: the main file, then the yoshida6 file.
            for (String file : single ? new String[]{"cases_f32.tsv", "yoshida6_f32.tsv"} : new String[]{"cases.tsv", "yoshida6.tsv"})
                lines.addAll(Files.readAllLines(Path.of("tests/fixtures/" + file)));
            String previous = "";
            double[] result = null;
            NBodyException fault = null;
            for (String line : lines) {
                if (line.startsWith("#") || line.startsWith("function")) continue;
                String[] f = line.split("\t");
                String key = String.join("/", f[0], f[1], f[2], f[3]);
                if (!key.equals(previous)) {
                    result = null;
                    fault = null;
                    try { result = replay(f[0], f[1], f[2], systems.getOrDefault(f[3], new double[0]), single); }
                    catch (NBodyException e) { fault = e; }
                    previous = key;
                }
                if (!f[5].equals("-")) {
                    require(fault != null, key + " expected " + f[5]);
                    if (f[5].startsWith("InvalidInput:")) {
                        require(fault.kind() == ErrorKind.INVALID_INPUT && fault.field().equals(f[5].substring(13)), key + ": " + fault);
                    } else require(fault.kind() == ErrorKind.NO_VALUE, key + ": " + fault);
                } else {
                    require(fault == null && result != null, key + ": " + fault);
                    int index = Integer.parseInt(f[4]);
                    double got = result[index], want = number(f[6]);
                    double bound = number(f[8]) * Math.scalb(1.0, single ? -23 : -52) * number(f[7]);
                    require(Double.isFinite(got) && Math.abs(got - want) <= bound, key + "[" + index + "] " + got + " != " + want + " bound " + bound);
                    if (!f[9].equals("-")) require(Math.abs(got - number(f[9])) <= bound + Math.abs(number(f[9]) - want), key + " route X");
                }
                checked++;
            }
        }
        System.out.println("fixtureReplay: PASS (" + checked + " O/X and error rows)");
    }

    static java.util.List<double[]> data(String name) throws Exception {
        var rows = new java.util.ArrayList<double[]>();
        for (String line : Files.readAllLines(Path.of("tests/data/" + name + ".tsv"))) {
            if (!line.startsWith("#") && !line.isBlank()) rows.add(numbers(line.replace('\t', ',')));
        }
        return rows;
    }

    static void close(double got, double want, double bound, String label) {
        require(Double.isFinite(got) && Math.abs(got - want) <= bound, label + ": " + got + " != " + want);
    }

    // Given independent tree data, when tiled and tree calls run, then both precisions match it.
    static void treeReference() throws Exception {
        var rows = data("tree");
        double[] mu = new double[rows.size()], pos = new double[3 * rows.size()];
        for (int j = 0; j < rows.size(); j++) {
            mu[j] = rows.get(j)[0];
            System.arraycopy(rows.get(j), 1, pos, 3 * j, 3);
        }
        for (boolean single : new boolean[]{false, true}) {
            Object m = precision(mu, single), p = precision(pos, single), eps = scalar(0.05, single);
            for (String method : new String[]{"accelerationsTiledNhp07", "accelerationsTreeBh86"}) {
                for (int tile : new int[]{1, 5, 48, 1000}) {
                    Object last = method.contains("Tiled") ? Long.valueOf(tile) : scalar(1e-10, single);
                    double[] got = flatten(invoke(method, m, p, eps, last));
                    for (int j = 0; j < rows.size(); j++) {
                        double norm = Math.sqrt(rows.get(j)[4] * rows.get(j)[4] + rows.get(j)[5] * rows.get(j)[5] + rows.get(j)[6] * rows.get(j)[6]);
                        double error = 0;
                        for (int c = 0; c < 3; c++) error = Math.hypot(error, got[3 * j + c] - rows.get(j)[4 + c]);
                        require(error / norm < (single ? 2e-5 : 1e-12), method + " reference body " + j);
                    }
                }
            }
        }
        require(NBody.treeNodeSize() % NBody.treeNodeAlign() == 0, "f64 tree layout");
        require(NBody.treeNodeSizeF32() % NBody.treeNodeAlignF32() == 0, "f32 tree layout");
        System.out.println("treeReference: PASS");
    }

    // Given generated Henon data, when scaled and converted back, then values follow the reference.
    static void unitReference() throws Exception {
        var rows = data("units");
        int n = rows.size() - 1;
        double[] mu = new double[n], pos = new double[3 * n], vel = new double[3 * n];
        for (int j = 0; j < n; j++) {
            mu[j] = rows.get(j)[0];
            System.arraycopy(rows.get(j), 1, pos, 3 * j, 3);
            System.arraycopy(rows.get(j), 4, vel, 3 * j, 3);
        }
        for (boolean single : new boolean[]{false, true}) {
            Object m = precision(mu, single), p = precision(pos, single), v = precision(vel, single);
            double[] unit = flatten(invoke("toHenonHm86", m, p, v));
            double tol = single ? 2e-5 : 1e-12;
            double[] ref = rows.get(n);
            for (int j = 0; j < 3; j++) close(unit[j], ref[new int[]{1, 0, 2}[j]], tol * Math.abs(unit[j]), "unit size");
            double[] scaledMu = flatten(m), scaledPos = flatten(p), scaledVel = flatten(v);
            for (int j = 0; j < n; j++) {
                close(scaledMu[j], rows.get(j)[7], tol * Math.max(1e-3, Math.abs(rows.get(j)[7])), "scaled mass");
                for (int c = 0; c < 3; c++) {
                    close(scaledPos[3 * j + c], rows.get(j)[8 + c], tol * Math.max(1e-3, Math.abs(rows.get(j)[8 + c])), "scaled position");
                    close(scaledVel[3 * j + c], rows.get(j)[11 + c], tol * Math.max(1e-3, Math.abs(rows.get(j)[11 + c])), "scaled velocity");
                }
            }
            Object length = scalar(unit[0], single), mass = scalar(unit[1], single), time = scalar(unit[2], single);
            double[] computed = flatten(invoke("henonUnitsHm86", mass, length, scalar(1, single)));
            for (int j = 0; j < 3; j++) close(computed[j], unit[j], tol * Math.abs(unit[j]), "Henon constructor");
            invoke("toPhysical", length, mass, time, p, v);
            invoke("fromPhysical", length, mass, time, p, v);
            for (int j = 0; j < pos.length; j++) {
                close(flatten(p)[j], scaledPos[j], tol * Math.max(1e-3, Math.abs(scaledPos[j])), "position round trip");
                close(flatten(v)[j], scaledVel[j], tol * Math.max(1e-3, Math.abs(scaledVel[j])), "velocity round trip");
            }
        }
        System.out.println("unitReference: PASS");
    }

    // Given the independent encounter trajectory, when either hybrid runs, then it meets core bounds.
    static void hybridReference() throws Exception {
        var rows = data("hybrid");
        int n = rows.size();
        double[] mu = new double[n], pos = new double[3 * n], vel = new double[3 * n], rc = new double[n];
        for (int j = 0; j < n; j++) {
            double[] row = rows.get(j);
            mu[j] = row[1]; pos[3 * j] = row[2]; pos[3 * j + 1] = row[3];
            vel[3 * j] = row[4]; vel[3 * j + 1] = row[5]; rc[j] = 0.08;
        }
        for (boolean single : new boolean[]{false, true}) {
            for (String name : new String[]{"hybridC99", "hybridDll98"}) {
                Object m = precision(mu, single), p = precision(pos, single), v = precision(vel, single), r = precision(rc, single);
                if (name.equals("hybridC99")) invoke(name, m, p, v, r, scalar(0.1, single), 60L, 8L);
                else invoke(name, m, p, v, r, scalar(0.1, single), 60L, 3L, 4, scalar(0.5, single));
                double[] got = concat(flatten(p), flatten(v));
                for (int j = 0; j < n; j++) for (int c = 0; c < 2; c++) {
                    close(got[3 * j + c], rows.get(j)[6 + c], single ? 1e-4 : 5e-5, name + " pos");
                    close(got[3 * n + 3 * j + c], rows.get(j)[8 + c], single ? 1e-4 : 5e-5, name + " vel");
                }
            }
        }
        System.out.println("hybridReference: PASS");
    }

    static void expectFault(String field, String method, Object... args) throws Exception {
        try {
            invoke(method, args);
            throw new AssertionError(method + " accepted invalid " + field);
        } catch (NBodyException e) {
            require(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals(field), method + ": " + e);
        }
    }

    // Given edge inputs, when the new methods run, then errors name fields and no-op calls keep state.
    static void edgesAndProperties() throws Exception {
        for (boolean single : new boolean[]{false, true}) {
            Object mu = precision(new double[]{1}, single), pos = precision(new double[]{1, 2, 3}, single);
            Object vel = precision(new double[]{0, 0, 0}, single), rc = precision(new double[]{0.1}, single);
            Object zero = scalar(0, single), one = scalar(1, single), half = scalar(0.5, single);
            expectFault("tile", "accelerationsTiledNhp07", mu, pos, zero, 0L);
            expectFault("tile", "accelerationsTiledNhp07", mu, pos, zero, -1L);
            expectFault("theta", "accelerationsTreeBh86", mu, pos, zero, scalar(-1, single));
            expectFault("softening", "accelerationsTreeBh86", mu, pos, scalar(-1, single), one);
            expectFault("pos", "accelerationsTiledNhp07", mu, precision(new double[]{1}, single), zero, 1L);
            expectFault("substeps", "hybridC99", mu, pos, vel, rc, one, 1L, 0L);
            expectFault("steps", "hybridC99", mu, pos, vel, rc, one, -1L, 1L);
            expectFault("steps", "hybridC99", mu, pos, vel, rc, one, 0x100000000L, 1L);
            expectFault("levels", "hybridDll98", mu, pos, vel, rc, one, 1L, 3L, 9, half);
            expectFault("substeps", "hybridDll98", mu, pos, vel, rc, one, 1L, 256L, 4, half);
            expectFault("ratio", "hybridDll98", mu, pos, vel, rc, one, 1L, 3L, 4, one);
            expectFault("total_mass", "henonUnitsHm86", zero, one, one);
            expectFault("length", "fromPhysical", zero, one, one, pos, vel);
            expectFault("time", "toPhysical", one, one, zero, pos, vel);
            double[] start = flatten(pos).clone();
            invoke("hybridC99", mu, pos, vel, rc, one, 0L, 1L);
            invoke("hybridDll98", mu, pos, vel, rc, one, 0L, 3L, 4, half);
            require(java.util.Arrays.equals(start, flatten(pos)), "zero steps changed position");
            for (String method : new String[]{"suzuki4", "suzuki6", "wisdomHolman"}) {
                if (method.equals("wisdomHolman")) invoke(method, mu, pos, vel, zero, 0L);
                else invoke(method, mu, pos, vel, zero, zero, 0L);
                require(java.util.Arrays.equals(start, flatten(pos)), method + " no-op changed position");
            }
            invoke("leapfrogKdkCompensated", mu, pos, vel, precision(new double[3], single),
                precision(new double[3], single), zero, zero, 0L);
            Object a = precision(new double[]{1, 2, 3}, single), b = precision(new double[]{3, 2, 1}, single);
            double[] sum = flatten(invoke("add", a, b));
            for (double value : sum) close(value, 4, 0, "vector sum");
            require(java.util.Arrays.equals(flatten(invoke("sub", invoke("add", a, b), b)), flatten(a)), "vector inverse");
            close(flatten(invoke("dot", a, b))[0], 10, 0, "dot");
            double tol = single ? 2e-5 : 1e-12;
            close(flatten(invoke("norm", a))[0], Math.sqrt(14), tol, "norm");
            close(flatten(invoke("dot", a, invoke("cross", a, b)))[0], 0, 0, "cross orthogonality");
            close(flatten(invoke("scale", half, a))[0], 0.5, 0, "scale");
            invoke("kick", vel, a, one);
            require(java.util.Arrays.equals(flatten(vel), flatten(a)), "kick copyback");
            invoke("drift", pos, vel, one);
            close(flatten(pos)[0], 2, 0, "drift copyback");
            close(flatten(invoke("changeoverWeight", zero, one))[0], 0, 0, "changeover at zero");
            close(flatten(invoke("changeoverWeightDerivative", zero, one))[0], 0, 0, "changeover derivative at zero");
            double hill = flatten(invoke("hillRadius", one, zero, scalar(2, single), one))[0];
            close(flatten(invoke("mutualHillRadius", one, one, one, one, one))[0], hill, tol, "mutual hill");
            Object pairMu = precision(new double[]{1, 1}, single);
            Object pairPos = precision(new double[]{1, 2, 3, -1, -2, -3}, single);
            double inertia = flatten(invoke("momentOfInertia", pairMu, pairPos))[0];
            close(inertia, 28, 0, "moment of inertia");
            close(flatten(invoke("momentOfInertiaRate", pairMu, pairPos, pairPos))[0], 56, 0, "inertia rate");
            double[] tensor = flatten(invoke("inertiaTensor", pairMu, pairPos));
            close(tensor[0] + tensor[4] + tensor[8], 2 * inertia, 0, "inertia trace");
            Object radius = precision(new double[]{1, 0, 0}, single), speed = precision(new double[]{0, 1, 0}, single);
            close(flatten(invoke("pairSemiMajorAxis", one, radius, speed))[0], 1, tol, "circular semimajor axis");
            close(flatten(invoke("pairEccentricity", one, radius, speed))[0], 0, tol, "circular eccentricity");
            Object origin = precision(new double[3], single);
            double[] drift = flatten(invoke("keplerDrift", one, radius, speed, zero));
            require(java.util.Arrays.equals(drift, concat(flatten(radius), flatten(speed))), "Kepler zero time");
            double period = flatten(invoke("minPairPeriod", precision(new double[]{1, 0}, single),
                precision(new double[]{0, 0, 0, 1, 0, 0}, single), precision(new double[]{0, 0, 0, 0, 1, 0}, single)))[0];
            close(period, 2 * Math.PI, tol, "circular period");
            var hit = (NBody.CollisionTime) invoke("linearCollisionTime", origin, radius, radius, origin, zero, one);
            require(hit.hit(), "linear collision missing");
            close(hit.time(), 1, 0, "collision time");
            double[] merged = flatten(invoke("mergePair", one, radius, speed, one, radius, speed));
            close(merged[0], 2, 0, "merged mass");
            for (int j = 0; j < 3; j++) {
                close(merged[1 + j], flatten(radius)[j], 0, "merged position");
                close(merged[4 + j], flatten(speed)[j], 0, "merged velocity");
            }
        }
        require(!NBody.version().isBlank(), "version");
        require(!NBody.errorKindName(0).isBlank(), "error kind name");
        require(NBody.errorKind(0) == 0, "success kind");
        System.out.println("edgesAndProperties: PASS");
    }

    // Given an erroneous Java source, when the gate's exact Java block runs, then compilation fails.
    static void compilerRegression() throws Exception {
        String gate = Files.readString(Path.of("tools/gate.sh"));
        String block = gate.split("# JAVA_BINDING_BEGIN", 2)[1].split("# JAVA_BINDING_END", 2)[0];
        require(block.contains("-Xlint:all -Werror"), "gate must treat warnings as errors");
        Path temp = Files.createTempDirectory("nbody-java-compile-");
        try {
            Path source = temp.resolve("java/src/main/java/com/ricemath/nbody");
            Path tests = temp.resolve("tests/java");
            Files.createDirectories(source); Files.createDirectories(tests);
            Files.writeString(source.resolve("Broken.java"), "class Broken { deliberate error; }");
            Files.writeString(tests.resolve("Test.java"), "class Test { }");
            String script = "set -euo pipefail\nstep() { :; }\nrequire_tool() { command -v \"$1\" >/dev/null; }\n" + block;
            Process process = new ProcessBuilder("bash", "-c", script).directory(temp.toFile())
                .redirectOutput(ProcessBuilder.Redirect.DISCARD).redirectError(ProcessBuilder.Redirect.DISCARD).start();
            require(process.waitFor(15, java.util.concurrent.TimeUnit.SECONDS), "compiler regression timeout");
            require(process.exitValue() != 0, "gate accepted erroneous Java source");
        } finally {
            try (var paths = Files.walk(temp)) {
                for (Path path : paths.sorted(java.util.Comparator.reverseOrder()).toList()) Files.delete(path);
            }
        }
        System.out.println("compilerRegression: PASS");
    }

    public static void main(String[] args) throws Exception {
        numberFormCoverageRules();
        apiCoverage();
        fixtureReplay();
        treeReference();
        unitReference();
        hybridReference();
        edgesAndProperties();
        compilerRegression();
    }
}
