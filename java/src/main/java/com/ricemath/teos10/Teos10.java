package com.ricemath.teos10;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;

/**
 * Seawater functions of TEOS-10. Each method calls the C library. Each call has its own confined
 * memory, so the methods are safe from more than one thread.
 *
 * <p>A method with {@code double} arguments is the f64 form. A method with {@code float}
 * arguments is the f32 form. Write {@code 35.0} for a double and {@code 35.0f} for a float: a
 * whole-number literal such as {@code 35} picks the float form.
 *
 * <p>Every method throws {@link Teos10Exception} when the library rejects the input.
 */
public final class Teos10 {
    private static final int[] NO_ORDERS = new int[0];

    private Teos10() {
    }

    /**
     * Two results of one call, in the order of the function description.
     *
     * @param first one result
     * @param second one result
     */
    public record Pair(double first, double second) {
    }

    /**
     * Two results of one f32 call, in the order of the function description.
     *
     * @param first one result
     * @param second one result
     */
    public record PairF32(float first, float second) {
    }

    /**
     * Three results of one call, in the order of the function description.
     *
     * @param first one result
     * @param second one result
     * @param third one result
     */
    public record Triple(double first, double second, double third) {
    }

    /**
     * Three results of one f32 call, in the order of the function description.
     *
     * @param first one result
     * @param second one result
     * @param third one result
     */
    public record TripleF32(float first, float second, float third) {
    }

    /**
     * Buoyancy frequency squared and midpoint pressure of a profile.
     *
     * @param n2 buoyancy frequency squared in 1/s^2, one value for each pair of levels
     * @param pMid midpoint pressure in dbar, one value for each pair of levels
     */
    public record Profile(double[] n2, double[] pMid) {
    }

    /**
     * The f32 form of {@link Profile}.
     *
     * @param n2 buoyancy frequency squared in 1/s^2, one value for each pair of levels
     * @param pMid midpoint pressure in dbar, one value for each pair of levels
     */
    public record ProfileF32(float[] n2, float[] pMid) {
    }

    /**
     * Turner angle, stability ratio and midpoint pressure of a profile.
     *
     * @param tu Turner angle in degrees, one value for each pair of levels
     * @param rsubrho stability ratio, one value for each pair of levels
     * @param pMid midpoint pressure in dbar, one value for each pair of levels
     */
    public record TurnerProfile(double[] tu, double[] rsubrho, double[] pMid) {
    }

