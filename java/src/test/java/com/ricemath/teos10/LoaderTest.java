package com.ricemath.teos10;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Checks jar extraction, cleanup and missing-platform diagnostics in fresh processes. */
public final class LoaderTest {
    private LoaderTest() {
    }

    private static String probe(Path temp, String... properties) throws IOException, InterruptedException {
        List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED", "-Djava.io.tmpdir=" + temp));
        command.addAll(List.of(properties));
        command.addAll(List.of("-cp", System.getProperty("java.class.path"), "com.ricemath.teos10.Probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        for (String key : List.of("RICEMATH_TEOS10_LIB", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS",
                "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
            builder.environment().remove(key);
        }
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("loader probe timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (process.exitValue() != 0) {
            throw new AssertionError(output);
        }
        return output;
    }

    /**
     * Runs against the packaged jar with no library override.
     * @param args not used
     * @throws IOException if a temporary directory or child process cannot be created
     * @throws InterruptedException if interrupted while waiting
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        Path temp = Files.createTempDirectory("teos10-loader-test-");
        try {
            for (String[] properties : List.of(
                    new String[] {"-Dos.name=Plan9", "-Dos.arch=sparc"},
                    new String[] {"-Dos.name=Linux", "-Dos.arch=sparc"})) {
                String output = probe(temp, properties);
                String platform = properties[0].contains("Plan9") ? "plan9-sparc" : "linux-sparc";
                if (!output.contains(platform) || !output.contains("ricemath.teos10.lib")) {
                    throw new AssertionError("missing platform/property: " + output);
                }
            }
            String output = probe(temp);
            if (!output.strip().matches("[0-9]+\\.[0-9]+\\.[0-9]+")) {
                throw new AssertionError("jar did not load: " + output);
            }
            try (var entries = Files.list(temp)) {
                if (entries.findAny().isPresent()) {
                    throw new AssertionError("extracted library or directory remains after process exit");
                }
            }
        } finally {
            Files.deleteIfExists(temp);
        }
        System.out.println("LoaderTest: ok (jar load, cleanup, missing OS and architecture)");
    }
}
