package com.ricemath.nbody;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and calls its functions. This class is not part of the public API. */
@SuppressWarnings("restricted") // FFM calls use validated C signatures and confined arenas.
final class Native {
    /** Name of the system property that names the library file. */
    static final String PROPERTY = "ricemath.nbody.lib";
    /** Name of the environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_NBODY_LIB";
    /** Base name of the library. */
    static final String LIBRARY = "ricemath_nbody_capi";

    /** Size in bytes of the C struct rm_nbody_error_detail. */
    private static final long DETAIL_SIZE = 208L;
    private static final long DETAIL_SET = 4L;
    private static final long DETAIL_EXPECTED = 8L;
    private static final long DETAIL_FOUND = 16L;
    private static final long DETAIL_INDEX = 24L;
    private static final long DETAIL_EXPECTED_VALUE = 32L;
    private static final long DETAIL_FOUND_VALUE = 40L;
    private static final long DETAIL_FIELD = 48L;
    private static final long DETAIL_FIELD_SIZE = 32L;
    private static final long DETAIL_REASON = 80L;
    private static final long DETAIL_REASON_SIZE = 128L;

    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    /**
     * Gives the expected file name of the library on this system.
     *
     * @return the file name
     */
    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static NBodyException loadFault(String how) {
        return new NBodyException(ErrorKind.LIBRARY_NOT_FOUND, "library", "cannot load " + fileName()
            + " for " + platform() + " (" + how + "): set the system property " + PROPERTY + " or the environment variable "
            + ENVIRONMENT + " to the file " + fileName());
    }

    private static SymbolLookup find() {
        SymbolLookup found = lookup;
        if (found != null) {
            return found;
        }
        synchronized (Native.class) {
            if (lookup == null) {
                lookup = open();
            }
            return lookup;
        }
    }

