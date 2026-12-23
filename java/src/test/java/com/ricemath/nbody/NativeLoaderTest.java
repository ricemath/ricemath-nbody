package com.ricemath.nbody;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;

/** Distribution checks run in fresh VMs so each check starts with an unloaded library. */
public final class NativeLoaderTest {
    private NativeLoaderTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    public static void main(String[] args) throws Exception {
        if (args.length != 0 && args[0].equals("platform")) {
            System.out.print(Native.platform());
            return;
        }
        if (args.length != 0 && args[0].equals("child")) {
            require(NBody.class.getProtectionDomain().getCodeSource().getLocation().getPath().endsWith(".jar"),
                "binding must come from the jar");
            require(!NBody.version().isBlank(), "native version");
            try (var files = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                require(files.anyMatch(p -> p.getFileName().toString().startsWith("ricemath-nbody-")),
                    "extracted private directory must exist while loaded");
            }
            return;
        }
        if (args.length != 0 && args[0].equals("missing")) {
            // Given an absent jar platform, when loaded, then the error names it and the override property.
            System.setProperty("os.name", "AbsentOS");
            System.setProperty("os.arch", "absent_cpu");
            try {
                NBody.version();
                throw new AssertionError("absent platform loaded");
            } catch (NBodyException e) {
                require(e.kind() == ErrorKind.LIBRARY_NOT_FOUND, "loader error kind");
                require(e.getMessage().contains("absentos-absent_cpu"), "platform in error");
                require(e.getMessage().contains("ricemath.nbody.lib"), "property in error");
            }
            System.out.println("missingPlatform: PASS");
            return;
        }
        // Given a jar library, when its process exits, then its private extracted directory is removed.
        Path root = Files.createTempDirectory("nbody-loader-test-");
        try {
            String executable = Path.of(System.getProperty("java.home"), "bin", "java").toString();
            Process child = new ProcessBuilder(executable, "--enable-native-access=ALL-UNNAMED",
                "-Djava.library.path=", "-Djava.io.tmpdir=" + root,
                "-cp", System.getProperty("java.class.path"), NativeLoaderTest.class.getName(), "child")
                .inheritIO().start();
            boolean finished = child.waitFor(20, java.util.concurrent.TimeUnit.SECONDS);
            if (!finished) child.destroyForcibly().waitFor();
            require(finished, "jar child finishes within 20 seconds");
            require(child.exitValue() == 0, "jar child succeeds");
            try (var files = Files.list(root)) {
                require(files.findAny().isEmpty(), "extracted directory removed at shutdown");
            }
        } finally {
            try (var files = Files.walk(root)) {
                for (Path path : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(path);
            }
        }
        System.out.println("jarExtractionAndCleanup: PASS");
    }
}