    /**
     * The f32 form of {@link TurnerProfile}.
     *
     * @param tu Turner angle in degrees, one value for each pair of levels
     * @param rsubrho stability ratio, one value for each pair of levels
     * @param pMid midpoint pressure in dbar, one value for each pair of levels
     */
    public record TurnerProfileF32(float[] tu, float[] rsubrho, float[] pMid) {
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }
    private static final MethodHandle H_SR_FROM_SP = Native.handle("rm_teos10_sr_from_sp", "dpp");
    /**
     * Calls the C function {@code rm_teos10_sr_from_sp}.
     *
     * @param sp input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double srFromSp(double sp) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SR_FROM_SP.invokeExact(sp, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SR_FROM_SP_F32 = Native.handle("rm_teos10_sr_from_sp_f32", "fpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sr_from_sp_f32}.
     *
     * @param sp input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float srFromSp(float sp) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SR_FROM_SP_F32.invokeExact(sp, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SP_FROM_SR = Native.handle("rm_teos10_sp_from_sr", "dpp");
    /**
     * Calls the C function {@code rm_teos10_sp_from_sr}.
     *
     * @param sr input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double spFromSr(double sr) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SP_FROM_SR.invokeExact(sr, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SP_FROM_SR_F32 = Native.handle("rm_teos10_sp_from_sr_f32", "fpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sp_from_sr_f32}.
     *
     * @param sr input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float spFromSr(float sr) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SP_FROM_SR_F32.invokeExact(sr, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FROM_SP = Native.handle("rm_teos10_sa_from_sp", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sa_from_sp}.
     *
     * @param sp input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double saFromSp(double sp, double deltaSa) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SA_FROM_SP.invokeExact(sp, deltaSa, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FROM_SP_F32 = Native.handle("rm_teos10_sa_from_sp_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sa_from_sp_f32}.
     *
     * @param sp input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float saFromSp(float sp, float deltaSa) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SA_FROM_SP_F32.invokeExact(sp, deltaSa, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SP_FROM_SA = Native.handle("rm_teos10_sp_from_sa", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sp_from_sa}.
     *
     * @param sa input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double spFromSa(double sa, double deltaSa) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SP_FROM_SA.invokeExact(sa, deltaSa, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SP_FROM_SA_F32 = Native.handle("rm_teos10_sp_from_sa_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sp_from_sa_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float spFromSa(float sa, float deltaSa) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SP_FROM_SA_F32.invokeExact(sa, deltaSa, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_T = Native.handle("rm_teos10_pt_from_t", "ddddpp");
    /**
     * Calls the C function {@code rm_teos10_pt_from_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ptFromT(double sa, double t, double p, double pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT_FROM_T.invokeExact(sa, t, p, pRef, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_T_F32 = Native.handle("rm_teos10_pt_from_t_f32", "ffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt_from_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ptFromT(float sa, float t, float p, float pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PT_FROM_T_F32.invokeExact(sa, t, p, pRef, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_AIR = Native.handle("rm_teos10_t_freezing_air", "dddpp");
    /**
     * Returns the in-situ freezing temperature with air saturation.
     * The air correction is a linear approximation with no pressure term.
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception for invalid inputs, undefined results or failed convergence
     */
    public static double tFreezingAir(double sa, double p, double saturationFraction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_T_FREEZING_AIR.invokeExact(sa, p, saturationFraction, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_AIR_F32 = Native.handle("rm_teos10_t_freezing_air_f32", "fffpp");
    /**
     * Returns the in-situ freezing temperature with air saturation.
     * The air correction is a linear approximation with no pressure term.
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception for invalid inputs, undefined results or failed convergence
     */
    public static float tFreezingAir(float sa, float p, float saturationFraction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_T_FREEZING_AIR_F32.invokeExact(sa, p, saturationFraction, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FREEZING_AIR = Native.handle("rm_teos10_ct_freezing_air", "dddpp");
    /**
     * Returns the Conservative freezing temperature with air saturation.
     * The air correction is a linear approximation with no pressure term.
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception for invalid inputs, undefined results or failed convergence
     */
    public static double ctFreezingAir(double sa, double p, double saturationFraction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FREEZING_AIR.invokeExact(sa, p, saturationFraction, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FREEZING_AIR_F32 = Native.handle("rm_teos10_ct_freezing_air_f32", "fffpp");
    /**
     * Returns the Conservative freezing temperature with air saturation.
     * The air correction is a linear approximation with no pressure term.
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception for invalid inputs, undefined results or failed convergence
     */
    public static float ctFreezingAir(float sa, float p, float saturationFraction) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_FREEZING_AIR_F32.invokeExact(sa, p, saturationFraction, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT0_FROM_T = Native.handle("rm_teos10_pt0_from_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_pt0_from_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double pt0FromT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT0_FROM_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT0_FROM_T_F32 = Native.handle("rm_teos10_pt0_from_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt0_from_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float pt0FromT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PT0_FROM_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_RHO_T = Native.handle("rm_teos10_rho_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_rho_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double rhoT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_RHO_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_RHO_T_F32 = Native.handle("rm_teos10_rho_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_rho_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float rhoT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_RHO_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_T = Native.handle("rm_teos10_specvol_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_specvol_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double specvolT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SPECVOL_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_T_F32 = Native.handle("rm_teos10_specvol_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_specvol_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float specvolT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SPECVOL_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_WRT_T = Native.handle("rm_teos10_alpha_wrt_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_alpha_wrt_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double alphaWrtT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ALPHA_WRT_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_WRT_T_F32 = Native.handle("rm_teos10_alpha_wrt_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_alpha_wrt_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float alphaWrtT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ALPHA_WRT_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_BETA_CONST_T = Native.handle("rm_teos10_beta_const_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_beta_const_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double betaConstT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_BETA_CONST_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_BETA_CONST_T_F32 = Native.handle("rm_teos10_beta_const_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_beta_const_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float betaConstT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_BETA_CONST_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_T = Native.handle("rm_teos10_kappa_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_kappa_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double kappaT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_KAPPA_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_T_F32 = Native.handle("rm_teos10_kappa_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_kappa_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float kappaT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_KAPPA_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_CONST_T = Native.handle("rm_teos10_kappa_const_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_kappa_const_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double kappaConstT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_KAPPA_CONST_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_CONST_T_F32 = Native.handle("rm_teos10_kappa_const_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_kappa_const_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float kappaConstT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_KAPPA_CONST_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SOUND_SPEED_T = Native.handle("rm_teos10_sound_speed_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_sound_speed_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double soundSpeedT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SOUND_SPEED_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SOUND_SPEED_T_F32 = Native.handle("rm_teos10_sound_speed_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sound_speed_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float soundSpeedT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SOUND_SPEED_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GIBBS = Native.handle("rm_teos10_gibbs", "iiidddpp");
    /**
     * Calls the C function {@code rm_teos10_gibbs}.
     *
     * @param ns input value of the C argument of the same name
     * @param nt input value of the C argument of the same name
     * @param np input value of the C argument of the same name
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double gibbs(int ns, int nt, int np, double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_GIBBS.invokeExact(ns, nt, np, sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GIBBS_F32 = Native.handle("rm_teos10_gibbs_f32", "iiifffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_gibbs_f32}.
     *
     * @param ns input value of the C argument of the same name
     * @param nt input value of the C argument of the same name
     * @param np input value of the C argument of the same name
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float gibbs(int ns, int nt, int np, float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_GIBBS_F32.invokeExact(ns, nt, np, sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_POT_ENTHALPY_FROM_PT = Native.handle("rm_teos10_pot_enthalpy_from_pt", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pot_enthalpy_from_pt}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double potEnthalpyFromPt(double sa, double pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_POT_ENTHALPY_FROM_PT.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_POT_ENTHALPY_FROM_PT_F32 = Native.handle("rm_teos10_pot_enthalpy_from_pt_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pot_enthalpy_from_pt_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float potEnthalpyFromPt(float sa, float pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_POT_ENTHALPY_FROM_PT_F32.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_PT = Native.handle("rm_teos10_ct_from_pt", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_from_pt}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ctFromPt(double sa, double pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FROM_PT.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_PT_F32 = Native.handle("rm_teos10_ct_from_pt_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_from_pt_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ctFromPt(float sa, float pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_FROM_PT_F32.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_CT = Native.handle("rm_teos10_pt_from_ct", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pt_from_ct}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ptFromCt(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT_FROM_CT.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_CT_F32 = Native.handle("rm_teos10_pt_from_ct_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt_from_ct_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ptFromCt(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PT_FROM_CT_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_T = Native.handle("rm_teos10_ct_from_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_from_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ctFromT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FROM_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_T_F32 = Native.handle("rm_teos10_ct_from_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_from_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ctFromT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_FROM_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FROM_CT = Native.handle("rm_teos10_t_from_ct", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_t_from_ct}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double tFromCt(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_T_FROM_CT.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FROM_CT_F32 = Native.handle("rm_teos10_t_from_ct_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_t_from_ct_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float tFromCt(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_T_FROM_CT_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_RHO = Native.handle("rm_teos10_rho", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_rho}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double rho(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_RHO.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_RHO_F32 = Native.handle("rm_teos10_rho_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_rho_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float rho(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_RHO_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL = Native.handle("rm_teos10_specvol", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_specvol}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double specvol(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SPECVOL.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_F32 = Native.handle("rm_teos10_specvol_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_specvol_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float specvol(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SPECVOL_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA = Native.handle("rm_teos10_alpha", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_alpha}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double alpha(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ALPHA.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_F32 = Native.handle("rm_teos10_alpha_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_alpha_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float alpha(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ALPHA_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_BETA = Native.handle("rm_teos10_beta", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_beta}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double beta(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_BETA.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_BETA_F32 = Native.handle("rm_teos10_beta_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_beta_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float beta(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_BETA_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SOUND_SPEED = Native.handle("rm_teos10_sound_speed", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_sound_speed}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double soundSpeed(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SOUND_SPEED.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SOUND_SPEED_F32 = Native.handle("rm_teos10_sound_speed_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sound_speed_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float soundSpeed(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SOUND_SPEED_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA0 = Native.handle("rm_teos10_sigma0", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sigma0}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double sigma0(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SIGMA0.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA0_F32 = Native.handle("rm_teos10_sigma0_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sigma0_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float sigma0(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SIGMA0_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_T = Native.handle("rm_teos10_entropy_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_entropy_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double entropyT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTROPY_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_T_F32 = Native.handle("rm_teos10_entropy_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_entropy_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float entropyT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTROPY_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTHALPY_T = Native.handle("rm_teos10_enthalpy_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_enthalpy_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double enthalpyT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTHALPY_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTHALPY_T_F32 = Native.handle("rm_teos10_enthalpy_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_enthalpy_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float enthalpyT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTHALPY_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_INTERNAL_ENERGY_T = Native.handle("rm_teos10_internal_energy_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_internal_energy_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double internalEnergyT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_INTERNAL_ENERGY_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_INTERNAL_ENERGY_T_F32 = Native.handle("rm_teos10_internal_energy_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_internal_energy_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float internalEnergyT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_INTERNAL_ENERGY_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CP_T = Native.handle("rm_teos10_cp_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_cp_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double cpT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CP_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CP_T_F32 = Native.handle("rm_teos10_cp_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_cp_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float cpT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CP_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CHEM_POTENTIAL_WATER_T = Native.handle("rm_teos10_chem_potential_water_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_chem_potential_water_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double chemPotentialWaterT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CHEM_POTENTIAL_WATER_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CHEM_POTENTIAL_WATER_T_F32 = Native.handle("rm_teos10_chem_potential_water_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_chem_potential_water_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float chemPotentialWaterT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CHEM_POTENTIAL_WATER_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CHEM_POTENTIAL_RELATIVE_T = Native.handle("rm_teos10_chem_potential_relative_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_chem_potential_relative_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double chemPotentialRelativeT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CHEM_POTENTIAL_RELATIVE_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CHEM_POTENTIAL_RELATIVE_T_F32 = Native.handle("rm_teos10_chem_potential_relative_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_chem_potential_relative_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float chemPotentialRelativeT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CHEM_POTENTIAL_RELATIVE_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_DILUTION_COEFFICIENT_T = Native.handle("rm_teos10_dilution_coefficient_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_dilution_coefficient_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double dilutionCoefficientT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_DILUTION_COEFFICIENT_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_DILUTION_COEFFICIENT_T_F32 = Native.handle("rm_teos10_dilution_coefficient_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_dilution_coefficient_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float dilutionCoefficientT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_DILUTION_COEFFICIENT_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING = Native.handle("rm_teos10_t_freezing", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_t_freezing}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double tFreezing(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_T_FREEZING.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_F32 = Native.handle("rm_teos10_t_freezing_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_t_freezing_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float tFreezing(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_T_FREEZING_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FREEZING = Native.handle("rm_teos10_ct_freezing", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_freezing}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ctFreezing(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FREEZING.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FREEZING_F32 = Native.handle("rm_teos10_ct_freezing_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_freezing_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ctFreezing(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_FREEZING_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_RHO_ICE = Native.handle("rm_teos10_rho_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_rho_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double rhoIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_RHO_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_RHO_ICE_F32 = Native.handle("rm_teos10_rho_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_rho_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float rhoIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_RHO_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_N_SQUARED = Native.handle("rm_teos10_n_squared", "dddddddpp");
    /**
     * Calls the C function {@code rm_teos10_n_squared}.
     *
     * @param sa1 input value of the C argument of the same name
     * @param ct1 input value of the C argument of the same name
     * @param p1 input value of the C argument of the same name
     * @param sa2 input value of the C argument of the same name
     * @param ct2 input value of the C argument of the same name
     * @param p2 input value of the C argument of the same name
     * @param grav input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double nSquared(double sa1, double ct1, double p1, double sa2, double ct2, double p2, double grav) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_N_SQUARED.invokeExact(sa1, ct1, p1, sa2, ct2, p2, grav, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_N_SQUARED_F32 = Native.handle("rm_teos10_n_squared_f32", "fffffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_n_squared_f32}.
     *
     * @param sa1 input value of the C argument of the same name
     * @param ct1 input value of the C argument of the same name
     * @param p1 input value of the C argument of the same name
     * @param sa2 input value of the C argument of the same name
     * @param ct2 input value of the C argument of the same name
     * @param p2 input value of the C argument of the same name
     * @param grav input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float nSquared(float sa1, float ct1, float p1, float sa2, float ct2, float p2, float grav) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_N_SQUARED_F32.invokeExact(sa1, ct1, p1, sa2, ct2, p2, grav, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GIBBS_ICE = Native.handle("rm_teos10_gibbs_ice", "iiddpp");
    /**
     * Calls the C function {@code rm_teos10_gibbs_ice}.
     *
     * @param nt input value of the C argument of the same name
     * @param np input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double gibbsIce(int nt, int np, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_GIBBS_ICE.invokeExact(nt, np, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GIBBS_ICE_F32 = Native.handle("rm_teos10_gibbs_ice_f32", "iiffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_gibbs_ice_f32}.
     *
     * @param nt input value of the C argument of the same name
     * @param np input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float gibbsIce(int nt, int np, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_GIBBS_ICE_F32.invokeExact(nt, np, t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_N_SQUARED_PROFILE = Native.handle("rm_teos10_n_squared_profile", "pppndppp");
    /**
     * Calls the C function {@code rm_teos10_n_squared_profile}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param grav input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    public static Profile nSquaredProfile(double[] sa, double[] ct, double[] p, double grav) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = Math.max(len - 1L, 0L);
            MemorySegment o_n2 = arena.allocate(Math.max(m, 1L) * 8L, 8);
            MemorySegment o_p_mid = arena.allocate(Math.max(m, 1L) * 8L, 8);
            int code = (int) H_N_SQUARED_PROFILE.invokeExact(s_sa, s_ct, s_p, (long) len, grav, o_n2, o_p_mid, det);
            Native.check(code, det);
            double[] r_n2 = o_n2.asSlice(0L, m * 8L).toArray(ValueLayout.JAVA_DOUBLE);
            double[] r_p_mid = o_p_mid.asSlice(0L, m * 8L).toArray(ValueLayout.JAVA_DOUBLE);
            return new Profile(r_n2, r_p_mid);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_N_SQUARED_PROFILE_F32 = Native.handle("rm_teos10_n_squared_profile_f32", "pppnfppp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_n_squared_profile_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param grav input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    public static ProfileF32 nSquaredProfile(float[] sa, float[] ct, float[] p, float grav) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_FLOAT, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_FLOAT, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_FLOAT, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = Math.max(len - 1L, 0L);
            MemorySegment o_n2 = arena.allocate(Math.max(m, 1L) * 4L, 8);
            MemorySegment o_p_mid = arena.allocate(Math.max(m, 1L) * 4L, 8);
            int code = (int) H_N_SQUARED_PROFILE_F32.invokeExact(s_sa, s_ct, s_p, (long) len, grav, o_n2, o_p_mid, det);
            Native.check(code, det);
            float[] r_n2 = o_n2.asSlice(0L, m * 4L).toArray(ValueLayout.JAVA_FLOAT);
            float[] r_p_mid = o_p_mid.asSlice(0L, m * 4L).toArray(ValueLayout.JAVA_FLOAT);
            return new ProfileF32(r_n2, r_p_mid);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CORIOLIS = Native.handle("rm_teos10_coriolis", "dpp");
    /**
     * Calls the C function {@code rm_teos10_coriolis}.
     *
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double coriolis(double lat) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CORIOLIS.invokeExact(lat, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CORIOLIS_F32 = Native.handle("rm_teos10_coriolis_f32", "fpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_coriolis_f32}.
     *
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float coriolis(float lat) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CORIOLIS_F32.invokeExact(lat, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GEOSTROPHIC_VELOCITY = Native.handle("rm_teos10_geostrophic_velocity", "ddddpp");
    /**
     * Calls the C function {@code rm_teos10_geostrophic_velocity}.
     *
     * @param strfA input value of the C argument of the same name
     * @param strfB input value of the C argument of the same name
     * @param distance input value of the C argument of the same name
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double geostrophicVelocity(double strfA, double strfB, double distance, double lat) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_GEOSTROPHIC_VELOCITY.invokeExact(strfA, strfB, distance, lat, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GEOSTROPHIC_VELOCITY_F32 = Native.handle("rm_teos10_geostrophic_velocity_f32", "ffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_geostrophic_velocity_f32}.
     *
     * @param strfA input value of the C argument of the same name
     * @param strfB input value of the C argument of the same name
     * @param distance input value of the C argument of the same name
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float geostrophicVelocity(float strfA, float strfB, float distance, float lat) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_GEOSTROPHIC_VELOCITY_F32.invokeExact(strfA, strfB, distance, lat, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GEO_STRF_DYN_HEIGHT_TRAPZ = Native.handle("rm_teos10_geo_strf_dyn_height_trapz", "pppndpp");
    /**
     * Calls the C function {@code rm_teos10_geo_strf_dyn_height_trapz}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double[] geoStrfDynHeightTrapz(double[] sa, double[] ct, double[] p, double pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = len;
            MemorySegment o_out = arena.allocate(Math.max(m, 1L) * 8L, 8);
            int code = (int) H_GEO_STRF_DYN_HEIGHT_TRAPZ.invokeExact(s_sa, s_ct, s_p, (long) len, pRef, o_out, det);
            Native.check(code, det);
            return o_out.toArray(ValueLayout.JAVA_DOUBLE);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GEO_STRF_DYN_HEIGHT_TRAPZ_F32 = Native.handle("rm_teos10_geo_strf_dyn_height_trapz_f32", "pppnfpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_geo_strf_dyn_height_trapz_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float[] geoStrfDynHeightTrapz(float[] sa, float[] ct, float[] p, float pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_FLOAT, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_FLOAT, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_FLOAT, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = len;
            MemorySegment o_out = arena.allocate(Math.max(m, 1L) * 4L, 8);
            int code = (int) H_GEO_STRF_DYN_HEIGHT_TRAPZ_F32.invokeExact(s_sa, s_ct, s_p, (long) len, pRef, o_out, det);
            Native.check(code, det);
            return o_out.toArray(ValueLayout.JAVA_FLOAT);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GEO_STRF_MONTGOMERY_TRAPZ = Native.handle("rm_teos10_geo_strf_montgomery_trapz", "pppndpp");
    /**
     * Calls the C function {@code rm_teos10_geo_strf_montgomery_trapz}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double[] geoStrfMontgomeryTrapz(double[] sa, double[] ct, double[] p, double pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = len;
            MemorySegment o_out = arena.allocate(Math.max(m, 1L) * 8L, 8);
            int code = (int) H_GEO_STRF_MONTGOMERY_TRAPZ.invokeExact(s_sa, s_ct, s_p, (long) len, pRef, o_out, det);
            Native.check(code, det);
            return o_out.toArray(ValueLayout.JAVA_DOUBLE);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GEO_STRF_MONTGOMERY_TRAPZ_F32 = Native.handle("rm_teos10_geo_strf_montgomery_trapz_f32", "pppnfpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_geo_strf_montgomery_trapz_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float[] geoStrfMontgomeryTrapz(float[] sa, float[] ct, float[] p, float pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_FLOAT, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_FLOAT, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_FLOAT, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = len;
            MemorySegment o_out = arena.allocate(Math.max(m, 1L) * 4L, 8);
            int code = (int) H_GEO_STRF_MONTGOMERY_TRAPZ_F32.invokeExact(s_sa, s_ct, s_p, (long) len, pRef, o_out, det);
            Native.check(code, det);
            return o_out.toArray(ValueLayout.JAVA_FLOAT);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_FROM_PT = Native.handle("rm_teos10_entropy_from_pt", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_entropy_from_pt}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double entropyFromPt(double sa, double pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTROPY_FROM_PT.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_FROM_PT_F32 = Native.handle("rm_teos10_entropy_from_pt_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_entropy_from_pt_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float entropyFromPt(float sa, float pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTROPY_FROM_PT_F32.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_ENTROPY = Native.handle("rm_teos10_pt_from_entropy", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pt_from_entropy}.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ptFromEntropy(double sa, double entropy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT_FROM_ENTROPY.invokeExact(sa, entropy, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_ENTROPY_F32 = Native.handle("rm_teos10_pt_from_entropy_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt_from_entropy_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ptFromEntropy(float sa, float entropy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PT_FROM_ENTROPY_F32.invokeExact(sa, entropy, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_FROM_CT = Native.handle("rm_teos10_entropy_from_ct", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_entropy_from_ct}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double entropyFromCt(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTROPY_FROM_CT.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_FROM_CT_F32 = Native.handle("rm_teos10_entropy_from_ct_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_entropy_from_ct_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float entropyFromCt(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTROPY_FROM_CT_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_ENTROPY = Native.handle("rm_teos10_ct_from_entropy", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_from_entropy}.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ctFromEntropy(double sa, double entropy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FROM_ENTROPY.invokeExact(sa, entropy, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_ENTROPY_F32 = Native.handle("rm_teos10_ct_from_entropy_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_from_entropy_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ctFromEntropy(float sa, float entropy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_FROM_ENTROPY_F32.invokeExact(sa, entropy, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FIRST_DERIVATIVES = Native.handle("rm_teos10_ct_first_derivatives", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_first_derivatives}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Pair ctFirstDerivatives(double sa, double pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(16L, 8);
            int code = (int) H_CT_FIRST_DERIVATIVES.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return new Pair(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FIRST_DERIVATIVES_F32 = Native.handle("rm_teos10_ct_first_derivatives_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_first_derivatives_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static PairF32 ctFirstDerivatives(float sa, float pt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FIRST_DERIVATIVES_F32.invokeExact(sa, pt, o_out, det);
            Native.check(code, det);
            return new PairF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FIRST_DERIVATIVES_WRT_T = Native.handle("rm_teos10_ct_first_derivatives_wrt_t", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_first_derivatives_wrt_t}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Triple ctFirstDerivativesWrtT(double sa, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(24L, 8);
            int code = (int) H_CT_FIRST_DERIVATIVES_WRT_T.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return new Triple(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FIRST_DERIVATIVES_WRT_T_F32 = Native.handle("rm_teos10_ct_first_derivatives_wrt_t_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_first_derivatives_wrt_t_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static TripleF32 ctFirstDerivativesWrtT(float sa, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(12L, 8);
            int code = (int) H_CT_FIRST_DERIVATIVES_WRT_T_F32.invokeExact(sa, t, p, o_out, det);
            Native.check(code, det);
            return new TripleF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FIRST_DERIVATIVES = Native.handle("rm_teos10_pt_first_derivatives", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pt_first_derivatives}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Pair ptFirstDerivatives(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(16L, 8);
            int code = (int) H_PT_FIRST_DERIVATIVES.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return new Pair(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FIRST_DERIVATIVES_F32 = Native.handle("rm_teos10_pt_first_derivatives_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt_first_derivatives_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static PairF32 ptFirstDerivatives(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT_FIRST_DERIVATIVES_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return new PairF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_ENTHALPY = Native.handle("rm_teos10_ct_from_enthalpy", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_from_enthalpy}.
     *
     * @param sa input value of the C argument of the same name
     * @param h input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ctFromEnthalpy(double sa, double h, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FROM_ENTHALPY.invokeExact(sa, h, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FROM_ENTHALPY_F32 = Native.handle("rm_teos10_ct_from_enthalpy_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_from_enthalpy_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param h input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ctFromEnthalpy(float sa, float h, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_FROM_ENTHALPY_F32.invokeExact(sa, h, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA1 = Native.handle("rm_teos10_sigma1", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sigma1}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double sigma1(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SIGMA1.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA1_F32 = Native.handle("rm_teos10_sigma1_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sigma1_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float sigma1(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SIGMA1_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA2 = Native.handle("rm_teos10_sigma2", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sigma2}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double sigma2(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SIGMA2.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA2_F32 = Native.handle("rm_teos10_sigma2_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sigma2_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float sigma2(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SIGMA2_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA3 = Native.handle("rm_teos10_sigma3", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sigma3}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double sigma3(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SIGMA3.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA3_F32 = Native.handle("rm_teos10_sigma3_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sigma3_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float sigma3(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SIGMA3_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA4 = Native.handle("rm_teos10_sigma4", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sigma4}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double sigma4(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SIGMA4.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SIGMA4_F32 = Native.handle("rm_teos10_sigma4_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sigma4_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float sigma4(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SIGMA4_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTHALPY = Native.handle("rm_teos10_enthalpy", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_enthalpy}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double enthalpy(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTHALPY.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTHALPY_F32 = Native.handle("rm_teos10_enthalpy_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_enthalpy_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float enthalpy(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTHALPY_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_INTERNAL_ENERGY = Native.handle("rm_teos10_internal_energy", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_internal_energy}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double internalEnergy(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_INTERNAL_ENERGY.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_INTERNAL_ENERGY_F32 = Native.handle("rm_teos10_internal_energy_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_internal_energy_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float internalEnergy(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_INTERNAL_ENERGY_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA = Native.handle("rm_teos10_kappa", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_kappa}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double kappa(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_KAPPA.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_F32 = Native.handle("rm_teos10_kappa_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_kappa_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float kappa(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_KAPPA_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_ON_BETA = Native.handle("rm_teos10_alpha_on_beta", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_alpha_on_beta}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double alphaOnBeta(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ALPHA_ON_BETA.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_ON_BETA_F32 = Native.handle("rm_teos10_alpha_on_beta_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_alpha_on_beta_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float alphaOnBeta(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ALPHA_ON_BETA_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_ANOM_STANDARD = Native.handle("rm_teos10_specvol_anom_standard", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_specvol_anom_standard}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double specvolAnomStandard(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SPECVOL_ANOM_STANDARD.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_ANOM_STANDARD_F32 = Native.handle("rm_teos10_specvol_anom_standard_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_specvol_anom_standard_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float specvolAnomStandard(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SPECVOL_ANOM_STANDARD_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_DYNAMIC_ENTHALPY = Native.handle("rm_teos10_dynamic_enthalpy", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_dynamic_enthalpy}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double dynamicEnthalpy(double sa, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_DYNAMIC_ENTHALPY.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_DYNAMIC_ENTHALPY_F32 = Native.handle("rm_teos10_dynamic_enthalpy_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_dynamic_enthalpy_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float dynamicEnthalpy(float sa, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_DYNAMIC_ENTHALPY_F32.invokeExact(sa, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FROM_RHO = Native.handle("rm_teos10_sa_from_rho", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_sa_from_rho}.
     *
     * @param rho input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double saFromRho(double rho, double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SA_FROM_RHO.invokeExact(rho, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FROM_RHO_F32 = Native.handle("rm_teos10_sa_from_rho_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sa_from_rho_f32}.
     *
     * @param rho input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float saFromRho(float rho, float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SA_FROM_RHO_F32.invokeExact(rho, ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_MAXDENSITY = Native.handle("rm_teos10_ct_maxdensity", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_maxdensity}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ctMaxdensity(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_MAXDENSITY.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_MAXDENSITY_F32 = Native.handle("rm_teos10_ct_maxdensity_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_maxdensity_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ctMaxdensity(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CT_MAXDENSITY_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_DSA = Native.handle("rm_teos10_t_freezing_dsa", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_t_freezing_dsa}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double tFreezingDsa(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_T_FREEZING_DSA.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_DSA_F32 = Native.handle("rm_teos10_t_freezing_dsa_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_t_freezing_dsa_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float tFreezingDsa(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_T_FREEZING_DSA_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_DP = Native.handle("rm_teos10_t_freezing_dp", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_t_freezing_dp}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double tFreezingDp(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_T_FREEZING_DP.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FREEZING_DP_F32 = Native.handle("rm_teos10_t_freezing_dp_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_t_freezing_dp_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float tFreezingDp(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_T_FREEZING_DP_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_LATENTHEAT_MELTING = Native.handle("rm_teos10_latentheat_melting", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_latentheat_melting}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double latentheatMelting(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_LATENTHEAT_MELTING.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_LATENTHEAT_MELTING_F32 = Native.handle("rm_teos10_latentheat_melting_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_latentheat_melting_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float latentheatMelting(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_LATENTHEAT_MELTING_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FREEZING_FROM_T = Native.handle("rm_teos10_sa_freezing_from_t", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sa_freezing_from_t}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double saFreezingFromT(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SA_FREEZING_FROM_T.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FREEZING_FROM_T_F32 = Native.handle("rm_teos10_sa_freezing_from_t_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sa_freezing_from_t_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float saFreezingFromT(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SA_FREEZING_FROM_T_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_MELTING_ICE_SA_CT_RATIO = Native.handle("rm_teos10_melting_ice_sa_ct_ratio", "ddddpp");
    /**
     * Calls the C function {@code rm_teos10_melting_ice_sa_ct_ratio}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double meltingIceSaCtRatio(double sa, double ct, double p, double tIh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_MELTING_ICE_SA_CT_RATIO.invokeExact(sa, ct, p, tIh, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_MELTING_ICE_SA_CT_RATIO_F32 = Native.handle("rm_teos10_melting_ice_sa_ct_ratio_f32", "ffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_melting_ice_sa_ct_ratio_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float meltingIceSaCtRatio(float sa, float ct, float p, float tIh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_MELTING_ICE_SA_CT_RATIO_F32.invokeExact(sa, ct, p, tIh, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO = Native.handle("rm_teos10_melting_ice_equilibrium_sa_ct_ratio", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_melting_ice_equilibrium_sa_ct_ratio}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double meltingIceEquilibriumSaCtRatio(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO_F32 = Native.handle("rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float meltingIceEquilibriumSaCtRatio(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_MELTING_ICE_INTO_SEAWATER = Native.handle("rm_teos10_melting_ice_into_seawater", "dddddpp");
    /**
     * Calls the C function {@code rm_teos10_melting_ice_into_seawater}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Pair meltingIceIntoSeawater(double sa, double ct, double p, double wIh, double tIh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(16L, 8);
            int code = (int) H_MELTING_ICE_INTO_SEAWATER.invokeExact(sa, ct, p, wIh, tIh, o_out, det);
            Native.check(code, det);
            return new Pair(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_MELTING_ICE_INTO_SEAWATER_F32 = Native.handle("rm_teos10_melting_ice_into_seawater_f32", "fffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_melting_ice_into_seawater_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static PairF32 meltingIceIntoSeawater(float sa, float ct, float p, float wIh, float tIh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_MELTING_ICE_INTO_SEAWATER_F32.invokeExact(sa, ct, p, wIh, tIh, o_out, det);
            Native.check(code, det);
            return new PairF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FREEZING_FIRST_DERIVATIVES = Native.handle("rm_teos10_ct_freezing_first_derivatives", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_ct_freezing_first_derivatives}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Pair ctFreezingFirstDerivatives(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(16L, 8);
            int code = (int) H_CT_FREEZING_FIRST_DERIVATIVES.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return new Pair(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CT_FREEZING_FIRST_DERIVATIVES_F32 = Native.handle("rm_teos10_ct_freezing_first_derivatives_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_ct_freezing_first_derivatives_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static PairF32 ctFreezingFirstDerivatives(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CT_FREEZING_FIRST_DERIVATIVES_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return new PairF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FREEZING_FROM_CT = Native.handle("rm_teos10_sa_freezing_from_ct", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sa_freezing_from_ct}.
     *
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double saFreezingFromCt(double ct, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SA_FREEZING_FROM_CT.invokeExact(ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SA_FREEZING_FROM_CT_F32 = Native.handle("rm_teos10_sa_freezing_from_ct_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sa_freezing_from_ct_f32}.
     *
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float saFreezingFromCt(float ct, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SA_FREEZING_FROM_CT_F32.invokeExact(ct, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_FRAZIL_RATIOS_ADIABATIC = Native.handle("rm_teos10_frazil_ratios_adiabatic", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_frazil_ratios_adiabatic}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Triple frazilRatiosAdiabatic(double sa, double p, double wIh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(24L, 8);
            int code = (int) H_FRAZIL_RATIOS_ADIABATIC.invokeExact(sa, p, wIh, o_out, det);
            Native.check(code, det);
            return new Triple(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_FRAZIL_RATIOS_ADIABATIC_F32 = Native.handle("rm_teos10_frazil_ratios_adiabatic_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_frazil_ratios_adiabatic_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static TripleF32 frazilRatiosAdiabatic(float sa, float p, float wIh) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(12L, 8);
            int code = (int) H_FRAZIL_RATIOS_ADIABATIC_F32.invokeExact(sa, p, wIh, o_out, det);
            Native.check(code, det);
            return new TripleF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_FRAZIL_PROPERTIES = Native.handle("rm_teos10_frazil_properties", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_frazil_properties}.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Triple frazilProperties(double saBulk, double hBulk, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(24L, 8);
            int code = (int) H_FRAZIL_PROPERTIES.invokeExact(saBulk, hBulk, p, o_out, det);
            Native.check(code, det);
            return new Triple(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_FRAZIL_PROPERTIES_F32 = Native.handle("rm_teos10_frazil_properties_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_frazil_properties_f32}.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static TripleF32 frazilProperties(float saBulk, float hBulk, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(12L, 8);
            int code = (int) H_FRAZIL_PROPERTIES_F32.invokeExact(saBulk, hBulk, p, o_out, det);
            Native.check(code, det);
            return new TripleF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_FRAZIL_PROPERTIES_POTENTIAL = Native.handle("rm_teos10_frazil_properties_potential", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_frazil_properties_potential}.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hPotBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static Triple frazilPropertiesPotential(double saBulk, double hPotBulk, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(24L, 8);
            int code = (int) H_FRAZIL_PROPERTIES_POTENTIAL.invokeExact(saBulk, hPotBulk, p, o_out, det);
            Native.check(code, det);
            return new Triple(o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_FRAZIL_PROPERTIES_POTENTIAL_F32 = Native.handle("rm_teos10_frazil_properties_potential_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_frazil_properties_potential_f32}.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hPotBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static TripleF32 frazilPropertiesPotential(float saBulk, float hPotBulk, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(12L, 8);
            int code = (int) H_FRAZIL_PROPERTIES_POTENTIAL_F32.invokeExact(saBulk, hPotBulk, p, o_out, det);
            Native.check(code, det);
            return new TripleF32(o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 2));
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PRESSURE_FREEZING_CT = Native.handle("rm_teos10_pressure_freezing_ct", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pressure_freezing_ct}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double pressureFreezingCt(double sa, double ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PRESSURE_FREEZING_CT.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PRESSURE_FREEZING_CT_F32 = Native.handle("rm_teos10_pressure_freezing_ct_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pressure_freezing_ct_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float pressureFreezingCt(float sa, float ct) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PRESSURE_FREEZING_CT_F32.invokeExact(sa, ct, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_POT_ENTHALPY_ICE_FREEZING = Native.handle("rm_teos10_pot_enthalpy_ice_freezing", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pot_enthalpy_ice_freezing}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double potEnthalpyIceFreezing(double sa, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_POT_ENTHALPY_ICE_FREEZING.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_POT_ENTHALPY_ICE_FREEZING_F32 = Native.handle("rm_teos10_pot_enthalpy_ice_freezing_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pot_enthalpy_ice_freezing_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float potEnthalpyIceFreezing(float sa, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_POT_ENTHALPY_ICE_FREEZING_F32.invokeExact(sa, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_TURNER_ANGLE = Native.handle("rm_teos10_turner_angle", "ddddddpp");
    /**
     * Calls the C function {@code rm_teos10_turner_angle}.
     *
     * @param sa1 input value of the C argument of the same name
     * @param ct1 input value of the C argument of the same name
     * @param p1 input value of the C argument of the same name
     * @param sa2 input value of the C argument of the same name
     * @param ct2 input value of the C argument of the same name
     * @param p2 input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double turnerAngle(double sa1, double ct1, double p1, double sa2, double ct2, double p2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_TURNER_ANGLE.invokeExact(sa1, ct1, p1, sa2, ct2, p2, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_TURNER_ANGLE_F32 = Native.handle("rm_teos10_turner_angle_f32", "ffffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_turner_angle_f32}.
     *
     * @param sa1 input value of the C argument of the same name
     * @param ct1 input value of the C argument of the same name
     * @param p1 input value of the C argument of the same name
     * @param sa2 input value of the C argument of the same name
     * @param ct2 input value of the C argument of the same name
     * @param p2 input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float turnerAngle(float sa1, float ct1, float p1, float sa2, float ct2, float p2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_TURNER_ANGLE_F32.invokeExact(sa1, ct1, p1, sa2, ct2, p2, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_STABILITY_RATIO = Native.handle("rm_teos10_stability_ratio", "ddddddpp");
    /**
     * Calls the C function {@code rm_teos10_stability_ratio}.
     *
     * @param sa1 input value of the C argument of the same name
     * @param ct1 input value of the C argument of the same name
     * @param p1 input value of the C argument of the same name
     * @param sa2 input value of the C argument of the same name
     * @param ct2 input value of the C argument of the same name
     * @param p2 input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double stabilityRatio(double sa1, double ct1, double p1, double sa2, double ct2, double p2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_STABILITY_RATIO.invokeExact(sa1, ct1, p1, sa2, ct2, p2, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_STABILITY_RATIO_F32 = Native.handle("rm_teos10_stability_ratio_f32", "ffffffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_stability_ratio_f32}.
     *
     * @param sa1 input value of the C argument of the same name
     * @param ct1 input value of the C argument of the same name
     * @param p1 input value of the C argument of the same name
     * @param sa2 input value of the C argument of the same name
     * @param ct2 input value of the C argument of the same name
     * @param p2 input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float stabilityRatio(float sa1, float ct1, float p1, float sa2, float ct2, float p2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_STABILITY_RATIO_F32.invokeExact(sa1, ct1, p1, sa2, ct2, p2, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_TURNER_PROFILE = Native.handle("rm_teos10_turner_profile", "pppnpppp");
    /**
     * Calls the C function {@code rm_teos10_turner_profile}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    public static TurnerProfile turnerProfile(double[] sa, double[] ct, double[] p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = Math.max(len - 1L, 0L);
            MemorySegment o_tu = arena.allocate(Math.max(m, 1L) * 8L, 8);
            MemorySegment o_rsubrho = arena.allocate(Math.max(m, 1L) * 8L, 8);
            MemorySegment o_p_mid = arena.allocate(Math.max(m, 1L) * 8L, 8);
            int code = (int) H_TURNER_PROFILE.invokeExact(s_sa, s_ct, s_p, (long) len, o_tu, o_rsubrho, o_p_mid, det);
            Native.check(code, det);
            double[] r_tu = o_tu.asSlice(0L, m * 8L).toArray(ValueLayout.JAVA_DOUBLE);
            double[] r_rsubrho = o_rsubrho.asSlice(0L, m * 8L).toArray(ValueLayout.JAVA_DOUBLE);
            double[] r_p_mid = o_p_mid.asSlice(0L, m * 8L).toArray(ValueLayout.JAVA_DOUBLE);
            return new TurnerProfile(r_tu, r_rsubrho, r_p_mid);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_TURNER_PROFILE_F32 = Native.handle("rm_teos10_turner_profile_f32", "pppnpppp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_turner_profile_f32}.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    public static TurnerProfileF32 turnerProfile(float[] sa, float[] ct, float[] p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment s_sa = arena.allocateFrom(ValueLayout.JAVA_FLOAT, sa);
            MemorySegment s_ct = arena.allocateFrom(ValueLayout.JAVA_FLOAT, ct);
            MemorySegment s_p = arena.allocateFrom(ValueLayout.JAVA_FLOAT, p);
            Native.sameLength("sa", sa, ct, p);
            int len = sa.length;
            long m = Math.max(len - 1L, 0L);
            MemorySegment o_tu = arena.allocate(Math.max(m, 1L) * 4L, 8);
            MemorySegment o_rsubrho = arena.allocate(Math.max(m, 1L) * 4L, 8);
            MemorySegment o_p_mid = arena.allocate(Math.max(m, 1L) * 4L, 8);
            int code = (int) H_TURNER_PROFILE_F32.invokeExact(s_sa, s_ct, s_p, (long) len, o_tu, o_rsubrho, o_p_mid, det);
            Native.check(code, det);
            float[] r_tu = o_tu.asSlice(0L, m * 4L).toArray(ValueLayout.JAVA_FLOAT);
            float[] r_rsubrho = o_rsubrho.asSlice(0L, m * 4L).toArray(ValueLayout.JAVA_FLOAT);
            float[] r_p_mid = o_p_mid.asSlice(0L, m * 4L).toArray(ValueLayout.JAVA_FLOAT);
            return new TurnerProfileF32(r_tu, r_rsubrho, r_p_mid);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GRAV = Native.handle("rm_teos10_grav", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_grav}.
     *
     * @param lat input value of the C argument of the same name
     * @param z input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double grav(double lat, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_GRAV.invokeExact(lat, z, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_GRAV_F32 = Native.handle("rm_teos10_grav_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_grav_f32}.
     *
     * @param lat input value of the C argument of the same name
     * @param z input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float grav(float lat, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_GRAV_F32.invokeExact(lat, z, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_ICE = Native.handle("rm_teos10_entropy_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_entropy_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double entropyIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTROPY_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTROPY_ICE_F32 = Native.handle("rm_teos10_entropy_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_entropy_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float entropyIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTROPY_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTHALPY_ICE = Native.handle("rm_teos10_enthalpy_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_enthalpy_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double enthalpyIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ENTHALPY_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ENTHALPY_ICE_F32 = Native.handle("rm_teos10_enthalpy_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_enthalpy_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float enthalpyIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ENTHALPY_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_INTERNAL_ENERGY_ICE = Native.handle("rm_teos10_internal_energy_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_internal_energy_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double internalEnergyIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_INTERNAL_ENERGY_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_INTERNAL_ENERGY_ICE_F32 = Native.handle("rm_teos10_internal_energy_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_internal_energy_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float internalEnergyIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_INTERNAL_ENERGY_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CP_ICE = Native.handle("rm_teos10_cp_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_cp_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double cpIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CP_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CP_ICE_F32 = Native.handle("rm_teos10_cp_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_cp_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float cpIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CP_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_ICE = Native.handle("rm_teos10_specvol_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_specvol_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double specvolIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SPECVOL_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SPECVOL_ICE_F32 = Native.handle("rm_teos10_specvol_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_specvol_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float specvolIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SPECVOL_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_WRT_T_ICE = Native.handle("rm_teos10_alpha_wrt_t_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_alpha_wrt_t_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double alphaWrtTIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ALPHA_WRT_T_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ALPHA_WRT_T_ICE_F32 = Native.handle("rm_teos10_alpha_wrt_t_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_alpha_wrt_t_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float alphaWrtTIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ALPHA_WRT_T_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_T_ICE = Native.handle("rm_teos10_kappa_t_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_kappa_t_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double kappaTIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_KAPPA_T_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_T_ICE_F32 = Native.handle("rm_teos10_kappa_t_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_kappa_t_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float kappaTIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_KAPPA_T_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT0_FROM_T_ICE = Native.handle("rm_teos10_pt0_from_t_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pt0_from_t_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double pt0FromTIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT0_FROM_T_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT0_FROM_T_ICE_F32 = Native.handle("rm_teos10_pt0_from_t_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt0_from_t_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float pt0FromTIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PT0_FROM_T_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_ICE = Native.handle("rm_teos10_kappa_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_kappa_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double kappaIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_KAPPA_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_KAPPA_ICE_F32 = Native.handle("rm_teos10_kappa_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_kappa_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float kappaIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_KAPPA_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SOUND_SPEED_ICE = Native.handle("rm_teos10_sound_speed_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_sound_speed_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double soundSpeedIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_SOUND_SPEED_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_SOUND_SPEED_ICE_F32 = Native.handle("rm_teos10_sound_speed_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_sound_speed_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float soundSpeedIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_SOUND_SPEED_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ADIABATIC_LAPSE_RATE_ICE = Native.handle("rm_teos10_adiabatic_lapse_rate_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_adiabatic_lapse_rate_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double adiabaticLapseRateIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_ADIABATIC_LAPSE_RATE_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_ADIABATIC_LAPSE_RATE_ICE_F32 = Native.handle("rm_teos10_adiabatic_lapse_rate_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_adiabatic_lapse_rate_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float adiabaticLapseRateIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_ADIABATIC_LAPSE_RATE_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PRESSURE_COEFFICIENT_ICE = Native.handle("rm_teos10_pressure_coefficient_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_pressure_coefficient_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double pressureCoefficientIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PRESSURE_COEFFICIENT_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PRESSURE_COEFFICIENT_ICE_F32 = Native.handle("rm_teos10_pressure_coefficient_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pressure_coefficient_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float pressureCoefficientIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PRESSURE_COEFFICIENT_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_HELMHOLTZ_ENERGY_ICE = Native.handle("rm_teos10_helmholtz_energy_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_helmholtz_energy_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double helmholtzEnergyIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_HELMHOLTZ_ENERGY_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_HELMHOLTZ_ENERGY_ICE_F32 = Native.handle("rm_teos10_helmholtz_energy_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_helmholtz_energy_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float helmholtzEnergyIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_HELMHOLTZ_ENERGY_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CHEM_POTENTIAL_WATER_ICE = Native.handle("rm_teos10_chem_potential_water_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_chem_potential_water_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double chemPotentialWaterIce(double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_CHEM_POTENTIAL_WATER_ICE.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_CHEM_POTENTIAL_WATER_ICE_F32 = Native.handle("rm_teos10_chem_potential_water_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_chem_potential_water_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float chemPotentialWaterIce(float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_CHEM_POTENTIAL_WATER_ICE_F32.invokeExact(t, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_T_ICE = Native.handle("rm_teos10_pt_from_t_ice", "dddpp");
    /**
     * Calls the C function {@code rm_teos10_pt_from_t_ice}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double ptFromTIce(double t, double p, double pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_PT_FROM_T_ICE.invokeExact(t, p, pRef, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_PT_FROM_T_ICE_F32 = Native.handle("rm_teos10_pt_from_t_ice_f32", "fffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_pt_from_t_ice_f32}.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float ptFromTIce(float t, float p, float pRef) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_PT_FROM_T_ICE_F32.invokeExact(t, p, pRef, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FROM_PT0_ICE = Native.handle("rm_teos10_t_from_pt0_ice", "ddpp");
    /**
     * Calls the C function {@code rm_teos10_t_from_pt0_ice}.
     *
     * @param pt0 input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static double tFromPt0Ice(double pt0, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(8L, 8);
            int code = (int) H_T_FROM_PT0_ICE.invokeExact(pt0, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    private static final MethodHandle H_T_FROM_PT0_ICE_F32 = Native.handle("rm_teos10_t_from_pt0_ice_f32", "ffpp");
    /**
     * f32 form of Calls the C function {@code rm_teos10_t_from_pt0_ice_f32}.
     *
     * @param pt0 input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    public static float tFromPt0Ice(float pt0, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment det = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment o_out = arena.allocate(4L, 8);
            int code = (int) H_T_FROM_PT0_ICE_F32.invokeExact(pt0, p, o_out, det);
            Native.check(code, det);
            return o_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0);
        } catch (Teos10Exception e) {
            throw e;
        } catch (Throwable thrown) {
            throw Native.unexpected(thrown);
        }
    }

    // BEGIN generated by tools/gen_java_measured.py. Do not edit by hand.

    /**
     * Measured form of {@link #adiabaticLapseRateIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result adiabaticLapseRateIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_adiabatic_lapse_rate_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #alpha}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result alpha(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_alpha", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #alphaOnBeta}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result alphaOnBeta(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_alpha_on_beta", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #alphaWrtT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result alphaWrtT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_alpha_wrt_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #alphaWrtTIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result alphaWrtTIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_alpha_wrt_t_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #beta}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result beta(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_beta", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #betaConstT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result betaConstT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_beta_const_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #chemPotentialRelativeT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result chemPotentialRelativeT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_chem_potential_relative_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #chemPotentialWaterIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result chemPotentialWaterIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_chem_potential_water_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #chemPotentialWaterT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result chemPotentialWaterT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_chem_potential_water_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #coriolis}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param lat the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result coriolis(Measured lat) {
        return Propagate.measured("rm_teos10_coriolis", NO_ORDERS, new String[] {"lat"}, 1, lat)[0];
    }

    /**
     * Measured form of {@link #cpIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result cpIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_cp_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #cpT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result cpT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_cp_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #ctFirstDerivatives}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] ctFirstDerivatives(Measured sa, Measured pt) {
        return Propagate.measured("rm_teos10_ct_first_derivatives", NO_ORDERS, new String[] {"sa", "pt"}, 2, sa, pt);
    }

    /**
     * Measured form of {@link #ctFirstDerivativesWrtT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] ctFirstDerivativesWrtT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_ct_first_derivatives_wrt_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 3, sa, t, p);
    }

    /**
     * Measured form of {@link #ctFreezing}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctFreezing(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_ct_freezing", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #ctFreezingAir}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param saturationFraction the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctFreezingAir(Measured sa, Measured p, Measured saturationFraction) {
        return Propagate.measured("rm_teos10_ct_freezing_air", NO_ORDERS, new String[] {"sa", "p", "saturation_fraction"}, 1, sa, p, saturationFraction)[0];
    }

    /**
     * Measured form of {@link #ctFreezingFirstDerivatives}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] ctFreezingFirstDerivatives(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_ct_freezing_first_derivatives", NO_ORDERS, new String[] {"sa", "p"}, 2, sa, p);
    }

    /**
     * Measured form of {@link #ctFromEnthalpy}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param h the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctFromEnthalpy(Measured sa, Measured h, Measured p) {
        return Propagate.measured("rm_teos10_ct_from_enthalpy", NO_ORDERS, new String[] {"sa", "h", "p"}, 1, sa, h, p)[0];
    }

    /**
     * Measured form of {@link #ctFromEntropy}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param entropy the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctFromEntropy(Measured sa, Measured entropy) {
        return Propagate.measured("rm_teos10_ct_from_entropy", NO_ORDERS, new String[] {"sa", "entropy"}, 1, sa, entropy)[0];
    }

    /**
     * Measured form of {@link #ctFromPt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctFromPt(Measured sa, Measured pt) {
        return Propagate.measured("rm_teos10_ct_from_pt", NO_ORDERS, new String[] {"sa", "pt"}, 1, sa, pt)[0];
    }

    /**
     * Measured form of {@link #ctFromT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctFromT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_ct_from_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #ctMaxdensity}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ctMaxdensity(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_ct_maxdensity", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #dilutionCoefficientT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result dilutionCoefficientT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_dilution_coefficient_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #dynamicEnthalpy}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result dynamicEnthalpy(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_dynamic_enthalpy", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #enthalpy}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result enthalpy(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_enthalpy", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #enthalpyIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result enthalpyIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_enthalpy_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #enthalpyT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result enthalpyT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_enthalpy_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #entropyFromCt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result entropyFromCt(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_entropy_from_ct", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #entropyFromPt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result entropyFromPt(Measured sa, Measured pt) {
        return Propagate.measured("rm_teos10_entropy_from_pt", NO_ORDERS, new String[] {"sa", "pt"}, 1, sa, pt)[0];
    }

    /**
     * Measured form of {@link #entropyIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result entropyIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_entropy_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #entropyT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result entropyT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_entropy_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #frazilProperties}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param saBulk the measured input of the C argument of the same name
     * @param hBulk the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] frazilProperties(Measured saBulk, Measured hBulk, Measured p) {
        return Propagate.measured("rm_teos10_frazil_properties", NO_ORDERS, new String[] {"sa_bulk", "h_bulk", "p"}, 3, saBulk, hBulk, p);
    }

    /**
     * Measured form of {@link #frazilPropertiesPotential}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param saBulk the measured input of the C argument of the same name
     * @param hPotBulk the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] frazilPropertiesPotential(Measured saBulk, Measured hPotBulk, Measured p) {
        return Propagate.measured("rm_teos10_frazil_properties_potential", NO_ORDERS, new String[] {"sa_bulk", "h_pot_bulk", "p"}, 3, saBulk, hPotBulk, p);
    }

    /**
     * Measured form of {@link #frazilRatiosAdiabatic}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param wIh the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] frazilRatiosAdiabatic(Measured sa, Measured p, Measured wIh) {
        return Propagate.measured("rm_teos10_frazil_ratios_adiabatic", NO_ORDERS, new String[] {"sa", "p", "w_ih"}, 3, sa, p, wIh);
    }

    /**
     * Measured form of {@link #geostrophicVelocity}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param strfA the measured input of the C argument of the same name
     * @param strfB the measured input of the C argument of the same name
     * @param distance the measured input of the C argument of the same name
     * @param lat the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result geostrophicVelocity(Measured strfA, Measured strfB, Measured distance, Measured lat) {
        return Propagate.measured("rm_teos10_geostrophic_velocity", NO_ORDERS, new String[] {"strf_a", "strf_b", "distance", "lat"}, 1, strfA, strfB, distance, lat)[0];
    }

    /**
     * Measured form of {@link #gibbs}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param ns derivative order, as in the plain method
     * @param nt derivative order, as in the plain method
     * @param np derivative order, as in the plain method
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result gibbs(int ns, int nt, int np, Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_gibbs", new int[] {ns, nt, np}, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #gibbsIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param nt derivative order, as in the plain method
     * @param np derivative order, as in the plain method
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result gibbsIce(int nt, int np, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_gibbs_ice", new int[] {nt, np}, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #grav}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param lat the measured input of the C argument of the same name
     * @param z the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result grav(Measured lat, Measured z) {
        return Propagate.measured("rm_teos10_grav", NO_ORDERS, new String[] {"lat", "z"}, 1, lat, z)[0];
    }

    /**
     * Measured form of {@link #helmholtzEnergyIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result helmholtzEnergyIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_helmholtz_energy_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #internalEnergy}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result internalEnergy(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_internal_energy", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #internalEnergyIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result internalEnergyIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_internal_energy_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #internalEnergyT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result internalEnergyT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_internal_energy_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #kappa}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result kappa(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_kappa", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #kappaConstT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result kappaConstT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_kappa_const_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #kappaIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result kappaIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_kappa_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #kappaT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result kappaT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_kappa_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #kappaTIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result kappaTIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_kappa_t_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #latentheatMelting}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result latentheatMelting(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_latentheat_melting", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #meltingIceEquilibriumSaCtRatio}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result meltingIceEquilibriumSaCtRatio(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_melting_ice_equilibrium_sa_ct_ratio", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #meltingIceIntoSeawater}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param wIh the measured input of the C argument of the same name
     * @param tIh the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] meltingIceIntoSeawater(Measured sa, Measured ct, Measured p, Measured wIh, Measured tIh) {
        return Propagate.measured("rm_teos10_melting_ice_into_seawater", NO_ORDERS, new String[] {"sa", "ct", "p", "w_ih", "t_ih"}, 2, sa, ct, p, wIh, tIh);
    }

    /**
     * Measured form of {@link #meltingIceSaCtRatio}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param tIh the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result meltingIceSaCtRatio(Measured sa, Measured ct, Measured p, Measured tIh) {
        return Propagate.measured("rm_teos10_melting_ice_sa_ct_ratio", NO_ORDERS, new String[] {"sa", "ct", "p", "t_ih"}, 1, sa, ct, p, tIh)[0];
    }

    /**
     * Measured form of {@link #nSquared}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa1 the measured input of the C argument of the same name
     * @param ct1 the measured input of the C argument of the same name
     * @param p1 the measured input of the C argument of the same name
     * @param sa2 the measured input of the C argument of the same name
     * @param ct2 the measured input of the C argument of the same name
     * @param p2 the measured input of the C argument of the same name
     * @param grav the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result nSquared(Measured sa1, Measured ct1, Measured p1, Measured sa2, Measured ct2, Measured p2, Measured grav) {
        return Propagate.measured("rm_teos10_n_squared", NO_ORDERS, new String[] {"sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav"}, 1, sa1, ct1, p1, sa2, ct2, p2, grav)[0];
    }

    /**
     * Measured form of {@link #potEnthalpyFromPt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result potEnthalpyFromPt(Measured sa, Measured pt) {
        return Propagate.measured("rm_teos10_pot_enthalpy_from_pt", NO_ORDERS, new String[] {"sa", "pt"}, 1, sa, pt)[0];
    }

    /**
     * Measured form of {@link #potEnthalpyIceFreezing}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result potEnthalpyIceFreezing(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_pot_enthalpy_ice_freezing", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #pressureCoefficientIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result pressureCoefficientIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_pressure_coefficient_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #pressureFreezingCt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result pressureFreezingCt(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_pressure_freezing_ct", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #pt0FromT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result pt0FromT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_pt0_from_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #pt0FromTIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result pt0FromTIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_pt0_from_t_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #ptFirstDerivatives}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result[] ptFirstDerivatives(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_pt_first_derivatives", NO_ORDERS, new String[] {"sa", "ct"}, 2, sa, ct);
    }

    /**
     * Measured form of {@link #ptFromCt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ptFromCt(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_pt_from_ct", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #ptFromEntropy}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param entropy the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ptFromEntropy(Measured sa, Measured entropy) {
        return Propagate.measured("rm_teos10_pt_from_entropy", NO_ORDERS, new String[] {"sa", "entropy"}, 1, sa, entropy)[0];
    }

    /**
     * Measured form of {@link #ptFromT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param pRef the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ptFromT(Measured sa, Measured t, Measured p, Measured pRef) {
        return Propagate.measured("rm_teos10_pt_from_t", NO_ORDERS, new String[] {"sa", "t", "p", "p_ref"}, 1, sa, t, p, pRef)[0];
    }

    /**
     * Measured form of {@link #ptFromTIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param pRef the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result ptFromTIce(Measured t, Measured p, Measured pRef) {
        return Propagate.measured("rm_teos10_pt_from_t_ice", NO_ORDERS, new String[] {"t", "p", "p_ref"}, 1, t, p, pRef)[0];
    }

    /**
     * Measured form of {@link #rho}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result rho(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_rho", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #rhoIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result rhoIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_rho_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #rhoT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result rhoT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_rho_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #saFreezingFromCt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result saFreezingFromCt(Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_sa_freezing_from_ct", NO_ORDERS, new String[] {"ct", "p"}, 1, ct, p)[0];
    }

    /**
     * Measured form of {@link #saFreezingFromT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result saFreezingFromT(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_sa_freezing_from_t", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #saFromRho}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param rho the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result saFromRho(Measured rho, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_sa_from_rho", NO_ORDERS, new String[] {"rho", "ct", "p"}, 1, rho, ct, p)[0];
    }

    /**
     * Measured form of {@link #saFromSp}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sp the measured input of the C argument of the same name
     * @param deltaSa the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result saFromSp(Measured sp, Measured deltaSa) {
        return Propagate.measured("rm_teos10_sa_from_sp", NO_ORDERS, new String[] {"sp", "delta_sa"}, 1, sp, deltaSa)[0];
    }

    /**
     * Measured form of {@link #sigma0}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result sigma0(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_sigma0", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #sigma1}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result sigma1(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_sigma1", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #sigma2}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result sigma2(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_sigma2", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #sigma3}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result sigma3(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_sigma3", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #sigma4}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result sigma4(Measured sa, Measured ct) {
        return Propagate.measured("rm_teos10_sigma4", NO_ORDERS, new String[] {"sa", "ct"}, 1, sa, ct)[0];
    }

    /**
     * Measured form of {@link #soundSpeed}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result soundSpeed(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_sound_speed", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #soundSpeedIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result soundSpeedIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_sound_speed_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #soundSpeedT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result soundSpeedT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_sound_speed_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #spFromSa}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param deltaSa the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result spFromSa(Measured sa, Measured deltaSa) {
        return Propagate.measured("rm_teos10_sp_from_sa", NO_ORDERS, new String[] {"sa", "delta_sa"}, 1, sa, deltaSa)[0];
    }

    /**
     * Measured form of {@link #spFromSr}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sr the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result spFromSr(Measured sr) {
        return Propagate.measured("rm_teos10_sp_from_sr", NO_ORDERS, new String[] {"sr"}, 1, sr)[0];
    }

    /**
     * Measured form of {@link #specvol}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result specvol(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_specvol", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #specvolAnomStandard}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result specvolAnomStandard(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_specvol_anom_standard", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #specvolIce}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result specvolIce(Measured t, Measured p) {
        return Propagate.measured("rm_teos10_specvol_ice", NO_ORDERS, new String[] {"t", "p"}, 1, t, p)[0];
    }

    /**
     * Measured form of {@link #specvolT}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result specvolT(Measured sa, Measured t, Measured p) {
        return Propagate.measured("rm_teos10_specvol_t", NO_ORDERS, new String[] {"sa", "t", "p"}, 1, sa, t, p)[0];
    }

    /**
     * Measured form of {@link #srFromSp}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sp the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result srFromSp(Measured sp) {
        return Propagate.measured("rm_teos10_sr_from_sp", NO_ORDERS, new String[] {"sp"}, 1, sp)[0];
    }

    /**
     * Measured form of {@link #stabilityRatio}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa1 the measured input of the C argument of the same name
     * @param ct1 the measured input of the C argument of the same name
     * @param p1 the measured input of the C argument of the same name
     * @param sa2 the measured input of the C argument of the same name
     * @param ct2 the measured input of the C argument of the same name
     * @param p2 the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result stabilityRatio(Measured sa1, Measured ct1, Measured p1, Measured sa2, Measured ct2, Measured p2) {
        return Propagate.measured("rm_teos10_stability_ratio", NO_ORDERS, new String[] {"sa1", "ct1", "p1", "sa2", "ct2", "p2"}, 1, sa1, ct1, p1, sa2, ct2, p2)[0];
    }

    /**
     * Measured form of {@link #tFreezing}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result tFreezing(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_t_freezing", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #tFreezingAir}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param saturationFraction the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result tFreezingAir(Measured sa, Measured p, Measured saturationFraction) {
        return Propagate.measured("rm_teos10_t_freezing_air", NO_ORDERS, new String[] {"sa", "p", "saturation_fraction"}, 1, sa, p, saturationFraction)[0];
    }

    /**
     * Measured form of {@link #tFreezingDp}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result tFreezingDp(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_t_freezing_dp", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #tFreezingDsa}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result tFreezingDsa(Measured sa, Measured p) {
        return Propagate.measured("rm_teos10_t_freezing_dsa", NO_ORDERS, new String[] {"sa", "p"}, 1, sa, p)[0];
    }

    /**
     * Measured form of {@link #tFromCt}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result tFromCt(Measured sa, Measured ct, Measured p) {
        return Propagate.measured("rm_teos10_t_from_ct", NO_ORDERS, new String[] {"sa", "ct", "p"}, 1, sa, ct, p)[0];
    }

    /**
     * Measured form of {@link #tFromPt0Ice}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param pt0 the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result tFromPt0Ice(Measured pt0, Measured p) {
        return Propagate.measured("rm_teos10_t_from_pt0_ice", NO_ORDERS, new String[] {"pt0", "p"}, 1, pt0, p)[0];
    }

    /**
     * Measured form of {@link #turnerAngle}: one Measured for each real input, in the order of the
     * plain method. The value has the bits of the plain result.
     *
     * @param sa1 the measured input of the C argument of the same name
     * @param ct1 the measured input of the C argument of the same name
     * @param p1 the measured input of the C argument of the same name
     * @param sa2 the measured input of the C argument of the same name
     * @param ct2 the measured input of the C argument of the same name
     * @param p2 the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input or no output is available
     */
    public static Result turnerAngle(Measured sa1, Measured ct1, Measured p1, Measured sa2, Measured ct2, Measured p2) {
        return Propagate.measured("rm_teos10_turner_angle", NO_ORDERS, new String[] {"sa1", "ct1", "p1", "sa2", "ct2", "p2"}, 1, sa1, ct1, p1, sa2, ct2, p2)[0];
    }

    // END generated by tools/gen_java_measured.py
}
