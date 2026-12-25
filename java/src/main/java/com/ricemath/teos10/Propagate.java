package com.ricemath.teos10;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The lower-level methods that propagate standard deviations through a function: arrays of values
 * and standard deviations and a correlation matrix (identity when null), and no third-party package.
 */
public final class Propagate {
    private static final System.Logger LOG = System.getLogger("com.ricemath.teos10");
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Propagate() {
    }

    /**
     * Returns the variance: the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].
     *
     * @param g the gradient
     * @param u the standard deviations
     * @param r the correlation matrix, or null for the identity
     * @return the variance
     */
    public static double variance(double[] g, double[] u, double[][] r) {
        double sum = 0.0;
        for (int i = 0; i < g.length; i++) {
            for (int j = 0; j < g.length; j++) {
                double c = r == null ? (i == j ? 1.0 : 0.0) : r[i][j];
                sum += g[i] * g[j] * u[i] * u[j] * c;
            }
        }
        return sum;
    }

    /**
     * Tells if nominal plus or minus 2 standard deviations leaves the range.
     *
     * @param value the nominal value
     * @param stdDev the standard deviation
     * @param low the lower limit of the range
     * @param high the upper limit of the range
     * @return true when near a limit
     */
    public static boolean nearLimit(double value, double stdDev, double low, double high) {
        return value - 2.0 * stdDev < low || value + 2.0 * stdDev > high;
    }

    /**
     * Makes the near_limit warning text of an input and writes it as one logger WARNING.
     *
     * @param input the name of the input
     * @return the warning text
     */
    static String nearLimitWarning(String input) {
        String text = "near_limit: " + input;
        LOG.log(System.Logger.Level.WARNING, text);
        return text;
    }

    /**
     * Applies the seam rule to an output. A step s at most 0.01 u is a CORNER: stdDev becomes u + s,
     * the gradient is scaled by (u + s) / u and the near_limit warning is added. A larger step is a
     * JUMP: the output is unavailable.
     *
     * @param r the output
     * @param step the size s of the step of the value at the seam
     * @param name the name of the function, for the reason
     * @return the output after the rule
     */
    public static Result seam(Result r, double step, String name) {
        if (!r.isAvailable()) {
            return r;
        }
        double u = r.stdDev();
        if (step <= 0.01 * u || (u == 0.0 && step <= 0.0)) {
            double scale = u == 0.0 ? 1.0 : (u + step) / u;
            double[] g = r.gradient();
            for (int i = 0; i < g.length; i++) {
                g[i] *= scale;
            }
            List<String> w = new ArrayList<>(r.warnings());
            w.add(nearLimitWarning("seam of " + name));
            return new Result(r.value(), u + step, g, w, true, "");
        }
        return new Result(Double.NaN, Double.NaN, null, r.warnings(), false,
                "jump at the seam of " + name + ": step " + step + " is more than 1 % of stdDev " + u);
    }

    /**
     * Throws when no output of a function is available.
     *
     * @param name the name of the function
     * @param results the outputs
     * @return the same outputs
     * @throws Teos10Exception with kind STD_DEV_UNAVAILABLE when no output is left
     */
    public static Result[] requireOutput(String name, Result[] results) {
        for (Result r : results) {
            if (r.isAvailable()) {
                return results;
            }
        }
        throw new Teos10Exception(ErrorKind.STD_DEV_UNAVAILABLE, -1, null, null, null, null, null, name,
                "no output of the function is available");
    }

    /**
     * Calls a C function with the ending _propagate for any function.
     *
     * @param cName the C name without the ending, for example rm_teos10_rho_t
     * @param inputNames the names of the inputs in order
     * @param outputs the number of outputs
     * @param value the input values
     * @param stdDev the input standard deviations
     * @param corr the correlation matrix, or null for the identity
     * @return the outputs
     * @throws Teos10Exception when the library rejects the input
     */
    public static Result[] call(String cName, String[] inputNames, int outputs, double[] value,
            double[] stdDev, double[][] corr) {
        return call(cName, new int[0], inputNames, outputs, value, stdDev, corr);
    }

