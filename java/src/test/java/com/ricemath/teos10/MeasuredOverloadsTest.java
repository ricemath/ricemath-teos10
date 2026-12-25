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
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Checks the Measured overloads of every in-scope method against the plain methods. */
public final class MeasuredOverloadsTest {
    private static final Map<String, Double> SAMPLE = new HashMap<>();

    static {
        String[][] rows = {{"sa", "35"}, {"sp", "35"}, {"sr", "35"}, {"delta_sa", "0.1"}, {"t", "10"},
            {"ct", "10"}, {"pt", "10"}, {"pt0", "-5"}, {"p", "100"}, {"p_ref", "0"}, {"lat", "30"},
            {"z", "-100"}, {"rho", "1027"}, {"h", "40000"}, {"h_bulk", "-5000"}, {"h_pot_bulk", "-5000"},
            {"entropy", "300"}, {"saturation_fraction", "0.5"}, {"w_ih", "0.1"}, {"t_ih", "-10"},
            {"strf_a", "1"}, {"strf_b", "2"}, {"distance", "1000"}, {"grav", "9.8"}, {"sa1", "35"},
            {"sa2", "35.1"}, {"ct1", "10"}, {"ct2", "9"}, {"p1", "100"}, {"p2", "200"}, {"sa_bulk", "35"}};
        for (String[] r : rows) {
            SAMPLE.put(r[0], Double.valueOf(r[1]));
        }
    }

    private MeasuredOverloadsTest() {
    }

