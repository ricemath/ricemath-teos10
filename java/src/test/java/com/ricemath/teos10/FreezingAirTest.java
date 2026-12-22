package com.ricemath.teos10;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;

/** Checks both air-saturated freezing functions against the independent reference files. */
public final class FreezingAirTest {
    private FreezingAirTest() { }

    /**
     * Replays both precisions, including invalid inputs and their argument names.
     * @param args unused
     * @throws IOException if reference data cannot be read
     * @throws ReflectiveOperationException if a binding is missing or inaccessible
     */
    public static void main(String[] args) throws IOException, ReflectiveOperationException {
        int rows = 0;
        for (boolean f32 : new boolean[] {false, true}) {
            Path path = Path.of("tests/data/freezing_air" + (f32 ? "_f32" : "") + ".tsv");
            Class<?> type = f32 ? float.class : double.class;
            for (String line : Files.readAllLines(path)) {
                if (line.startsWith("#") || line.startsWith("function")) { continue; }
                String[] c = line.split("\t");
                String name = c[0].equals("t_freezing_air") ? "tFreezingAir" : "ctFreezingAir";
                Method method = Teos10.class.getMethod(name, type, type, type);
                Object[] values = new Object[3];
                for (int i = 0; i < 3; i++) {
                    double v = switch (c[i + 1].toLowerCase()) {
                        case "nan" -> Double.NaN;
                        case "inf" -> Double.POSITIVE_INFINITY;
                        default -> Double.parseDouble(c[i + 1]);
                    };
                    values[i] = f32 ? (Object) (float) v : (Object) v;
                }
                try {
                    double y = ((Number) method.invoke(null, values)).doubleValue();
                    double bound = Double.parseDouble(c[7]) * Math.scalb(1.0, f32 ? -23 : -52)
                        * Double.parseDouble(c[6]);
                    if (!c[4].equals("-") || !(Math.abs(y - Double.parseDouble(c[5])) <= bound)) {
                        throw new AssertionError(line + ": " + y);
                    }
                } catch (InvocationTargetException e) {
                    if (!(e.getCause() instanceof Teos10Exception t)
                        || t.kind() != ErrorKind.INVALID_INPUT
                        || !c[4].equals("InvalidInput:" + t.field())) {
                        throw new AssertionError(line, e.getCause());
                    }
                }
                rows++;
            }
        }
        String page = Files.readString(Path.of("java/README.md"));
        for (double result : new double[] {Teos10.tFreezingAir(35.16504, 0.0, 1.0),
                Teos10.ctFreezingAir(35.16504, 0.0, 1.0)}) {
            String output = String.format(java.util.Locale.ROOT, "%.9f", result);
            if (!page.contains(output)) { throw new AssertionError("example output " + output); }
        }
        if (rows != 220) { throw new AssertionError("rows=" + rows); }
        System.out.println("FreezingAirTest: 220 reference rows passed");
    }
}