    /**
     * Calls a C function with the ending _propagate that takes derivative orders first.
     *
     * @param cName the C name without the ending, for example rm_teos10_gibbs
     * @param orders the order arguments, in order, or an empty array
     * @param inputNames the names of the real inputs in order
     * @param outputs the number of outputs
     * @param value the input values
     * @param stdDev the input standard deviations
     * @param corr the correlation matrix, or null for the identity
     * @return the outputs
     * @throws Teos10Exception when the library rejects the input
     */
    public static Result[] call(String cName, int[] orders, String[] inputNames, int outputs,
            double[] value, double[] stdDev, double[][] corr) {
        int n = inputNames.length;
        Native.sameLength(cName, value, stdDev);
        if (value.length != n) {
            throw new Teos10Exception(ErrorKind.INVALID_INPUT, -1, (long) n, (long) value.length, null,
                    null, null, cName, "wrong number of inputs");
        }
        MethodHandle h = HANDLES.computeIfAbsent(cName, k -> Native.handle(k + "_propagate",
                "i".repeat(orders.length) + "pppppppp"));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment c = MemorySegment.NULL;
            if (corr != null) {
                double[] flat = new double[n * n];
                for (int i = 0; i < n; i++) {
                    if (corr[i].length != n) {
                        throw new Teos10Exception(ErrorKind.INVALID_INPUT, -1, (long) n, (long) corr[i].length,
                                (long) i, null, null, "corr", "the matrix must be square");
                    }
                    System.arraycopy(corr[i], 0, flat, i * n, n);
                }
                c = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            }
            MemorySegment ov = arena.allocate(8L * outputs, 8);
            MemorySegment os = arena.allocate(8L * outputs, 8);
            MemorySegment on = arena.allocate(4L * outputs, 8);
            MemorySegment og = arena.allocate(8L * outputs * n, 8);
            int code;
            if (orders.length == 0) {
                code = (int) h.invokeExact(v, s, c, ov, os, on, og, det);
            } else {
                List<Object> args = new ArrayList<>();
                for (int o : orders) {
                    args.add(o);
                }
                args.addAll(List.of(v, s, c, ov, os, on, og, det));
                code = (int) h.invokeWithArguments(args);
            }
            Native.check(code, det);
            Result[] out = new Result[outputs];
            for (int k = 0; k < outputs; k++) {
                int note = on.getAtIndex(ValueLayout.JAVA_INT, k);
                int kind = note & 255;
                int pos = (note >> 8) - 1;
                List<String> w = new ArrayList<>();
                if (kind == 1) {
                    w.add(nearLimitWarning(pos >= 0 && pos < n ? inputNames[pos] : "input"));
                }
                if (kind == 2) {
                    out[k] = new Result(Double.NaN, Double.NaN, null, w, false,
                            "the standard deviation of output " + k + " of " + cName + " is unavailable");
                    continue;
                }
                double[] g = new double[n];
                for (int i = 0; i < n; i++) {
                    g[i] = og.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) k * n + i);
                }
                out[k] = new Result(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, k),
                        os.getAtIndex(ValueLayout.JAVA_DOUBLE, k), g, w, true, "");
            }
            return out;
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    /**
     * Propagates standard deviations through {@code rho_t}.
     *
     * @param value the values of sa, t and p
     * @param stdDev the standard deviations of sa, t and p
     * @param corr the correlation matrix, or null for the identity
     * @return the one output
     * @throws Teos10Exception when the library rejects the input
     */
    public static Result rhoTPropagate(double[] value, double[] stdDev, double[][] corr) {
        return requireOutput("rho_t", call("rm_teos10_rho_t", new String[] {"sa", "t", "p"}, 1, value,
                stdDev, corr))[0];
    }

    /**
     * Calls a C _propagate function with one Measured for each real input and keeps the order of
     * the plain method. It is the base of the Measured overloads of {@link Teos10}.
     *
     * @param cName the C name without the ending
     * @param orders the order arguments, or an empty array
     * @param inputNames the names of the real inputs in order
     * @param outputs the number of outputs
     * @param in the inputs
     * @return the outputs; at least one is available
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    static Result[] measured(String cName, int[] orders, String[] inputNames, int outputs, Measured... in) {
        double[] v = new double[in.length];
        double[] u = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            v[i] = in[i].value();
            u[i] = in[i].stdDev();
        }
        return requireOutput(cName, call(cName, orders, inputNames, outputs, v, u, null));
    }
}
