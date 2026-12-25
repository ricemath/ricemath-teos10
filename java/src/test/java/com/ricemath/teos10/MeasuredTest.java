package com.ricemath.teos10;

import java.util.ArrayList;
import java.util.List;

/** Checks Measured, Result, the Propagate methods and the seam helpers. */
public final class MeasuredTest {
    private MeasuredTest() {
    }

    private static void require(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= 1e-12 * Math.max(1.0, Math.abs(b));
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                require(false, "stdDev " + bad + " must throw");
            } catch (Teos10Exception e) {
                require(e.getMessage().contains("stdDev"), "message names stdDev: " + e.getMessage());
                require(e.kind() == ErrorKind.INVALID_STD_DEV, "kind: " + e.kind());
            }
        }
        Measured m = Measured.exact(3.5);
        require(m.value() == 3.5 && m.stdDev() == 0.0, "exact");

        double[] v = {35.0, 10.0, 100.0};
        double[] u = {0.01, 0.01, 1.0};
        Result r = Propagate.rhoTPropagate(v, u, null);
        double[] g = r.gradient();
        require(r.warnings().isEmpty(), "no warning: " + r);
        require(near(r.stdDev() * r.stdDev(), Propagate.variance(g, u, null)), "identity variance");
        require(near(Propagate.variance(g, u, null), g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1]
                + g[2] * g[2] * u[2] * u[2]), "identity sum");

        double[][] c = {{1, 0.5, 0.2}, {0.5, 1, -0.3}, {0.2, -0.3, 1}};
        Result rc = Propagate.rhoTPropagate(v, u, c);
        require(near(rc.stdDev() * rc.stdDev(), Propagate.variance(rc.gradient(), u, c)), "correlated variance");

        Result ex = Propagate.rhoTPropagate(v, new double[] {0, 0, 0}, null);
        require(ex.stdDev() == 0.0, "exact inputs give 0");

        List<String> logged = new ArrayList<>();
        Result nl = Propagate.rhoTPropagate(new double[] {0.01, 10.0, 100.0}, u, null);
        require(nl.isAvailable() && !nl.warnings().isEmpty(), "near_limit warning: " + nl);
        require(nl.warnings().get(0).contains("near_limit") && nl.warnings().get(0).contains("sa"),
                "warning names input: " + nl.warnings());
        require(nl.toString().contains("near_limit"), "toString shows warnings");
        logged.addAll(nl.warnings());
        require(Propagate.nearLimit(0.01, 0.01, 0.0, 40.0) && !Propagate.nearLimit(20, 0.01, 0.0, 40.0),
                "nearLimit helper");

        Result jump = Propagate.seam(r, 1.0, "rho_t");
        require(!jump.isAvailable(), "jump unavailable");
        try {
            jump.value();
            require(false, "reading must throw");
        } catch (Teos10Exception e) {
            require(e.kind() == ErrorKind.STD_DEV_UNAVAILABLE && e.reason().contains("jump"), "reason");
        }
        double s = 0.001 * r.stdDev();
        Result corner = Propagate.seam(r, s, "rho_t");
        require(near(corner.stdDev(), r.stdDev() + s), "corner stdDev");
        require(near(corner.gradient()[0], g[0] * (r.stdDev() + s) / r.stdDev()), "corner gradient");
        require(!corner.warnings().isEmpty() && corner.warnings().get(0).contains("near_limit"), "corner warning");
        try {
            Propagate.requireOutput("f", new Result[] {jump});
            require(false, "no output must throw");
        } catch (Teos10Exception e) {
            require(e.kind() == ErrorKind.STD_DEV_UNAVAILABLE, "no output kind");
        }
        System.out.println("measured: ok");
    }
}
