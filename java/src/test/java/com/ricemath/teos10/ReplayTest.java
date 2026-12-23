package com.ricemath.teos10;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays the fixture files of the repository through the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static String camel(String s) {
        String[] parts = s.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    private static double num(String s) {
        return switch (s.toLowerCase()) {
            case "nan" -> Double.NaN;
            case "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY;
            case "-inf", "-infinity" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    private static Method find(String name, boolean f32, int args) {
        Class<?> want = f32 ? float.class : double.class;
        for (Method m : Teos10.class.getMethods()) {
            if (!m.getName().equals(name) || m.getParameterCount() != args) {
                continue;
            }
            boolean ok = true;
            for (Class<?> t : m.getParameterTypes()) {
                ok &= t == want || t == int.class;
            }
            if (ok && m.getReturnType() == want) {
                return m;
            }
        }
        return null;
    }

    private static int replay(String file, boolean f32, List<String> failures) throws IOException {
        List<String> lines = Files.readAllLines(Path.of("tests/fixtures", file));
        Map<String, Integer> col = new HashMap<>();
        double eps = f32 ? Math.pow(2, -23) : Math.pow(2, -52);
        int rows = 0;
        for (String line : lines) {
            if (line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t", -1);
            if (c[0].equals("function")) {
                for (int i = 0; i < c.length; i++) {
                    col.put(c[i], i);
                }
                continue;
            }
            rows++;
            String fn = c[0];
            String variant = c[col.get("variant")];
            List<Object> args = new ArrayList<>();
            if (!variant.equals("-")) {
                for (String v : variant.split(",")) {
                    args.add(Integer.parseInt(v));
                }
            }
            for (int i = 1; i <= 7; i++) {
                String s = c[col.get("a" + i)];
                if (!s.equals("-")) {
                    double v = num(s);
                    args.add(f32 ? (Object) (float) v : (Object) v);
                }
            }
            String at = file + " " + fn + " " + variant + " " + args;
            Method m = find(camel(fn), f32, args.size());
            if (m == null) {
                failures.add(at + ": no Java method");
                continue;
            }
            String error = c[col.get("error")];
            Object result = null;
            Teos10Exception thrown = null;
            try {
                result = m.invoke(null, args.toArray());
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof Teos10Exception t) {
                    thrown = t;
                } else {
                    failures.add(at + ": " + e.getCause());
                    continue;
                }
            } catch (IllegalAccessException e) {
                throw new IllegalStateException(e);
            }
            if (!error.equals("-")) {
                ErrorKind want = error.equals("NoValue") ? ErrorKind.NO_VALUE : ErrorKind.INVALID_INPUT;
                if (thrown == null || thrown.kind() != want) {
                    failures.add(at + ": expected " + error + " got " + (thrown == null ? result : thrown));
                }
                continue;
            }
            if (thrown != null) {
                failures.add(at + ": unexpected " + thrown);
                continue;
            }
            double y = ((Number) result).doubleValue();
            double o = num(c[col.get("o")]);
            double unit = num(c[col.get("k")]) * eps * num(c[col.get("scale")]);
            if (!(Math.abs(y - o) <= unit)) {
                failures.add(at + ": y=" + y + " o=" + o + " bound=" + unit);
            }
            String xs = c[col.get("x")];
            if (!xs.equals("-")) {
                double x = num(xs);
                if (!(Math.abs(y - x) <= unit + Math.abs(x - o))) {
                    failures.add(at + ": y=" + y + " x=" + x + " (route X)");
                }
            }
        }
        return rows;
    }

    private static int replayAir(boolean f32, List<String> failures) throws IOException {
        Path file = Path.of("tests/data", f32 ? "freezing_air_f32.tsv" : "freezing_air.tsv");
        int rows = 0;
        double eps = f32 ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] c = line.split("\t");
            Method m = find(camel(c[0]), f32, 3);
            Object[] args = new Object[3];
            for (int i = 0; i < 3; i++) {
                double v = num(c[i + 1]);
                args[i] = f32 ? (Object) (float) v : (Object) v;
            }
            rows++;
            try {
                double y = ((Number) m.invoke(null, args)).doubleValue();
                if (!c[4].equals("-") || !(Math.abs(y - num(c[5])) <= num(c[7]) * eps * num(c[6]))) {
                    failures.add(line + ": got " + y);
                }
            } catch (InvocationTargetException e) {
                if (!(e.getCause() instanceof Teos10Exception t)
                        || !c[4].equals("InvalidInput:" + t.field())
                        || t.kind() != ErrorKind.INVALID_INPUT) {
                    failures.add(line + ": " + e.getCause());
                }
            } catch (IllegalAccessException e) {
                throw new IllegalStateException(e);
            }
        }
        if (rows != 110) {
            failures.add(file + ": expected 110 rows, got " + rows);
        }
        return rows;
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws IOException when a fixture file cannot be read
     */
    public static void main(String[] args) throws IOException {
        List<String> failures = new ArrayList<>();
        int rows = replay("values.tsv", false, failures) + replay("values_f32.tsv", true, failures)
                + replayAir(false, failures) + replayAir(true, failures);
        for (String f : failures.subList(0, Math.min(failures.size(), 20))) {
            System.out.println("FAIL " + f);
        }
        System.out.println("ReplayTest: " + rows + " rows, " + failures.size() + " failures");
        if (!failures.isEmpty() || rows == 0) {
            System.exit(1);
        }
    }
}