    private static SymbolLookup open() {
        String property = System.getProperty(PROPERTY);
        if (property != null && !property.isEmpty()) {
            return fromPath(property, PROPERTY);
        }
        String variable = System.getenv(ENVIRONMENT);
        if (variable != null && !variable.isEmpty()) {
            return fromPath(variable, ENVIRONMENT);
        }
        String resource = "/native/" + platform() + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                throw loadFault("jar does not contain " + resource);
            }
            Path directory = Files.createTempDirectory("ricemath-nbody-");
            Path library = directory.resolve(fileName());
            Arena arena = Arena.ofShared();
            try {
                Files.copy(in, library, StandardCopyOption.REPLACE_EXISTING);
                SymbolLookup packed = SymbolLookup.libraryLookup(library, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    arena.close();
                    discard(library, directory);
                }, "ricemath-nbody-cleanup"));
                return packed;
            } catch (IOException | RuntimeException | Error e) {
                arena.close();
                discard(library, directory);
                throw e;
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
            throw loadFault("packed library failed: " + e.getMessage());
        }
    }

    private static void discard(Path library, Path directory) {
        try {
            Files.deleteIfExists(library);
            Files.deleteIfExists(directory);
        } catch (IOException e) {
            // Retry at VM shutdown if an external file scanner temporarily holds the file.
            directory.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
        }
    }

    /** Normalizes the JVM platform spelling to the jar directory name. */
    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) os = "windows";
        else if (os.equals("mac os x") || os.equals("darwin")) os = "macos";
        else if (os.equals("linux")) os = "linux";
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64")) arch = "x86_64";
        else if (arch.equals("arm64") || arch.equals("aarch64")) arch = "aarch64";
        return os + "-" + arch;
    }

    private static SymbolLookup fromPath(String path, String source) {
        try {
            return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
        } catch (IllegalArgumentException e) {
            throw loadFault(source + " is " + path);
        }
    }

    private static MethodHandle handle(String name, Object[] args) {
        MethodHandle cached = HANDLES.get(name);
        if (cached != null) {
            return cached;
        }
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = layoutOf(args[i]);
        }
        MemorySegment symbol = find().find(name).orElseThrow(() -> loadFault("symbol " + name + " is missing"));
        MethodHandle made = LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        MethodHandle old = HANDLES.putIfAbsent(name, made);
        return old == null ? made : old;
    }

    /** Reads a size_t constant from a no-argument C function. */
    static long size(String name) {
        MethodHandle h = LINKER.downcallHandle(
            find().find(name).orElseThrow(() -> loadFault("symbol " + name + " is missing")),
            FunctionDescriptor.of(ValueLayout.JAVA_LONG));
        try {
            return (Long) h.invokeWithArguments();
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /** Rejects signed counts that cannot be represented by the C API. */
    static void nonnegative(String field, long value) {
        if (value < 0) throw new NBodyException(ErrorKind.INVALID_INPUT, field, "must be nonnegative");
    }

    private static MemoryLayout layoutOf(Object arg) {
        if (arg instanceof Byte) {
            return ValueLayout.JAVA_BYTE;
        } else if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        } else if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (arg instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (arg instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        }
        return ValueLayout.ADDRESS;
    }

    /**
     * Calls a C function that returns a status code.
     *
     * @param name the C name
     * @param args the arguments: Long, Integer, Double, Float or MemorySegment
     * @return the status code
     */
    static int call(String name, Object... args) {
        MethodHandle h = handle(name, args);
        try {
            return (Integer) h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /**
     * Gives the version text of the C library.
     *
     * @return the version
     */
    static String version() {
        MethodHandle h = LINKER.downcallHandle(
            find().find("rm_nbody_version").orElseThrow(() -> loadFault("symbol rm_nbody_version is missing")),
            FunctionDescriptor.of(ValueLayout.ADDRESS));
        try {
            MemorySegment s = (MemorySegment) h.invokeWithArguments();
            return s.reinterpret(256L).getString(0L);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    static String name(String function, int code) {
        switch (code & 255) {
            case 6: return function + ": bad_std_dev";
            case 7: return function + ": bad_correlation";
            case 8: return function + ": unavailable";
            default: break;
        }
        MethodHandle h = LINKER.downcallHandle(
            find().find("rm_nbody_error_kind_name").orElseThrow(() -> loadFault("symbol is missing")),
            FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
        try {
            MemorySegment s = (MemorySegment) h.invokeWithArguments(code);
            return function + ": " + s.reinterpret(64L).getString(0L);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    static int kind(int code) {
        MethodHandle h = LINKER.downcallHandle(
            find().find("rm_nbody_error_kind").orElseThrow(() -> loadFault("symbol is missing")),
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
        try {
            return (Integer) h.invokeWithArguments(code);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /**
     * Allocates a zeroed detail struct.
     *
     * @param arena the arena of the call
     * @return the struct
     */
    static MemorySegment detail(Arena arena) {
        return arena.allocate(DETAIL_SIZE, 8L);
    }

    /**
     * Throws when the status code is not success.
     *
     * @param code the status code
     * @param detail the detail struct passed to the call
     */
    static void check(int code, MemorySegment detail) {
        if (code == 0) {
            return;
        }
        int kindNumber = kind(code);
        int set = detail.get(ValueLayout.JAVA_INT, DETAIL_SET);
        Long expected = (set & 1) != 0 ? detail.get(ValueLayout.JAVA_LONG, DETAIL_EXPECTED) : null;
        Long found = (set & 2) != 0 ? detail.get(ValueLayout.JAVA_LONG, DETAIL_FOUND) : null;
        Long index = (set & 4) != 0 ? detail.get(ValueLayout.JAVA_LONG, DETAIL_INDEX) : null;
        Double expectedValue = (set & 8) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, DETAIL_EXPECTED_VALUE) : null;
        Double foundValue = (set & 16) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, DETAIL_FOUND_VALUE) : null;
        String field = text(detail, DETAIL_FIELD, DETAIL_FIELD_SIZE);
        String reason = text(detail, DETAIL_REASON, DETAIL_REASON_SIZE);
        int argument = code >= 256 ? (code >> 8) - 1 : -1;
        throw new NBodyException(ErrorKind.fromNumber(kindNumber), argument, field, reason, expected, found, index,
            expectedValue, foundValue, name("rm_nbody", code));
    }

    private static String text(MemorySegment detail, long offset, long size) {
        byte[] bytes = new byte[(int) size];
        MemorySegment.copy(detail, ValueLayout.JAVA_BYTE, offset, bytes, 0, (int) size);
        int length = 0;
        while (length < bytes.length && bytes[length] != 0) {
            length++;
        }
        return new String(bytes, 0, length, StandardCharsets.UTF_8);
    }

    /**
     * Checks that a length is a multiple of the per-body size and gives the body count.
     *
     * @param field the Java name of the array
     * @param length the array length
     * @param per the number of values for each body
     * @return the body count
     */
    static long count(String field, int length, int per) {
        if (length % per != 0) {
            throw new NBodyException(ErrorKind.INVALID_INPUT, field, "length must be a multiple of " + per,
                (long) per, (long) length);
        }
        return length / per;
    }

    /**
     * Checks that an array holds three values.
     *
     * @param field the Java name of the array
     * @param a the array
     * @return the same array
     */
    static double[] vec3(String field, double[] a) {
        if (a.length != 3) {
            throw new NBodyException(ErrorKind.INVALID_INPUT, field, "length must be 3", 3L, (long) a.length);
        }
        return a;
    }

    /**
     * Checks that an array holds three values.
     *
     * @param field the Java name of the array
     * @param a the array
     * @return the same array
     */
    static float[] vec3(String field, float[] a) {
        if (a.length != 3) {
            throw new NBodyException(ErrorKind.INVALID_INPUT, field, "length must be 3", 3L, (long) a.length);
        }
        return a;
    }

    /**
     * Checks a step count that C takes as uint32.
     *
     * @param field the Java name
     * @param steps the value
     */
    static void steps(String field, long steps) {
        if (steps < 0L || steps > 0xFFFFFFFFL) {
            throw new NBodyException(ErrorKind.INVALID_INPUT, field, "must be from 0 to 4294967295", 4294967295L,
                steps);
        }
    }

    /**
     * Copies a double array into native memory. A null pointer is never made.
     *
     * @param arena the arena of the call
     * @param a the array
     * @return the segment
     */
    static MemorySegment in(Arena arena, double[] a) {
        MemorySegment s = arena.allocate(Math.max(8L, 8L * a.length), 8L);
        MemorySegment.copy(a, 0, s, ValueLayout.JAVA_DOUBLE, 0L, a.length);
        return s;
    }

    /**
     * Copies a float array into native memory. A null pointer is never made.
     *
     * @param arena the arena of the call
     * @param a the array
     * @return the segment
     */
    static MemorySegment in(Arena arena, float[] a) {
        MemorySegment s = arena.allocate(Math.max(8L, 4L * a.length), 8L);
        MemorySegment.copy(a, 0, s, ValueLayout.JAVA_FLOAT, 0L, a.length);
        return s;
    }

    /**
     * Allocates a zeroed output area.
     *
     * @param arena the arena of the call
     * @param count the number of bodies or values
     * @param per the number of values for each count
     * @param single true for float, false for double
     * @return the segment
     */
    static MemorySegment out(Arena arena, long count, int per, boolean single) {
        long bytes = count * per * (single ? 4L : 8L);
        return arena.allocate(Math.max(8L, bytes), 8L);
    }

    /**
     * Copies native memory back into a double array.
     *
     * @param s the segment
     * @param a the array
     */
    static void copyBack(MemorySegment s, double[] a) {
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0L, a, 0, a.length);
    }

    /**
     * Copies native memory back into a float array.
     *
     * @param s the segment
     * @param a the array
     */
    static void copyBack(MemorySegment s, float[] a) {
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0L, a, 0, a.length);
    }

    /**
     * Reads doubles.
     *
     * @param s the segment
     * @param n the number of values
     * @return the values
     */
    static double[] readD(MemorySegment s, long n) {
        double[] r = new double[(int) n];
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0L, r, 0, r.length);
        return r;
    }

    /**
     * Reads floats.
     *
     * @param s the segment
     * @param n the number of values
     * @return the values
     */
    static float[] readF(MemorySegment s, long n) {
        float[] r = new float[(int) n];
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0L, r, 0, r.length);
        return r;
    }

    /**
     * Reads one size_t value.
     *
     * @param s the segment
     * @return the value
     */
    static long readL(MemorySegment s) {
        return s.get(ValueLayout.JAVA_LONG, 0L);
    }

    /**
     * Tells if the library can be found.
     *
     * @return the symbol lookup, or empty when it cannot be loaded
     */
    static Optional<SymbolLookup> probe() {
        try {
            return Optional.of(find());
        } catch (NBodyException e) {
            return Optional.empty();
        }
    }
}
