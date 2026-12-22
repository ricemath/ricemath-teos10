package com.ricemath.teos10;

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

/** Loads the C library and decodes its error detail. */
@SuppressWarnings("restricted")
final class Native {
    /** The size of the C error detail in bytes. */
    static final long DETAIL_SIZE = 208L;

    private static final String PROPERTY = "ricemath.teos10.lib";
    private static final String VARIABLE = "RICEMATH_TEOS10_LIB";
    private static final String LIBRARY = "ricemath_teos10_capi";
    private static final SymbolLookup LOOKUP = load();
    private static final Linker LINKER = Linker.nativeLinker();
    private static final MethodHandle KIND_NAME = handleOf("rm_teos10_error_kind_name",
            FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
    private static final MethodHandle VERSION = handleOf("rm_teos10_version",
            FunctionDescriptor.of(ValueLayout.ADDRESS));

    private Native() {
    }

    private static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static SymbolLookup load() {
        Arena arena = Arena.global();
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(VARIABLE);
        }
        if (path != null && !path.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(path), arena);
            } catch (IllegalArgumentException e) {
                throw new UnsatisfiedLinkError("cannot load " + path + ". Set the system property "
                        + PROPERTY + " or the environment variable " + VARIABLE
                        + " to the path of the file " + fileName() + ".");
            }
        }
        String resource = "/native/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-teos10");
                Path file = dir.resolve(fileName());
                Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
                file.toFile().deleteOnExit();
                dir.toFile().deleteOnExit();
                return SymbolLookup.libraryLookup(file, arena);
            }
        } catch (IOException e) {
            throw new UnsatisfiedLinkError("cannot unpack " + resource + ": " + e.getMessage());
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), arena);
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("cannot find the C library " + fileName()
                    + ". Set the system property " + PROPERTY + " or the environment variable "
                    + VARIABLE + " to the path of the file " + fileName() + ".");
        }
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'i' -> ValueLayout.JAVA_INT;
            case 'n' -> ValueLayout.JAVA_LONG;
            default -> ValueLayout.ADDRESS;
        };
    }

    private static MethodHandle handleOf(String name, FunctionDescriptor descriptor) {
        MemorySegment symbol = LOOKUP.find(name).orElseThrow(
                () -> new UnsatisfiedLinkError("the C library has no function " + name));
        return LINKER.downcallHandle(symbol, descriptor);
    }

    /** Returns the handle of a C function that returns int32; each letter of sig is one argument. */
    static MethodHandle handle(String name, String sig) {
        MemoryLayout[] args = new MemoryLayout[sig.length()];
        for (int i = 0; i < sig.length(); i++) {
            args[i] = layout(sig.charAt(i));
        }
        return handleOf(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
    }

    static String version() {
        try {
            MemorySegment s = (MemorySegment) VERSION.invokeExact();
            return s.reinterpret(256L).getString(0L, StandardCharsets.UTF_8);
        } catch (Throwable t) {
            throw unexpected(t);
        }
    }

    static void sameLength(String name, double[]... arrays) {
        for (double[] a : arrays) {
            if (a.length != arrays[0].length) {
                throw lengthError(name, arrays[0].length, a.length);
            }
        }
    }

    static void sameLength(String name, float[]... arrays) {
        for (float[] a : arrays) {
            if (a.length != arrays[0].length) {
                throw lengthError(name, arrays[0].length, a.length);
            }
        }
    }

    private static Teos10Exception lengthError(String name, long expected, long found) {
        return new Teos10Exception(ErrorKind.INVALID_INPUT, -1, expected, found, null, null, null,
                name, "the arrays must have the same length");
    }

    static RuntimeException unexpected(Throwable t) {
        if (t instanceof RuntimeException r) {
            return r;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException(t);
    }

    private static String text(MemorySegment detail, long offset, long max) {
        long end = offset;
        while (end < offset + max && detail.get(ValueLayout.JAVA_BYTE, end) != 0) {
            end++;
        }
        byte[] bytes = detail.asSlice(offset, end - offset).toArray(ValueLayout.JAVA_BYTE);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    /** Throws the Java exception for a non-zero status code; no code goes back to the caller. */
    static void check(int code, MemorySegment detail) {
        if (code == 0) {
            return;
        }
        int set = detail.get(ValueLayout.JAVA_INT, 4L);
        Long expected = (set & 1) != 0 ? detail.get(ValueLayout.JAVA_LONG, 8L) : null;
        Long found = (set & 2) != 0 ? detail.get(ValueLayout.JAVA_LONG, 16L) : null;
        Long index = (set & 4) != 0 ? detail.get(ValueLayout.JAVA_LONG, 24L) : null;
        Double expectedValue = (set & 8) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 32L) : null;
        Double foundValue = (set & 16) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 40L) : null;
        int position = (code >> 8) - 1;
        throw new Teos10Exception(ErrorKind.fromNumber(code & 255), position, expected, found,
                index, expectedValue, foundValue, text(detail, 48L, 32L), text(detail, 80L, 128L));
    }
}
