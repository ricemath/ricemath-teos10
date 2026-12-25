package com.ricemath.teos10;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays tests/data/uncertain_reference.tsv against the Measured overloads. */
public final class UncertainReferenceTest {
    private static final double SPREAD = 0.01;

    private UncertainReferenceTest() {
    }

    private static String camel(String s) {
        String[] parts = s.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    private static void fail(String what) {
        System.out.println("FAIL " + what);
        System.exit(1);
    }

    private static Method find(String name, int measured, int ints) {
        for (Method m : Teos10.class.getMethods()) {
            int mc = 0;
            int ic = 0;
            for (Class<?> t : m.getParameterTypes()) {
                if (t == Measured.class) {
                    mc++;
                } else if (t == int.class) {
                    ic++;
                }
            }
            if (m.getName().equals(name) && m.getParameterCount() == mc + ic && mc == measured
                    && ic == ints && m.getReturnType() == Result.class) {
                return m;
            }
        }
        return null;
    }

    public static void main(String[] args) throws IOException, IllegalAccessException {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"));
        int count = 0;
        for (String line : lines.subList(2, lines.size())) {
            String[] f = line.split("\t");
            String fn = f[0];
            boolean sw = fn.startsWith("sw:");
            int[] orders = new int[0];
            if (sw) {
                fn = fn.substring(3);
            } else if (fn.startsWith("gibbs_ice_")) {
                String[] o = fn.substring(10).split("_");
                orders = new int[] {Integer.parseInt(o[0]), Integer.parseInt(o[1])};
                fn = "gibbs_ice";
            }
            // Columns: inputs (sw: sa t p; ice: t p p_ref), value, derivatives of the used inputs.
            int nIn = sw ? 3 : (fn.equals("pt_from_t_ice") ? 3 : 2);
            int valueAt = sw ? 3 : 3;
            int gradAt = 4;
            Method m = find(camel(fn), nIn, orders.length);
            if (m == null) {
                fail("no Measured overload for " + f[0]);
                return;
            }
            Object[] call = new Object[orders.length + nIn];
            for (int i = 0; i < orders.length; i++) {
                call[i] = orders[i];
            }
            double[] want = new double[nIn];
            double scale = 0.0;
            for (int i = 0; i < nIn; i++) {
                call[orders.length + i] = new Measured(Double.parseDouble(f[1 + i]), SPREAD);
                want[i] = Double.parseDouble(f[gradAt + i]);
                scale = Math.max(scale, Math.abs(want[i]));
            }
            double wantValue = Double.parseDouble(f[valueAt]);
            Result r;
            try {
                r = (Result) m.invoke(null, call);
            } catch (InvocationTargetException e) {
                fail(line + ": " + e.getCause());
                return;
            }
            double var = 0.0;
            for (int i = 0; i < nIn; i++) {
                double g = r.gradient()[i];
                if (Math.abs(g - want[i]) > 1e-9 * Math.abs(want[i]) + 1e-11 * scale) {
                    fail(line + ": gradient " + g + " against " + want[i]);
                }
                var += want[i] * want[i] * SPREAD * SPREAD;
            }
            if (Math.abs(r.value() - wantValue) > 1e-9 * Math.abs(wantValue) + 1e-12) {
                fail(line + ": value " + r.value() + " against " + wantValue);
            }
            double wantStd = Math.sqrt(var);
            if (Math.abs(r.stdDev() - wantStd) > 1e-9 * wantStd + 1e-11 * scale * SPREAD) {
                fail(line + ": stdDev " + r.stdDev() + " against " + wantStd);
            }
            count++;
        }
        if (count != 14 * 5 + 6 * 5 + 5 + 10 + 14 * 5) {
            fail("row count " + count);
        }
        System.out.println("UncertainReferenceTest ok: " + count + " rows");
    }
}
