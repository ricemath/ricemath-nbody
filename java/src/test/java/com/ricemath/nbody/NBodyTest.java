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

    // Given all C headers, when public Java signatures are inspected, then every export has a method.
    static void apiCoverage() throws Exception {
        Set<String> expected = new HashSet<>();
        var pattern = Pattern.compile("\\b(rm_nbody_\\w+)\\s*\\([^;]*\\);");
        try (var files = Files.list(Path.of("capi/include"))) {
            for (Path file : files.filter(p -> p.toString().endsWith(".h")).toList()) {
                var matches = pattern.matcher(Files.readString(file));
                while (matches.find()) expected.add(matches.group(1));
            }
        }
        Set<String> actual = new HashSet<>();
        for (Method method : NBody.class.getDeclaredMethods()) {
            if (!java.lang.reflect.Modifier.isPublic(method.getModifiers())) continue;
            String snake = method.getName().replaceAll("([a-z0-9])([A-Z])", "$1_$2").toLowerCase(java.util.Locale.ROOT);
            boolean single = snake.endsWith("_f32");
            for (Class<?> type : method.getParameterTypes()) {
                single |= type == float.class || type == float[].class;
            }
            if (single && !snake.endsWith("_f32")) snake += "_f32";
            actual.add("rm_nbody_" + snake);
        }
        require(!expected.isEmpty(), "C exports must exist");
        Set<String> missing = new java.util.TreeSet<>(expected);
        missing.removeAll(actual);
        require(missing.isEmpty(), "missing Java methods: " + missing);
        actual.removeAll(expected);
        require(actual.isEmpty(), "Java methods absent from C headers: " + actual);
        System.out.println("apiCoverage: PASS (" + expected.size() + " C exports)");
    }

    public static void main(String[] args) throws Exception {
        apiCoverage();
    }
}
