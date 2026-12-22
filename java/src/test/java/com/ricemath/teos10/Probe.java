package com.ricemath.teos10;

/** Calls one method so that the loader runs; the test starts it with a wrong library path. */
public final class Probe {
    private Probe() {
    }

    /**
     * Calls the loader and prints the failure text.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        try {
            System.out.println(Teos10.version());
        } catch (Throwable t) {
            Throwable cause = t.getCause() != null ? t.getCause() : t;
            System.out.println(t + " " + cause);
        }
    }
}