    private static void require(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    private static String camel(String s) {
        String[] parts = s.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    private static boolean allOf(Method m, Class<?> a, Class<?> b) {
        for (Class<?> t : m.getParameterTypes()) {
            if (t != a && t != b) {
                return false;
            }
        }
        return true;
    }

    private static Method find(String name, boolean measured) {
        for (Method m : Teos10.class.getMethods()) {
            if (m.getName().equals(name) && (measured ? allOf(m, Measured.class, int.class)
                    : allOf(m, double.class, int.class))) {
                return m;
            }
        }
        return null;
    }

    private static Object[] orderArgs(int n) {
        return new Object[] {0, 1, 0}.length >= n ? java.util.Arrays.copyOf(new Object[] {0, 1, 0}, n) : null;
    }

    private static double[] values(List<String> names, Map<String, Double> over) {
        double[] v = new double[names.size()];
        for (int i = 0; i < v.length; i++) {
            Double o = over.get(names.get(i));
            v[i] = o != null ? o : SAMPLE.get(names.get(i));
        }
        return v;
    }

    private static Object plain(Method m, int orders, double[] v) throws ReflectiveOperationException {
        Object[] args = new Object[orders + v.length];
        Object[] o = orderArgs(orders);
        for (int i = 0; i < orders; i++) {
            args[i] = o[i];
        }
        for (int i = 0; i < v.length; i++) {
            args[orders + i] = v[i];
        }
        return m.invoke(null, args);
    }

    private static Object measured(Method m, int orders, double[] v, double u, int near)
            throws ReflectiveOperationException {
        Object[] args = new Object[orders + v.length];
        Object[] o = orderArgs(orders);
        for (int i = 0; i < orders; i++) {
            args[i] = o[i];
        }
        for (int i = 0; i < v.length; i++) {
            args[orders + i] = new Measured(v[i], i == near ? u : 0.0);
        }
        return m.invoke(null, args);
    }

    private static double[] flat(Object plainResult) {
        if (plainResult instanceof Double d) {
            return new double[] {d};
        }
        if (plainResult instanceof Teos10.Pair p) {
            return new double[] {p.first(), p.second()};
        }
        Teos10.Triple t = (Teos10.Triple) plainResult;
        return new double[] {t.first(), t.second(), t.third()};
    }

    private static Teos10Exception thrown(InvocationTargetException e) {
        return (Teos10Exception) e.getCause();
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a file cannot be read or a call fails in an unexpected way
     */
    public static void main(String[] args) throws Exception {
        // Compile-time check: plain calls with doubles, floats and whole numbers pick no Measured form.
        double d = Teos10.rhoT(35.0, 10.0, 1000.0);
        float f = Teos10.rhoT(35.0f, 10.0f, 1000.0f);
        float w = Teos10.rhoT(35, 10, 1000);
        require(d > 1000.0 && f > 1000.0f && w > 1000.0f, "plain calls");

        String scope = Files.readString(Path.of("docs/uncertainty-scope.md"));
        Matcher sm = Pattern.compile("^\\| `(\\w+)::(\\w+)` \\| in scope", Pattern.MULTILINE).matcher(scope);
        List<String> inScope = new ArrayList<>();
        while (sm.find()) {
            inScope.add(camel(sm.group(2)));
        }
        require(inScope.size() >= 90, "scope rows: " + inScope.size());
        for (String name : inScope) {
            require(find(name, true) != null, "no Measured overload of " + name);
        }

        String header = Files.readString(Path.of("capi/include/ricemath_teos10_measured.h"));
        Matcher hm = Pattern.compile("int32_t rm_teos10_(\\w+)_u\\(([^)]*)\\);").matcher(header);
        int checked = 0;
        int okValues = 0;
        int errors = 0;
        int warned = 0;
        while (hm.find()) {
            if (hm.group(1).endsWith("_f32")) {
                continue;
            }
            String name = camel(hm.group(1));
            List<String> names = new ArrayList<>();
            int orders = 0;
            for (String part : hm.group(2).split(",")) {
                String[] w2 = part.trim().split("\\s+");
                if (part.trim().startsWith("uint32_t")) {
                    orders++;
                } else if (part.trim().startsWith("rm_measured ")) {
                    names.add(w2[w2.length - 1]);
                }
            }
            Method pm = find(name, false);
            Method mm = find(name, true);
            require(pm != null && mm != null, "methods of " + name);
            require(mm.getReturnType() == Result.class || mm.getReturnType() == Result[].class,
                    "return type of " + name);
            double[] v = values(names, Map.of());
            Object expected = null;
            Teos10Exception plainError = null;
            try {
                expected = plain(pm, orders, v);
            } catch (InvocationTargetException e) {
                plainError = thrown(e);
            }
            try {
                Object got = measured(mm, orders, v, 0.0, -1);
                require(plainError == null, name + ": plain threw but the overload did not");
                double[] ex = flat(expected);
                Result[] rs = got instanceof Result r ? new Result[] {r} : (Result[]) got;
                require(rs.length == ex.length, name + ": output count");
                for (int i = 0; i < ex.length; i++) {
                    require(Double.doubleToRawLongBits(rs[i].value()) == Double.doubleToRawLongBits(ex[i]),
                            name + ": bits of output " + i);
                    require(rs[i].stdDev() == 0.0, name + ": stdDev of output " + i);
                }
                okValues++;
            } catch (InvocationTargetException e) {
                Teos10Exception me = thrown(e);
                require(plainError != null, name + ": overload threw " + me.getMessage());
                require(me.kind() == plainError.kind(), name + ": kind " + me.kind() + " vs " + plainError.kind());
                errors++;
            }
            // A nominal value outside the range: the first input of the real inputs set to -1 for sa-like names.
            if (names.get(0).startsWith("sa") && !name.equals("saFromRho")) {
                double[] bad = values(names, Map.of(names.get(0), -1.0));
                Teos10Exception pe = null;
                try {
                    plain(pm, orders, bad);
                } catch (InvocationTargetException e) {
                    pe = thrown(e);
                }
                try {
                    measured(mm, orders, bad, 0.0, -1);
                    require(pe == null, name + ": out of range accepted by the overload only");
                } catch (InvocationTargetException e) {
                    Teos10Exception me = thrown(e);
                    require(pe != null && me.kind() == pe.kind() && me.field().equals(pe.field()),
                            name + ": out-of-range error differs: " + me.getMessage());
                    require(!me.reason().isEmpty(), name + ": error has a reason");
                }
            }
            checked++;
        }
        // Near a limit: sa = 0.01 g/kg with a standard deviation of 0.01 gives the warning.
        Result nl = Teos10.rhoT(new Measured(0.01, 0.01), Measured.exact(10.0), Measured.exact(100.0));
        require(nl.isAvailable() && !nl.warnings().isEmpty() && nl.warnings().get(0).contains("near_limit"),
                "near_limit: " + nl);
        require(nl.stdDev() > 0.0, "stdDev of the near-limit result");
        warned++;
        // A multi-output function returns one Result for each output.
        Result[] fr = Teos10.frazilProperties(new Measured(35.0, 0.01), new Measured(-5000.0, 100.0),
                Measured.exact(100.0));
        require(fr.length == 3, "frazil outputs");
        Teos10Exception ie = null;
        try {
            Teos10.gibbs(0, 0, 0, new Measured(-1.0, 0.0), Measured.exact(10.0), Measured.exact(0.0));
        } catch (Teos10Exception e) {
            ie = e;
        }
        require(ie != null && ie.kind() == ErrorKind.INVALID_INPUT && "sa".equals(ie.field()), "gibbs error: " + ie);
        System.out.println("measured overloads: " + inScope.size() + " in scope, " + checked + " compared, "
                + okValues + " values, " + errors + " errors, " + warned + " warned: ok");
    }
}
