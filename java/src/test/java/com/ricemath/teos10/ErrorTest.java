package com.ricemath.teos10;

import java.io.IOException;
import java.nio.file.Path;
import java.util.List;

/** Checks that rejected input gives a Java exception and that a missing library gives a clear message. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void require(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException when the child process cannot start
     * @throws InterruptedException when the wait for the child process is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        Teos10Exception e = null;
        try {
            Teos10.rhoT(-1.0, 10.0, 0.0);
        } catch (Teos10Exception caught) {
            e = caught;
        }
        require(e != null, "rhoT with a negative salinity must throw");
        require(e.kind() == ErrorKind.INVALID_INPUT, "kind is invalid input: " + e.kind());
        require(e.field().equals("sa"), "field is sa: " + e.field());
        require(e.position() == 0, "position is 0: " + e.position());
        require(!e.reason().isEmpty(), "reason is set");
        System.out.println("error: " + e.getMessage());

        try {
            Teos10.nSquaredProfile(new double[] {35.0}, new double[] {10.0}, new double[] {0.0}, 9.81);
            require(false, "a profile of one level must throw");
        } catch (Teos10Exception caught) {
            require(caught.kind() == ErrorKind.INVALID_INPUT, "profile kind");
            require(caught.expected() != null && caught.expected() == 2L, "profile expected 2");
        }
        try {
            Teos10.nSquaredProfile(new double[] {35.0, 35.0}, new double[] {10.0},
                    new double[] {0.0, 1.0}, 9.81);
            require(false, "arrays of different length must throw");
        } catch (Teos10Exception caught) {
            require(caught.kind() == ErrorKind.INVALID_INPUT, "length kind");
        }
        // The process is still alive after the errors: a good call works.
        require(Math.abs(Teos10.rhoT(35.0, 10.0, 0.0) - 1027.0) < 5.0, "good call after errors");

        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        Process p = new ProcessBuilder(List.of(java, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.teos10.lib=/nonexistent/libricemath_teos10_capi.so",
                "-cp", System.getProperty("java.class.path"), "com.ricemath.teos10.Probe"))
                .redirectErrorStream(true).start();
        String text = new String(p.getInputStream().readAllBytes());
        p.waitFor();
        require(text.contains("ricemath.teos10.lib"), "loader message names the property: " + text);
        require(text.contains("libricemath_teos10_capi"), "loader message names the file: " + text);
        System.out.println("ErrorTest: ok");
    }
}
