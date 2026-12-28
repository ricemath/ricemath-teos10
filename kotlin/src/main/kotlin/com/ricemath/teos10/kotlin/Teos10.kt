// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
// Change the generator or the Java sources, then run the generator again.

package com.ricemath.teos10.kotlin

import com.ricemath.teos10.Propagate as JavaPropagate
import com.ricemath.teos10.Teos10 as JavaTeos10

/**
 * The functions of the library with named and default arguments.
 *
 * Each function takes `Double`, `Float` or `Measured` values.
 * A `Measured` call gives an [Uncertain] result.
 * A call that fails throws [Teos10Exception].
 */
object Teos10 {
    /**
     * Returns the version of the C library.
     *
     * C library function: `rm_teos10_version`.
     *
     * @return the version text
     */
    @JvmStatic
    fun version(): String = JavaTeos10.version()

    /**
     * Calls the C function `rm_teos10_sr_from_sp`.
     *
     * C library function: `rm_teos10_sr_from_sp`.
     *
     * @param sp input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun srFromSp(sp: Double): Double =
        JavaTeos10.srFromSp(sp)

    /**
     * Float form. Calls the C function `rm_teos10_sr_from_sp_f32`.
     *
     * C library function: `rm_teos10_sr_from_sp_f32`.
     *
     * @param sp input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun srFromSp(sp: Float): Float =
        JavaTeos10.srFromSp(sp)

    /**
     * Calls the C function `rm_teos10_sp_from_sr`.
     *
     * C library function: `rm_teos10_sp_from_sr`.
     *
     * @param sr input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun spFromSr(sr: Double): Double =
        JavaTeos10.spFromSr(sr)

    /**
     * Float form. Calls the C function `rm_teos10_sp_from_sr_f32`.
     *
     * C library function: `rm_teos10_sp_from_sr_f32`.
     *
     * @param sr input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun spFromSr(sr: Float): Float =
        JavaTeos10.spFromSr(sr)

    /**
     * Calls the C function `rm_teos10_sa_from_sp`.
     *
     * C library function: `rm_teos10_sa_from_sp`.
     *
     * @param sp input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFromSp(sp: Double, deltaSa: Double = 0.0): Double =
        JavaTeos10.saFromSp(sp, deltaSa)

    /**
     * Float form. Calls the C function `rm_teos10_sa_from_sp_f32`.
     *
     * C library function: `rm_teos10_sa_from_sp_f32`.
     *
     * @param sp input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFromSp(sp: Float, deltaSa: Float = 0.0f): Float =
        JavaTeos10.saFromSp(sp, deltaSa)

    /**
     * Calls the C function `rm_teos10_sp_from_sa`.
     *
     * C library function: `rm_teos10_sp_from_sa`.
     *
     * @param sa input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun spFromSa(sa: Double, deltaSa: Double = 0.0): Double =
        JavaTeos10.spFromSa(sa, deltaSa)

    /**
     * Float form. Calls the C function `rm_teos10_sp_from_sa_f32`.
     *
     * C library function: `rm_teos10_sp_from_sa_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param deltaSa input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun spFromSa(sa: Float, deltaSa: Float = 0.0f): Float =
        JavaTeos10.spFromSa(sa, deltaSa)

    /**
     * Calls the C function `rm_teos10_pt_from_t`.
     *
     * C library function: `rm_teos10_pt_from_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromT(sa: Double, t: Double, p: Double, pRef: Double = 0.0): Double =
        JavaTeos10.ptFromT(sa, t, p, pRef)

    /**
     * Float form. Calls the C function `rm_teos10_pt_from_t_f32`.
     *
     * C library function: `rm_teos10_pt_from_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromT(sa: Float, t: Float, p: Float, pRef: Float = 0.0f): Float =
        JavaTeos10.ptFromT(sa, t, p, pRef)

    /**
     * Returns the in-situ freezing temperature with air saturation. The air correction is a linear approximation with no pressure term.
     *
     * C library function: `rm_teos10_t_freezing_air`.
     *
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingAir(sa: Double, p: Double, saturationFraction: Double = 1.0): Double =
        JavaTeos10.tFreezingAir(sa, p, saturationFraction)

    /**
     * Returns the in-situ freezing temperature with air saturation. The air correction is a linear approximation with no pressure term.
     *
     * C library function: `rm_teos10_t_freezing_air_f32`.
     *
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingAir(sa: Float, p: Float, saturationFraction: Float = 1.0f): Float =
        JavaTeos10.tFreezingAir(sa, p, saturationFraction)

    /**
     * Returns the Conservative freezing temperature with air saturation. The air correction is a linear approximation with no pressure term.
     *
     * C library function: `rm_teos10_ct_freezing_air`.
     *
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezingAir(sa: Double, p: Double, saturationFraction: Double = 1.0): Double =
        JavaTeos10.ctFreezingAir(sa, p, saturationFraction)

    /**
     * Returns the Conservative freezing temperature with air saturation. The air correction is a linear approximation with no pressure term.
     *
     * C library function: `rm_teos10_ct_freezing_air_f32`.
     *
     * @param sa Absolute Salinity in g/kg, finite and nonnegative
     * @param p sea pressure in dbar, finite and nonnegative
     * @param saturationFraction finite air saturation fraction from zero to one
     * @return temperature in degrees C
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezingAir(sa: Float, p: Float, saturationFraction: Float = 1.0f): Float =
        JavaTeos10.ctFreezingAir(sa, p, saturationFraction)

    /**
     * Calls the C function `rm_teos10_pt0_from_t`.
     *
     * C library function: `rm_teos10_pt0_from_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pt0FromT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.pt0FromT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_pt0_from_t_f32`.
     *
     * C library function: `rm_teos10_pt0_from_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pt0FromT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.pt0FromT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_rho_t`.
     *
     * C library function: `rm_teos10_rho_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.rhoT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_rho_t_f32`.
     *
     * C library function: `rm_teos10_rho_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.rhoT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_specvol_t`.
     *
     * C library function: `rm_teos10_specvol_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.specvolT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_specvol_t_f32`.
     *
     * C library function: `rm_teos10_specvol_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.specvolT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_alpha_wrt_t`.
     *
     * C library function: `rm_teos10_alpha_wrt_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaWrtT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.alphaWrtT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_alpha_wrt_t_f32`.
     *
     * C library function: `rm_teos10_alpha_wrt_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaWrtT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.alphaWrtT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_beta_const_t`.
     *
     * C library function: `rm_teos10_beta_const_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun betaConstT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.betaConstT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_beta_const_t_f32`.
     *
     * C library function: `rm_teos10_beta_const_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun betaConstT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.betaConstT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_kappa_t`.
     *
     * C library function: `rm_teos10_kappa_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.kappaT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_kappa_t_f32`.
     *
     * C library function: `rm_teos10_kappa_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.kappaT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_kappa_const_t`.
     *
     * C library function: `rm_teos10_kappa_const_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaConstT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.kappaConstT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_kappa_const_t_f32`.
     *
     * C library function: `rm_teos10_kappa_const_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaConstT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.kappaConstT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_sound_speed_t`.
     *
     * C library function: `rm_teos10_sound_speed_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeedT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.soundSpeedT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_sound_speed_t_f32`.
     *
     * C library function: `rm_teos10_sound_speed_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeedT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.soundSpeedT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_gibbs`.
     *
     * C library function: `rm_teos10_gibbs`.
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
    @JvmStatic
    fun gibbs(ns: Int, nt: Int, np: Int, sa: Double, t: Double, p: Double): Double =
        JavaTeos10.gibbs(ns, nt, np, sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_gibbs_f32`.
     *
     * C library function: `rm_teos10_gibbs_f32`.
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
    @JvmStatic
    fun gibbs(ns: Int, nt: Int, np: Int, sa: Float, t: Float, p: Float): Float =
        JavaTeos10.gibbs(ns, nt, np, sa, t, p)

    /**
     * Calls the C function `rm_teos10_pot_enthalpy_from_pt`.
     *
     * C library function: `rm_teos10_pot_enthalpy_from_pt`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun potEnthalpyFromPt(sa: Double, pt: Double): Double =
        JavaTeos10.potEnthalpyFromPt(sa, pt)

    /**
     * Float form. Calls the C function `rm_teos10_pot_enthalpy_from_pt_f32`.
     *
     * C library function: `rm_teos10_pot_enthalpy_from_pt_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun potEnthalpyFromPt(sa: Float, pt: Float): Float =
        JavaTeos10.potEnthalpyFromPt(sa, pt)

    /**
     * Calls the C function `rm_teos10_ct_from_pt`.
     *
     * C library function: `rm_teos10_ct_from_pt`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromPt(sa: Double, pt: Double): Double =
        JavaTeos10.ctFromPt(sa, pt)

    /**
     * Float form. Calls the C function `rm_teos10_ct_from_pt_f32`.
     *
     * C library function: `rm_teos10_ct_from_pt_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromPt(sa: Float, pt: Float): Float =
        JavaTeos10.ctFromPt(sa, pt)

    /**
     * Calls the C function `rm_teos10_pt_from_ct`.
     *
     * C library function: `rm_teos10_pt_from_ct`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromCt(sa: Double, ct: Double): Double =
        JavaTeos10.ptFromCt(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_pt_from_ct_f32`.
     *
     * C library function: `rm_teos10_pt_from_ct_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromCt(sa: Float, ct: Float): Float =
        JavaTeos10.ptFromCt(sa, ct)

    /**
     * Calls the C function `rm_teos10_ct_from_t`.
     *
     * C library function: `rm_teos10_ct_from_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.ctFromT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_ct_from_t_f32`.
     *
     * C library function: `rm_teos10_ct_from_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.ctFromT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_t_from_ct`.
     *
     * C library function: `rm_teos10_t_from_ct`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFromCt(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.tFromCt(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_t_from_ct_f32`.
     *
     * C library function: `rm_teos10_t_from_ct_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFromCt(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.tFromCt(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_rho`.
     *
     * C library function: `rm_teos10_rho`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rho(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.rho(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_rho_f32`.
     *
     * C library function: `rm_teos10_rho_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rho(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.rho(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_specvol`.
     *
     * C library function: `rm_teos10_specvol`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvol(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.specvol(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_specvol_f32`.
     *
     * C library function: `rm_teos10_specvol_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvol(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.specvol(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_alpha`.
     *
     * C library function: `rm_teos10_alpha`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alpha(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.alpha(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_alpha_f32`.
     *
     * C library function: `rm_teos10_alpha_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alpha(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.alpha(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_beta`.
     *
     * C library function: `rm_teos10_beta`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun beta(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.beta(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_beta_f32`.
     *
     * C library function: `rm_teos10_beta_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun beta(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.beta(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_sound_speed`.
     *
     * C library function: `rm_teos10_sound_speed`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeed(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.soundSpeed(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_sound_speed_f32`.
     *
     * C library function: `rm_teos10_sound_speed_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeed(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.soundSpeed(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_sigma0`.
     *
     * C library function: `rm_teos10_sigma0`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma0(sa: Double, ct: Double): Double =
        JavaTeos10.sigma0(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_sigma0_f32`.
     *
     * C library function: `rm_teos10_sigma0_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma0(sa: Float, ct: Float): Float =
        JavaTeos10.sigma0(sa, ct)

    /**
     * Calls the C function `rm_teos10_entropy_t`.
     *
     * C library function: `rm_teos10_entropy_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.entropyT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_entropy_t_f32`.
     *
     * C library function: `rm_teos10_entropy_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.entropyT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_enthalpy_t`.
     *
     * C library function: `rm_teos10_enthalpy_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpyT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.enthalpyT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_enthalpy_t_f32`.
     *
     * C library function: `rm_teos10_enthalpy_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpyT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.enthalpyT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_internal_energy_t`.
     *
     * C library function: `rm_teos10_internal_energy_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergyT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.internalEnergyT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_internal_energy_t_f32`.
     *
     * C library function: `rm_teos10_internal_energy_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergyT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.internalEnergyT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_cp_t`.
     *
     * C library function: `rm_teos10_cp_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun cpT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.cpT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_cp_t_f32`.
     *
     * C library function: `rm_teos10_cp_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun cpT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.cpT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_chem_potential_water_t`.
     *
     * C library function: `rm_teos10_chem_potential_water_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialWaterT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.chemPotentialWaterT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_chem_potential_water_t_f32`.
     *
     * C library function: `rm_teos10_chem_potential_water_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialWaterT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.chemPotentialWaterT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_chem_potential_relative_t`.
     *
     * C library function: `rm_teos10_chem_potential_relative_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialRelativeT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.chemPotentialRelativeT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_chem_potential_relative_t_f32`.
     *
     * C library function: `rm_teos10_chem_potential_relative_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialRelativeT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.chemPotentialRelativeT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_dilution_coefficient_t`.
     *
     * C library function: `rm_teos10_dilution_coefficient_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun dilutionCoefficientT(sa: Double, t: Double, p: Double): Double =
        JavaTeos10.dilutionCoefficientT(sa, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_dilution_coefficient_t_f32`.
     *
     * C library function: `rm_teos10_dilution_coefficient_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun dilutionCoefficientT(sa: Float, t: Float, p: Float): Float =
        JavaTeos10.dilutionCoefficientT(sa, t, p)

    /**
     * Calls the C function `rm_teos10_t_freezing`.
     *
     * C library function: `rm_teos10_t_freezing`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezing(sa: Double, p: Double): Double =
        JavaTeos10.tFreezing(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_t_freezing_f32`.
     *
     * C library function: `rm_teos10_t_freezing_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezing(sa: Float, p: Float): Float =
        JavaTeos10.tFreezing(sa, p)

    /**
     * Calls the C function `rm_teos10_ct_freezing`.
     *
     * C library function: `rm_teos10_ct_freezing`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezing(sa: Double, p: Double): Double =
        JavaTeos10.ctFreezing(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_ct_freezing_f32`.
     *
     * C library function: `rm_teos10_ct_freezing_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezing(sa: Float, p: Float): Float =
        JavaTeos10.ctFreezing(sa, p)

    /**
     * Calls the C function `rm_teos10_rho_ice`.
     *
     * C library function: `rm_teos10_rho_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoIce(t: Double, p: Double): Double =
        JavaTeos10.rhoIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_rho_ice_f32`.
     *
     * C library function: `rm_teos10_rho_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoIce(t: Float, p: Float): Float =
        JavaTeos10.rhoIce(t, p)

    /**
     * Calls the C function `rm_teos10_n_squared`.
     *
     * C library function: `rm_teos10_n_squared`.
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
    @JvmStatic
    fun nSquared(sa1: Double, ct1: Double, p1: Double, sa2: Double, ct2: Double, p2: Double, grav: Double): Double =
        JavaTeos10.nSquared(sa1, ct1, p1, sa2, ct2, p2, grav)

    /**
     * Float form. Calls the C function `rm_teos10_n_squared_f32`.
     *
     * C library function: `rm_teos10_n_squared_f32`.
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
    @JvmStatic
    fun nSquared(sa1: Float, ct1: Float, p1: Float, sa2: Float, ct2: Float, p2: Float, grav: Float): Float =
        JavaTeos10.nSquared(sa1, ct1, p1, sa2, ct2, p2, grav)

    /**
     * Calls the C function `rm_teos10_gibbs_ice`.
     *
     * C library function: `rm_teos10_gibbs_ice`.
     *
     * @param nt input value of the C argument of the same name
     * @param np input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun gibbsIce(nt: Int, np: Int, t: Double, p: Double): Double =
        JavaTeos10.gibbsIce(nt, np, t, p)

    /**
     * Float form. Calls the C function `rm_teos10_gibbs_ice_f32`.
     *
     * C library function: `rm_teos10_gibbs_ice_f32`.
     *
     * @param nt input value of the C argument of the same name
     * @param np input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun gibbsIce(nt: Int, np: Int, t: Float, p: Float): Float =
        JavaTeos10.gibbsIce(nt, np, t, p)

    /**
     * Calls the C function `rm_teos10_n_squared_profile`.
     *
     * C library function: `rm_teos10_n_squared_profile`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param grav input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun nSquaredProfile(sa: DoubleArray, ct: DoubleArray, p: DoubleArray, grav: Double): Profile =
        JavaTeos10.nSquaredProfile(sa, ct, p, grav).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_n_squared_profile_f32`.
     *
     * C library function: `rm_teos10_n_squared_profile_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param grav input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun nSquaredProfile(sa: FloatArray, ct: FloatArray, p: FloatArray, grav: Float): FloatProfile =
        JavaTeos10.nSquaredProfile(sa, ct, p, grav).toKotlin()

    /**
     * Calls the C function `rm_teos10_coriolis`.
     *
     * C library function: `rm_teos10_coriolis`.
     *
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun coriolis(lat: Double): Double =
        JavaTeos10.coriolis(lat)

    /**
     * Float form. Calls the C function `rm_teos10_coriolis_f32`.
     *
     * C library function: `rm_teos10_coriolis_f32`.
     *
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun coriolis(lat: Float): Float =
        JavaTeos10.coriolis(lat)

    /**
     * Calls the C function `rm_teos10_geostrophic_velocity`.
     *
     * C library function: `rm_teos10_geostrophic_velocity`.
     *
     * @param strfA input value of the C argument of the same name
     * @param strfB input value of the C argument of the same name
     * @param distance input value of the C argument of the same name
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geostrophicVelocity(strfA: Double, strfB: Double, distance: Double, lat: Double): Double =
        JavaTeos10.geostrophicVelocity(strfA, strfB, distance, lat)

    /**
     * Float form. Calls the C function `rm_teos10_geostrophic_velocity_f32`.
     *
     * C library function: `rm_teos10_geostrophic_velocity_f32`.
     *
     * @param strfA input value of the C argument of the same name
     * @param strfB input value of the C argument of the same name
     * @param distance input value of the C argument of the same name
     * @param lat input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geostrophicVelocity(strfA: Float, strfB: Float, distance: Float, lat: Float): Float =
        JavaTeos10.geostrophicVelocity(strfA, strfB, distance, lat)

    /**
     * Calls the C function `rm_teos10_geo_strf_dyn_height_trapz`.
     *
     * C library function: `rm_teos10_geo_strf_dyn_height_trapz`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geoStrfDynHeightTrapz(sa: DoubleArray, ct: DoubleArray, p: DoubleArray, pRef: Double = 0.0): DoubleArray =
        JavaTeos10.geoStrfDynHeightTrapz(sa, ct, p, pRef)

    /**
     * Float form. Calls the C function `rm_teos10_geo_strf_dyn_height_trapz_f32`.
     *
     * C library function: `rm_teos10_geo_strf_dyn_height_trapz_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geoStrfDynHeightTrapz(sa: FloatArray, ct: FloatArray, p: FloatArray, pRef: Float = 0.0f): FloatArray =
        JavaTeos10.geoStrfDynHeightTrapz(sa, ct, p, pRef)

    /**
     * Calls the C function `rm_teos10_geo_strf_montgomery_trapz`.
     *
     * C library function: `rm_teos10_geo_strf_montgomery_trapz`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geoStrfMontgomeryTrapz(sa: DoubleArray, ct: DoubleArray, p: DoubleArray, pRef: Double = 0.0): DoubleArray =
        JavaTeos10.geoStrfMontgomeryTrapz(sa, ct, p, pRef)

    /**
     * Float form. Calls the C function `rm_teos10_geo_strf_montgomery_trapz_f32`.
     *
     * C library function: `rm_teos10_geo_strf_montgomery_trapz_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geoStrfMontgomeryTrapz(sa: FloatArray, ct: FloatArray, p: FloatArray, pRef: Float = 0.0f): FloatArray =
        JavaTeos10.geoStrfMontgomeryTrapz(sa, ct, p, pRef)

    /**
     * Calls the C function `rm_teos10_entropy_from_pt`.
     *
     * C library function: `rm_teos10_entropy_from_pt`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyFromPt(sa: Double, pt: Double): Double =
        JavaTeos10.entropyFromPt(sa, pt)

    /**
     * Float form. Calls the C function `rm_teos10_entropy_from_pt_f32`.
     *
     * C library function: `rm_teos10_entropy_from_pt_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyFromPt(sa: Float, pt: Float): Float =
        JavaTeos10.entropyFromPt(sa, pt)

    /**
     * Calls the C function `rm_teos10_pt_from_entropy`.
     *
     * C library function: `rm_teos10_pt_from_entropy`.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromEntropy(sa: Double, entropy: Double): Double =
        JavaTeos10.ptFromEntropy(sa, entropy)

    /**
     * Float form. Calls the C function `rm_teos10_pt_from_entropy_f32`.
     *
     * C library function: `rm_teos10_pt_from_entropy_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromEntropy(sa: Float, entropy: Float): Float =
        JavaTeos10.ptFromEntropy(sa, entropy)

    /**
     * Calls the C function `rm_teos10_entropy_from_ct`.
     *
     * C library function: `rm_teos10_entropy_from_ct`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyFromCt(sa: Double, ct: Double): Double =
        JavaTeos10.entropyFromCt(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_entropy_from_ct_f32`.
     *
     * C library function: `rm_teos10_entropy_from_ct_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyFromCt(sa: Float, ct: Float): Float =
        JavaTeos10.entropyFromCt(sa, ct)

    /**
     * Calls the C function `rm_teos10_ct_from_entropy`.
     *
     * C library function: `rm_teos10_ct_from_entropy`.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromEntropy(sa: Double, entropy: Double): Double =
        JavaTeos10.ctFromEntropy(sa, entropy)

    /**
     * Float form. Calls the C function `rm_teos10_ct_from_entropy_f32`.
     *
     * C library function: `rm_teos10_ct_from_entropy_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param entropy input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromEntropy(sa: Float, entropy: Float): Float =
        JavaTeos10.ctFromEntropy(sa, entropy)

    /**
     * Calls the C function `rm_teos10_ct_first_derivatives`.
     *
     * C library function: `rm_teos10_ct_first_derivatives`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFirstDerivatives(sa: Double, pt: Double): DoublePair =
        JavaTeos10.ctFirstDerivatives(sa, pt).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_ct_first_derivatives_f32`.
     *
     * C library function: `rm_teos10_ct_first_derivatives_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param pt input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFirstDerivatives(sa: Float, pt: Float): FloatPair =
        JavaTeos10.ctFirstDerivatives(sa, pt).toKotlin()

    /**
     * Calls the C function `rm_teos10_ct_first_derivatives_wrt_t`.
     *
     * C library function: `rm_teos10_ct_first_derivatives_wrt_t`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFirstDerivativesWrtT(sa: Double, t: Double, p: Double): DoubleTriple =
        JavaTeos10.ctFirstDerivativesWrtT(sa, t, p).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_ct_first_derivatives_wrt_t_f32`.
     *
     * C library function: `rm_teos10_ct_first_derivatives_wrt_t_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFirstDerivativesWrtT(sa: Float, t: Float, p: Float): FloatTriple =
        JavaTeos10.ctFirstDerivativesWrtT(sa, t, p).toKotlin()

    /**
     * Calls the C function `rm_teos10_pt_first_derivatives`.
     *
     * C library function: `rm_teos10_pt_first_derivatives`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFirstDerivatives(sa: Double, ct: Double): DoublePair =
        JavaTeos10.ptFirstDerivatives(sa, ct).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_pt_first_derivatives_f32`.
     *
     * C library function: `rm_teos10_pt_first_derivatives_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFirstDerivatives(sa: Float, ct: Float): FloatPair =
        JavaTeos10.ptFirstDerivatives(sa, ct).toKotlin()

    /**
     * Calls the C function `rm_teos10_ct_from_enthalpy`.
     *
     * C library function: `rm_teos10_ct_from_enthalpy`.
     *
     * @param sa input value of the C argument of the same name
     * @param h input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromEnthalpy(sa: Double, h: Double, p: Double): Double =
        JavaTeos10.ctFromEnthalpy(sa, h, p)

    /**
     * Float form. Calls the C function `rm_teos10_ct_from_enthalpy_f32`.
     *
     * C library function: `rm_teos10_ct_from_enthalpy_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param h input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromEnthalpy(sa: Float, h: Float, p: Float): Float =
        JavaTeos10.ctFromEnthalpy(sa, h, p)

    /**
     * Calls the C function `rm_teos10_sigma1`.
     *
     * C library function: `rm_teos10_sigma1`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma1(sa: Double, ct: Double): Double =
        JavaTeos10.sigma1(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_sigma1_f32`.
     *
     * C library function: `rm_teos10_sigma1_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma1(sa: Float, ct: Float): Float =
        JavaTeos10.sigma1(sa, ct)

    /**
     * Calls the C function `rm_teos10_sigma2`.
     *
     * C library function: `rm_teos10_sigma2`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma2(sa: Double, ct: Double): Double =
        JavaTeos10.sigma2(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_sigma2_f32`.
     *
     * C library function: `rm_teos10_sigma2_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma2(sa: Float, ct: Float): Float =
        JavaTeos10.sigma2(sa, ct)

    /**
     * Calls the C function `rm_teos10_sigma3`.
     *
     * C library function: `rm_teos10_sigma3`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma3(sa: Double, ct: Double): Double =
        JavaTeos10.sigma3(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_sigma3_f32`.
     *
     * C library function: `rm_teos10_sigma3_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma3(sa: Float, ct: Float): Float =
        JavaTeos10.sigma3(sa, ct)

    /**
     * Calls the C function `rm_teos10_sigma4`.
     *
     * C library function: `rm_teos10_sigma4`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma4(sa: Double, ct: Double): Double =
        JavaTeos10.sigma4(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_sigma4_f32`.
     *
     * C library function: `rm_teos10_sigma4_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma4(sa: Float, ct: Float): Float =
        JavaTeos10.sigma4(sa, ct)

    /**
     * Calls the C function `rm_teos10_enthalpy`.
     *
     * C library function: `rm_teos10_enthalpy`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpy(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.enthalpy(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_enthalpy_f32`.
     *
     * C library function: `rm_teos10_enthalpy_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpy(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.enthalpy(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_internal_energy`.
     *
     * C library function: `rm_teos10_internal_energy`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergy(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.internalEnergy(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_internal_energy_f32`.
     *
     * C library function: `rm_teos10_internal_energy_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergy(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.internalEnergy(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_kappa`.
     *
     * C library function: `rm_teos10_kappa`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappa(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.kappa(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_kappa_f32`.
     *
     * C library function: `rm_teos10_kappa_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappa(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.kappa(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_alpha_on_beta`.
     *
     * C library function: `rm_teos10_alpha_on_beta`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaOnBeta(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.alphaOnBeta(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_alpha_on_beta_f32`.
     *
     * C library function: `rm_teos10_alpha_on_beta_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaOnBeta(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.alphaOnBeta(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_specvol_anom_standard`.
     *
     * C library function: `rm_teos10_specvol_anom_standard`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolAnomStandard(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.specvolAnomStandard(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_specvol_anom_standard_f32`.
     *
     * C library function: `rm_teos10_specvol_anom_standard_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolAnomStandard(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.specvolAnomStandard(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_dynamic_enthalpy`.
     *
     * C library function: `rm_teos10_dynamic_enthalpy`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun dynamicEnthalpy(sa: Double, ct: Double, p: Double): Double =
        JavaTeos10.dynamicEnthalpy(sa, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_dynamic_enthalpy_f32`.
     *
     * C library function: `rm_teos10_dynamic_enthalpy_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun dynamicEnthalpy(sa: Float, ct: Float, p: Float): Float =
        JavaTeos10.dynamicEnthalpy(sa, ct, p)

    /**
     * Calls the C function `rm_teos10_sa_from_rho`.
     *
     * C library function: `rm_teos10_sa_from_rho`.
     *
     * @param rho input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFromRho(rho: Double, ct: Double, p: Double): Double =
        JavaTeos10.saFromRho(rho, ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_sa_from_rho_f32`.
     *
     * C library function: `rm_teos10_sa_from_rho_f32`.
     *
     * @param rho input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFromRho(rho: Float, ct: Float, p: Float): Float =
        JavaTeos10.saFromRho(rho, ct, p)

    /**
     * Calls the C function `rm_teos10_ct_maxdensity`.
     *
     * C library function: `rm_teos10_ct_maxdensity`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctMaxdensity(sa: Double, p: Double): Double =
        JavaTeos10.ctMaxdensity(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_ct_maxdensity_f32`.
     *
     * C library function: `rm_teos10_ct_maxdensity_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctMaxdensity(sa: Float, p: Float): Float =
        JavaTeos10.ctMaxdensity(sa, p)

    /**
     * Calls the C function `rm_teos10_t_freezing_dsa`.
     *
     * C library function: `rm_teos10_t_freezing_dsa`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingDsa(sa: Double, p: Double): Double =
        JavaTeos10.tFreezingDsa(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_t_freezing_dsa_f32`.
     *
     * C library function: `rm_teos10_t_freezing_dsa_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingDsa(sa: Float, p: Float): Float =
        JavaTeos10.tFreezingDsa(sa, p)

    /**
     * Calls the C function `rm_teos10_t_freezing_dp`.
     *
     * C library function: `rm_teos10_t_freezing_dp`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingDp(sa: Double, p: Double): Double =
        JavaTeos10.tFreezingDp(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_t_freezing_dp_f32`.
     *
     * C library function: `rm_teos10_t_freezing_dp_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingDp(sa: Float, p: Float): Float =
        JavaTeos10.tFreezingDp(sa, p)

    /**
     * Calls the C function `rm_teos10_latentheat_melting`.
     *
     * C library function: `rm_teos10_latentheat_melting`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun latentheatMelting(sa: Double, p: Double): Double =
        JavaTeos10.latentheatMelting(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_latentheat_melting_f32`.
     *
     * C library function: `rm_teos10_latentheat_melting_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun latentheatMelting(sa: Float, p: Float): Float =
        JavaTeos10.latentheatMelting(sa, p)

    /**
     * Calls the C function `rm_teos10_sa_freezing_from_t`.
     *
     * C library function: `rm_teos10_sa_freezing_from_t`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFreezingFromT(t: Double, p: Double): Double =
        JavaTeos10.saFreezingFromT(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_sa_freezing_from_t_f32`.
     *
     * C library function: `rm_teos10_sa_freezing_from_t_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFreezingFromT(t: Float, p: Float): Float =
        JavaTeos10.saFreezingFromT(t, p)

    /**
     * Calls the C function `rm_teos10_melting_ice_sa_ct_ratio`.
     *
     * C library function: `rm_teos10_melting_ice_sa_ct_ratio`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceSaCtRatio(sa: Double, ct: Double, p: Double, tIh: Double): Double =
        JavaTeos10.meltingIceSaCtRatio(sa, ct, p, tIh)

    /**
     * Float form. Calls the C function `rm_teos10_melting_ice_sa_ct_ratio_f32`.
     *
     * C library function: `rm_teos10_melting_ice_sa_ct_ratio_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceSaCtRatio(sa: Float, ct: Float, p: Float, tIh: Float): Float =
        JavaTeos10.meltingIceSaCtRatio(sa, ct, p, tIh)

    /**
     * Calls the C function `rm_teos10_melting_ice_equilibrium_sa_ct_ratio`.
     *
     * C library function: `rm_teos10_melting_ice_equilibrium_sa_ct_ratio`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceEquilibriumSaCtRatio(sa: Double, p: Double): Double =
        JavaTeos10.meltingIceEquilibriumSaCtRatio(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32`.
     *
     * C library function: `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceEquilibriumSaCtRatio(sa: Float, p: Float): Float =
        JavaTeos10.meltingIceEquilibriumSaCtRatio(sa, p)

    /**
     * Calls the C function `rm_teos10_melting_ice_into_seawater`.
     *
     * C library function: `rm_teos10_melting_ice_into_seawater`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceIntoSeawater(sa: Double, ct: Double, p: Double, wIh: Double, tIh: Double): DoublePair =
        JavaTeos10.meltingIceIntoSeawater(sa, ct, p, wIh, tIh).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_melting_ice_into_seawater_f32`.
     *
     * C library function: `rm_teos10_melting_ice_into_seawater_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @param tIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceIntoSeawater(sa: Float, ct: Float, p: Float, wIh: Float, tIh: Float): FloatPair =
        JavaTeos10.meltingIceIntoSeawater(sa, ct, p, wIh, tIh).toKotlin()

    /**
     * Calls the C function `rm_teos10_ct_freezing_first_derivatives`.
     *
     * C library function: `rm_teos10_ct_freezing_first_derivatives`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezingFirstDerivatives(sa: Double, p: Double): DoublePair =
        JavaTeos10.ctFreezingFirstDerivatives(sa, p).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_ct_freezing_first_derivatives_f32`.
     *
     * C library function: `rm_teos10_ct_freezing_first_derivatives_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezingFirstDerivatives(sa: Float, p: Float): FloatPair =
        JavaTeos10.ctFreezingFirstDerivatives(sa, p).toKotlin()

    /**
     * Calls the C function `rm_teos10_sa_freezing_from_ct`.
     *
     * C library function: `rm_teos10_sa_freezing_from_ct`.
     *
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFreezingFromCt(ct: Double, p: Double): Double =
        JavaTeos10.saFreezingFromCt(ct, p)

    /**
     * Float form. Calls the C function `rm_teos10_sa_freezing_from_ct_f32`.
     *
     * C library function: `rm_teos10_sa_freezing_from_ct_f32`.
     *
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFreezingFromCt(ct: Float, p: Float): Float =
        JavaTeos10.saFreezingFromCt(ct, p)

    /**
     * Calls the C function `rm_teos10_frazil_ratios_adiabatic`.
     *
     * C library function: `rm_teos10_frazil_ratios_adiabatic`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilRatiosAdiabatic(sa: Double, p: Double, wIh: Double): DoubleTriple =
        JavaTeos10.frazilRatiosAdiabatic(sa, p, wIh).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_frazil_ratios_adiabatic_f32`.
     *
     * C library function: `rm_teos10_frazil_ratios_adiabatic_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param wIh input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilRatiosAdiabatic(sa: Float, p: Float, wIh: Float): FloatTriple =
        JavaTeos10.frazilRatiosAdiabatic(sa, p, wIh).toKotlin()

    /**
     * Calls the C function `rm_teos10_frazil_properties`.
     *
     * C library function: `rm_teos10_frazil_properties`.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilProperties(saBulk: Double, hBulk: Double, p: Double): DoubleTriple =
        JavaTeos10.frazilProperties(saBulk, hBulk, p).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_frazil_properties_f32`.
     *
     * C library function: `rm_teos10_frazil_properties_f32`.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilProperties(saBulk: Float, hBulk: Float, p: Float): FloatTriple =
        JavaTeos10.frazilProperties(saBulk, hBulk, p).toKotlin()

    /**
     * Calls the C function `rm_teos10_frazil_properties_potential`.
     *
     * C library function: `rm_teos10_frazil_properties_potential`.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hPotBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilPropertiesPotential(saBulk: Double, hPotBulk: Double, p: Double): DoubleTriple =
        JavaTeos10.frazilPropertiesPotential(saBulk, hPotBulk, p).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_frazil_properties_potential_f32`.
     *
     * C library function: `rm_teos10_frazil_properties_potential_f32`.
     *
     * @param saBulk input value of the C argument of the same name
     * @param hPotBulk input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilPropertiesPotential(saBulk: Float, hPotBulk: Float, p: Float): FloatTriple =
        JavaTeos10.frazilPropertiesPotential(saBulk, hPotBulk, p).toKotlin()

    /**
     * Calls the C function `rm_teos10_pressure_freezing_ct`.
     *
     * C library function: `rm_teos10_pressure_freezing_ct`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pressureFreezingCt(sa: Double, ct: Double): Double =
        JavaTeos10.pressureFreezingCt(sa, ct)

    /**
     * Float form. Calls the C function `rm_teos10_pressure_freezing_ct_f32`.
     *
     * C library function: `rm_teos10_pressure_freezing_ct_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pressureFreezingCt(sa: Float, ct: Float): Float =
        JavaTeos10.pressureFreezingCt(sa, ct)

    /**
     * Calls the C function `rm_teos10_pot_enthalpy_ice_freezing`.
     *
     * C library function: `rm_teos10_pot_enthalpy_ice_freezing`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun potEnthalpyIceFreezing(sa: Double, p: Double): Double =
        JavaTeos10.potEnthalpyIceFreezing(sa, p)

    /**
     * Float form. Calls the C function `rm_teos10_pot_enthalpy_ice_freezing_f32`.
     *
     * C library function: `rm_teos10_pot_enthalpy_ice_freezing_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun potEnthalpyIceFreezing(sa: Float, p: Float): Float =
        JavaTeos10.potEnthalpyIceFreezing(sa, p)

    /**
     * Calls the C function `rm_teos10_turner_angle`.
     *
     * C library function: `rm_teos10_turner_angle`.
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
    @JvmStatic
    fun turnerAngle(sa1: Double, ct1: Double, p1: Double, sa2: Double, ct2: Double, p2: Double): Double =
        JavaTeos10.turnerAngle(sa1, ct1, p1, sa2, ct2, p2)

    /**
     * Float form. Calls the C function `rm_teos10_turner_angle_f32`.
     *
     * C library function: `rm_teos10_turner_angle_f32`.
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
    @JvmStatic
    fun turnerAngle(sa1: Float, ct1: Float, p1: Float, sa2: Float, ct2: Float, p2: Float): Float =
        JavaTeos10.turnerAngle(sa1, ct1, p1, sa2, ct2, p2)

    /**
     * Calls the C function `rm_teos10_stability_ratio`.
     *
     * C library function: `rm_teos10_stability_ratio`.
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
    @JvmStatic
    fun stabilityRatio(sa1: Double, ct1: Double, p1: Double, sa2: Double, ct2: Double, p2: Double): Double =
        JavaTeos10.stabilityRatio(sa1, ct1, p1, sa2, ct2, p2)

    /**
     * Float form. Calls the C function `rm_teos10_stability_ratio_f32`.
     *
     * C library function: `rm_teos10_stability_ratio_f32`.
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
    @JvmStatic
    fun stabilityRatio(sa1: Float, ct1: Float, p1: Float, sa2: Float, ct2: Float, p2: Float): Float =
        JavaTeos10.stabilityRatio(sa1, ct1, p1, sa2, ct2, p2)

    /**
     * Calls the C function `rm_teos10_turner_profile`.
     *
     * C library function: `rm_teos10_turner_profile`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun turnerProfile(sa: DoubleArray, ct: DoubleArray, p: DoubleArray): TurnerProfile =
        JavaTeos10.turnerProfile(sa, ct, p).toKotlin()

    /**
     * Float form. Calls the C function `rm_teos10_turner_profile_f32`.
     *
     * C library function: `rm_teos10_turner_profile_f32`.
     *
     * @param sa input value of the C argument of the same name
     * @param ct input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the results
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun turnerProfile(sa: FloatArray, ct: FloatArray, p: FloatArray): FloatTurnerProfile =
        JavaTeos10.turnerProfile(sa, ct, p).toKotlin()

    /**
     * Calls the C function `rm_teos10_grav`.
     *
     * C library function: `rm_teos10_grav`.
     *
     * @param lat input value of the C argument of the same name
     * @param z input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun grav(lat: Double, z: Double): Double =
        JavaTeos10.grav(lat, z)

    /**
     * Float form. Calls the C function `rm_teos10_grav_f32`.
     *
     * C library function: `rm_teos10_grav_f32`.
     *
     * @param lat input value of the C argument of the same name
     * @param z input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun grav(lat: Float, z: Float): Float =
        JavaTeos10.grav(lat, z)

    /**
     * Calls the C function `rm_teos10_entropy_ice`.
     *
     * C library function: `rm_teos10_entropy_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyIce(t: Double, p: Double): Double =
        JavaTeos10.entropyIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_entropy_ice_f32`.
     *
     * C library function: `rm_teos10_entropy_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyIce(t: Float, p: Float): Float =
        JavaTeos10.entropyIce(t, p)

    /**
     * Calls the C function `rm_teos10_enthalpy_ice`.
     *
     * C library function: `rm_teos10_enthalpy_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpyIce(t: Double, p: Double): Double =
        JavaTeos10.enthalpyIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_enthalpy_ice_f32`.
     *
     * C library function: `rm_teos10_enthalpy_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpyIce(t: Float, p: Float): Float =
        JavaTeos10.enthalpyIce(t, p)

    /**
     * Calls the C function `rm_teos10_internal_energy_ice`.
     *
     * C library function: `rm_teos10_internal_energy_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergyIce(t: Double, p: Double): Double =
        JavaTeos10.internalEnergyIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_internal_energy_ice_f32`.
     *
     * C library function: `rm_teos10_internal_energy_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergyIce(t: Float, p: Float): Float =
        JavaTeos10.internalEnergyIce(t, p)

    /**
     * Calls the C function `rm_teos10_cp_ice`.
     *
     * C library function: `rm_teos10_cp_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun cpIce(t: Double, p: Double): Double =
        JavaTeos10.cpIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_cp_ice_f32`.
     *
     * C library function: `rm_teos10_cp_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun cpIce(t: Float, p: Float): Float =
        JavaTeos10.cpIce(t, p)

    /**
     * Calls the C function `rm_teos10_specvol_ice`.
     *
     * C library function: `rm_teos10_specvol_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolIce(t: Double, p: Double): Double =
        JavaTeos10.specvolIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_specvol_ice_f32`.
     *
     * C library function: `rm_teos10_specvol_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolIce(t: Float, p: Float): Float =
        JavaTeos10.specvolIce(t, p)

    /**
     * Calls the C function `rm_teos10_alpha_wrt_t_ice`.
     *
     * C library function: `rm_teos10_alpha_wrt_t_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaWrtTIce(t: Double, p: Double): Double =
        JavaTeos10.alphaWrtTIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_alpha_wrt_t_ice_f32`.
     *
     * C library function: `rm_teos10_alpha_wrt_t_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaWrtTIce(t: Float, p: Float): Float =
        JavaTeos10.alphaWrtTIce(t, p)

    /**
     * Calls the C function `rm_teos10_kappa_t_ice`.
     *
     * C library function: `rm_teos10_kappa_t_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaTIce(t: Double, p: Double): Double =
        JavaTeos10.kappaTIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_kappa_t_ice_f32`.
     *
     * C library function: `rm_teos10_kappa_t_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaTIce(t: Float, p: Float): Float =
        JavaTeos10.kappaTIce(t, p)

    /**
     * Calls the C function `rm_teos10_pt0_from_t_ice`.
     *
     * C library function: `rm_teos10_pt0_from_t_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pt0FromTIce(t: Double, p: Double): Double =
        JavaTeos10.pt0FromTIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_pt0_from_t_ice_f32`.
     *
     * C library function: `rm_teos10_pt0_from_t_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pt0FromTIce(t: Float, p: Float): Float =
        JavaTeos10.pt0FromTIce(t, p)

    /**
     * Calls the C function `rm_teos10_kappa_ice`.
     *
     * C library function: `rm_teos10_kappa_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaIce(t: Double, p: Double): Double =
        JavaTeos10.kappaIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_kappa_ice_f32`.
     *
     * C library function: `rm_teos10_kappa_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaIce(t: Float, p: Float): Float =
        JavaTeos10.kappaIce(t, p)

    /**
     * Calls the C function `rm_teos10_sound_speed_ice`.
     *
     * C library function: `rm_teos10_sound_speed_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeedIce(t: Double, p: Double): Double =
        JavaTeos10.soundSpeedIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_sound_speed_ice_f32`.
     *
     * C library function: `rm_teos10_sound_speed_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeedIce(t: Float, p: Float): Float =
        JavaTeos10.soundSpeedIce(t, p)

    /**
     * Calls the C function `rm_teos10_adiabatic_lapse_rate_ice`.
     *
     * C library function: `rm_teos10_adiabatic_lapse_rate_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun adiabaticLapseRateIce(t: Double, p: Double): Double =
        JavaTeos10.adiabaticLapseRateIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_adiabatic_lapse_rate_ice_f32`.
     *
     * C library function: `rm_teos10_adiabatic_lapse_rate_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun adiabaticLapseRateIce(t: Float, p: Float): Float =
        JavaTeos10.adiabaticLapseRateIce(t, p)

    /**
     * Calls the C function `rm_teos10_pressure_coefficient_ice`.
     *
     * C library function: `rm_teos10_pressure_coefficient_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pressureCoefficientIce(t: Double, p: Double): Double =
        JavaTeos10.pressureCoefficientIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_pressure_coefficient_ice_f32`.
     *
     * C library function: `rm_teos10_pressure_coefficient_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pressureCoefficientIce(t: Float, p: Float): Float =
        JavaTeos10.pressureCoefficientIce(t, p)

    /**
     * Calls the C function `rm_teos10_helmholtz_energy_ice`.
     *
     * C library function: `rm_teos10_helmholtz_energy_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun helmholtzEnergyIce(t: Double, p: Double): Double =
        JavaTeos10.helmholtzEnergyIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_helmholtz_energy_ice_f32`.
     *
     * C library function: `rm_teos10_helmholtz_energy_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun helmholtzEnergyIce(t: Float, p: Float): Float =
        JavaTeos10.helmholtzEnergyIce(t, p)

    /**
     * Calls the C function `rm_teos10_chem_potential_water_ice`.
     *
     * C library function: `rm_teos10_chem_potential_water_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialWaterIce(t: Double, p: Double): Double =
        JavaTeos10.chemPotentialWaterIce(t, p)

    /**
     * Float form. Calls the C function `rm_teos10_chem_potential_water_ice_f32`.
     *
     * C library function: `rm_teos10_chem_potential_water_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialWaterIce(t: Float, p: Float): Float =
        JavaTeos10.chemPotentialWaterIce(t, p)

    /**
     * Calls the C function `rm_teos10_pt_from_t_ice`.
     *
     * C library function: `rm_teos10_pt_from_t_ice`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromTIce(t: Double, p: Double, pRef: Double = 0.0): Double =
        JavaTeos10.ptFromTIce(t, p, pRef)

    /**
     * Float form. Calls the C function `rm_teos10_pt_from_t_ice_f32`.
     *
     * C library function: `rm_teos10_pt_from_t_ice_f32`.
     *
     * @param t input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @param pRef input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromTIce(t: Float, p: Float, pRef: Float = 0.0f): Float =
        JavaTeos10.ptFromTIce(t, p, pRef)

    /**
     * Calls the C function `rm_teos10_t_from_pt0_ice`.
     *
     * C library function: `rm_teos10_t_from_pt0_ice`.
     *
     * @param pt0 input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFromPt0Ice(pt0: Double, p: Double): Double =
        JavaTeos10.tFromPt0Ice(pt0, p)

    /**
     * Float form. Calls the C function `rm_teos10_t_from_pt0_ice_f32`.
     *
     * C library function: `rm_teos10_t_from_pt0_ice_f32`.
     *
     * @param pt0 input value of the C argument of the same name
     * @param p input value of the C argument of the same name
     * @return the result
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFromPt0Ice(pt0: Float, p: Float): Float =
        JavaTeos10.tFromPt0Ice(pt0, p)

    /**
     * Measured form of [adiabaticLapseRateIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_adiabatic_lapse_rate_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun adiabaticLapseRateIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.adiabaticLapseRateIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [alpha]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_alpha_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alpha(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.alpha(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [alphaOnBeta]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_alpha_on_beta_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaOnBeta(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.alphaOnBeta(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [alphaWrtT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_alpha_wrt_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaWrtT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.alphaWrtT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [alphaWrtTIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_alpha_wrt_t_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun alphaWrtTIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.alphaWrtTIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [beta]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_beta_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun beta(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.beta(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [betaConstT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_beta_const_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun betaConstT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.betaConstT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [chemPotentialRelativeT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_chem_potential_relative_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialRelativeT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.chemPotentialRelativeT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [chemPotentialWaterIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_chem_potential_water_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialWaterIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.chemPotentialWaterIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [chemPotentialWaterT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_chem_potential_water_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun chemPotentialWaterT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.chemPotentialWaterT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [coriolis]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_coriolis_u`.
     *
     * @param lat the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun coriolis(lat: Measured): Uncertain =
        JavaTeos10.coriolis(lat.toJava()).toKotlin()

    /**
     * Measured form of [cpIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_cp_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun cpIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.cpIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [cpT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_cp_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun cpT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.cpT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [ctFirstDerivatives]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_first_derivatives_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFirstDerivatives(sa: Measured, pt: Measured): List<Uncertain> =
        JavaTeos10.ctFirstDerivatives(sa.toJava(), pt.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [ctFirstDerivativesWrtT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_first_derivatives_wrt_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFirstDerivativesWrtT(sa: Measured, t: Measured, p: Measured): List<Uncertain> =
        JavaTeos10.ctFirstDerivativesWrtT(sa.toJava(), t.toJava(), p.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [ctFreezing]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_freezing_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezing(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.ctFreezing(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [ctFreezingAir]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_freezing_air_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param saturationFraction the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezingAir(sa: Measured, p: Measured, saturationFraction: Measured = Measured(1.0)): Uncertain =
        JavaTeos10.ctFreezingAir(sa.toJava(), p.toJava(), saturationFraction.toJava()).toKotlin()

    /**
     * Measured form of [ctFreezingFirstDerivatives]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_freezing_first_derivatives_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFreezingFirstDerivatives(sa: Measured, p: Measured): List<Uncertain> =
        JavaTeos10.ctFreezingFirstDerivatives(sa.toJava(), p.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [ctFromEnthalpy]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_from_enthalpy_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param h the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromEnthalpy(sa: Measured, h: Measured, p: Measured): Uncertain =
        JavaTeos10.ctFromEnthalpy(sa.toJava(), h.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [ctFromEntropy]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_from_entropy_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param entropy the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromEntropy(sa: Measured, entropy: Measured): Uncertain =
        JavaTeos10.ctFromEntropy(sa.toJava(), entropy.toJava()).toKotlin()

    /**
     * Measured form of [ctFromPt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_from_pt_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromPt(sa: Measured, pt: Measured): Uncertain =
        JavaTeos10.ctFromPt(sa.toJava(), pt.toJava()).toKotlin()

    /**
     * Measured form of [ctFromT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_from_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctFromT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.ctFromT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [ctMaxdensity]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_ct_maxdensity_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ctMaxdensity(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.ctMaxdensity(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [dilutionCoefficientT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_dilution_coefficient_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun dilutionCoefficientT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.dilutionCoefficientT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [dynamicEnthalpy]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_dynamic_enthalpy_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun dynamicEnthalpy(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.dynamicEnthalpy(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [enthalpy]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_enthalpy_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpy(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.enthalpy(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [enthalpyIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_enthalpy_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpyIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.enthalpyIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [enthalpyT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_enthalpy_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun enthalpyT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.enthalpyT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [entropyFromCt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_entropy_from_ct_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyFromCt(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.entropyFromCt(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [entropyFromPt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_entropy_from_pt_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyFromPt(sa: Measured, pt: Measured): Uncertain =
        JavaTeos10.entropyFromPt(sa.toJava(), pt.toJava()).toKotlin()

    /**
     * Measured form of [entropyIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_entropy_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.entropyIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [entropyT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_entropy_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun entropyT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.entropyT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [frazilProperties]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_frazil_properties_u`.
     *
     * @param saBulk the measured input of the C argument of the same name
     * @param hBulk the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilProperties(saBulk: Measured, hBulk: Measured, p: Measured): List<Uncertain> =
        JavaTeos10.frazilProperties(saBulk.toJava(), hBulk.toJava(), p.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [frazilPropertiesPotential]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_frazil_properties_potential_u`.
     *
     * @param saBulk the measured input of the C argument of the same name
     * @param hPotBulk the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilPropertiesPotential(saBulk: Measured, hPotBulk: Measured, p: Measured): List<Uncertain> =
        JavaTeos10.frazilPropertiesPotential(saBulk.toJava(), hPotBulk.toJava(), p.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [frazilRatiosAdiabatic]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_frazil_ratios_adiabatic_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param wIh the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun frazilRatiosAdiabatic(sa: Measured, p: Measured, wIh: Measured): List<Uncertain> =
        JavaTeos10.frazilRatiosAdiabatic(sa.toJava(), p.toJava(), wIh.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [geostrophicVelocity]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_geostrophic_velocity_u`.
     *
     * @param strfA the measured input of the C argument of the same name
     * @param strfB the measured input of the C argument of the same name
     * @param distance the measured input of the C argument of the same name
     * @param lat the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun geostrophicVelocity(strfA: Measured, strfB: Measured, distance: Measured, lat: Measured): Uncertain =
        JavaTeos10.geostrophicVelocity(strfA.toJava(), strfB.toJava(), distance.toJava(), lat.toJava()).toKotlin()

    /**
     * Measured form of [gibbs]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_gibbs_u`.
     *
     * @param ns derivative order, as in the plain method
     * @param nt derivative order, as in the plain method
     * @param np derivative order, as in the plain method
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun gibbs(ns: Int, nt: Int, np: Int, sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.gibbs(ns, nt, np, sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [gibbsIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_gibbs_ice_u`.
     *
     * @param nt derivative order, as in the plain method
     * @param np derivative order, as in the plain method
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun gibbsIce(nt: Int, np: Int, t: Measured, p: Measured): Uncertain =
        JavaTeos10.gibbsIce(nt, np, t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [grav]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_grav_u`.
     *
     * @param lat the measured input of the C argument of the same name
     * @param z the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun grav(lat: Measured, z: Measured): Uncertain =
        JavaTeos10.grav(lat.toJava(), z.toJava()).toKotlin()

    /**
     * Measured form of [helmholtzEnergyIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_helmholtz_energy_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun helmholtzEnergyIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.helmholtzEnergyIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [internalEnergy]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_internal_energy_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergy(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.internalEnergy(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [internalEnergyIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_internal_energy_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergyIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.internalEnergyIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [internalEnergyT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_internal_energy_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun internalEnergyT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.internalEnergyT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [kappa]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_kappa_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappa(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.kappa(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [kappaConstT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_kappa_const_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaConstT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.kappaConstT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [kappaIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_kappa_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.kappaIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [kappaT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_kappa_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.kappaT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [kappaTIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_kappa_t_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun kappaTIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.kappaTIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [latentheatMelting]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_latentheat_melting_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun latentheatMelting(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.latentheatMelting(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [meltingIceEquilibriumSaCtRatio]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceEquilibriumSaCtRatio(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.meltingIceEquilibriumSaCtRatio(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [meltingIceIntoSeawater]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_melting_ice_into_seawater_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param wIh the measured input of the C argument of the same name
     * @param tIh the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceIntoSeawater(sa: Measured, ct: Measured, p: Measured, wIh: Measured, tIh: Measured): List<Uncertain> =
        JavaTeos10.meltingIceIntoSeawater(sa.toJava(), ct.toJava(), p.toJava(), wIh.toJava(), tIh.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [meltingIceSaCtRatio]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_melting_ice_sa_ct_ratio_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param tIh the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun meltingIceSaCtRatio(sa: Measured, ct: Measured, p: Measured, tIh: Measured): Uncertain =
        JavaTeos10.meltingIceSaCtRatio(sa.toJava(), ct.toJava(), p.toJava(), tIh.toJava()).toKotlin()

    /**
     * Measured form of [nSquared]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_n_squared_u`.
     *
     * @param sa1 the measured input of the C argument of the same name
     * @param ct1 the measured input of the C argument of the same name
     * @param p1 the measured input of the C argument of the same name
     * @param sa2 the measured input of the C argument of the same name
     * @param ct2 the measured input of the C argument of the same name
     * @param p2 the measured input of the C argument of the same name
     * @param grav the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun nSquared(sa1: Measured, ct1: Measured, p1: Measured, sa2: Measured, ct2: Measured, p2: Measured, grav: Measured): Uncertain =
        JavaTeos10.nSquared(sa1.toJava(), ct1.toJava(), p1.toJava(), sa2.toJava(), ct2.toJava(), p2.toJava(), grav.toJava()).toKotlin()

    /**
     * Measured form of [potEnthalpyFromPt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pot_enthalpy_from_pt_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param pt the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun potEnthalpyFromPt(sa: Measured, pt: Measured): Uncertain =
        JavaTeos10.potEnthalpyFromPt(sa.toJava(), pt.toJava()).toKotlin()

    /**
     * Measured form of [potEnthalpyIceFreezing]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pot_enthalpy_ice_freezing_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun potEnthalpyIceFreezing(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.potEnthalpyIceFreezing(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [pressureCoefficientIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pressure_coefficient_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pressureCoefficientIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.pressureCoefficientIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [pressureFreezingCt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pressure_freezing_ct_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pressureFreezingCt(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.pressureFreezingCt(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [pt0FromT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt0_from_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pt0FromT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.pt0FromT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [pt0FromTIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt0_from_t_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun pt0FromTIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.pt0FromTIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [ptFirstDerivatives]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt_first_derivatives_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the results in the order of the plain record, each with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFirstDerivatives(sa: Measured, ct: Measured): List<Uncertain> =
        JavaTeos10.ptFirstDerivatives(sa.toJava(), ct.toJava()).map { it.toKotlin() }

    /**
     * Measured form of [ptFromCt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt_from_ct_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromCt(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.ptFromCt(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [ptFromEntropy]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt_from_entropy_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param entropy the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromEntropy(sa: Measured, entropy: Measured): Uncertain =
        JavaTeos10.ptFromEntropy(sa.toJava(), entropy.toJava()).toKotlin()

    /**
     * Measured form of [ptFromT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt_from_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param pRef the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromT(sa: Measured, t: Measured, p: Measured, pRef: Measured = Measured(0.0)): Uncertain =
        JavaTeos10.ptFromT(sa.toJava(), t.toJava(), p.toJava(), pRef.toJava()).toKotlin()

    /**
     * Measured form of [ptFromTIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_pt_from_t_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param pRef the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun ptFromTIce(t: Measured, p: Measured, pRef: Measured = Measured(0.0)): Uncertain =
        JavaTeos10.ptFromTIce(t.toJava(), p.toJava(), pRef.toJava()).toKotlin()

    /**
     * Measured form of [rho]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_rho_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rho(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.rho(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [rhoIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_rho_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.rhoIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [rhoT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_rho_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.rhoT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [saFreezingFromCt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sa_freezing_from_ct_u`.
     *
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFreezingFromCt(ct: Measured, p: Measured): Uncertain =
        JavaTeos10.saFreezingFromCt(ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [saFreezingFromT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sa_freezing_from_t_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFreezingFromT(t: Measured, p: Measured): Uncertain =
        JavaTeos10.saFreezingFromT(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [saFromRho]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sa_from_rho_u`.
     *
     * @param rho the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFromRho(rho: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.saFromRho(rho.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [saFromSp]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sa_from_sp_u`.
     *
     * @param sp the measured input of the C argument of the same name
     * @param deltaSa the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun saFromSp(sp: Measured, deltaSa: Measured = Measured(0.0)): Uncertain =
        JavaTeos10.saFromSp(sp.toJava(), deltaSa.toJava()).toKotlin()

    /**
     * Measured form of [sigma0]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sigma0_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma0(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.sigma0(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [sigma1]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sigma1_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma1(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.sigma1(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [sigma2]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sigma2_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma2(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.sigma2(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [sigma3]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sigma3_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma3(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.sigma3(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [sigma4]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sigma4_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun sigma4(sa: Measured, ct: Measured): Uncertain =
        JavaTeos10.sigma4(sa.toJava(), ct.toJava()).toKotlin()

    /**
     * Measured form of [soundSpeed]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sound_speed_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeed(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.soundSpeed(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [soundSpeedIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sound_speed_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeedIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.soundSpeedIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [soundSpeedT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sound_speed_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun soundSpeedT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.soundSpeedT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [spFromSa]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sp_from_sa_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param deltaSa the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun spFromSa(sa: Measured, deltaSa: Measured = Measured(0.0)): Uncertain =
        JavaTeos10.spFromSa(sa.toJava(), deltaSa.toJava()).toKotlin()

    /**
     * Measured form of [spFromSr]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sp_from_sr_u`.
     *
     * @param sr the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun spFromSr(sr: Measured): Uncertain =
        JavaTeos10.spFromSr(sr.toJava()).toKotlin()

    /**
     * Measured form of [specvol]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_specvol_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvol(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.specvol(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [specvolAnomStandard]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_specvol_anom_standard_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolAnomStandard(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.specvolAnomStandard(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [specvolIce]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_specvol_ice_u`.
     *
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolIce(t: Measured, p: Measured): Uncertain =
        JavaTeos10.specvolIce(t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [specvolT]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_specvol_t_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param t the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun specvolT(sa: Measured, t: Measured, p: Measured): Uncertain =
        JavaTeos10.specvolT(sa.toJava(), t.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [srFromSp]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_sr_from_sp_u`.
     *
     * @param sp the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun srFromSp(sp: Measured): Uncertain =
        JavaTeos10.srFromSp(sp.toJava()).toKotlin()

    /**
     * Measured form of [stabilityRatio]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_stability_ratio_u`.
     *
     * @param sa1 the measured input of the C argument of the same name
     * @param ct1 the measured input of the C argument of the same name
     * @param p1 the measured input of the C argument of the same name
     * @param sa2 the measured input of the C argument of the same name
     * @param ct2 the measured input of the C argument of the same name
     * @param p2 the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun stabilityRatio(sa1: Measured, ct1: Measured, p1: Measured, sa2: Measured, ct2: Measured, p2: Measured): Uncertain =
        JavaTeos10.stabilityRatio(sa1.toJava(), ct1.toJava(), p1.toJava(), sa2.toJava(), ct2.toJava(), p2.toJava()).toKotlin()

    /**
     * Measured form of [tFreezing]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_t_freezing_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezing(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.tFreezing(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [tFreezingAir]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_t_freezing_air_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @param saturationFraction the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingAir(sa: Measured, p: Measured, saturationFraction: Measured = Measured(1.0)): Uncertain =
        JavaTeos10.tFreezingAir(sa.toJava(), p.toJava(), saturationFraction.toJava()).toKotlin()

    /**
     * Measured form of [tFreezingDp]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_t_freezing_dp_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingDp(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.tFreezingDp(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [tFreezingDsa]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_t_freezing_dsa_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFreezingDsa(sa: Measured, p: Measured): Uncertain =
        JavaTeos10.tFreezingDsa(sa.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [tFromCt]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_t_from_ct_u`.
     *
     * @param sa the measured input of the C argument of the same name
     * @param ct the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFromCt(sa: Measured, ct: Measured, p: Measured): Uncertain =
        JavaTeos10.tFromCt(sa.toJava(), ct.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [tFromPt0Ice]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_t_from_pt0_ice_u`.
     *
     * @param pt0 the measured input of the C argument of the same name
     * @param p the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun tFromPt0Ice(pt0: Measured, p: Measured): Uncertain =
        JavaTeos10.tFromPt0Ice(pt0.toJava(), p.toJava()).toKotlin()

    /**
     * Measured form of [turnerAngle]: one Measured for each real input, in the order of the plain method. The value has the bits of the plain result.
     *
     * C library function: `rm_teos10_turner_angle_u`.
     *
     * @param sa1 the measured input of the C argument of the same name
     * @param ct1 the measured input of the C argument of the same name
     * @param p1 the measured input of the C argument of the same name
     * @param sa2 the measured input of the C argument of the same name
     * @param ct2 the measured input of the C argument of the same name
     * @param p2 the measured input of the C argument of the same name
     * @return the result with its standard deviation, gradient and warnings
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun turnerAngle(sa1: Measured, ct1: Measured, p1: Measured, sa2: Measured, ct2: Measured, p2: Measured): Uncertain =
        JavaTeos10.turnerAngle(sa1.toJava(), ct1.toJava(), p1.toJava(), sa2.toJava(), ct2.toJava(), p2.toJava()).toKotlin()

    /**
     * Propagates the standard deviations of a seawater density calculation.
     *
     * C library function: `rm_teos10_rho_t_propagate`.
     *
     * @param value the values of the inputs
     * @param stdDev the standard deviations
     * @param corr the correlation matrix of the inputs
     * @return the result with its standard deviation
     * @throws Teos10Exception when the library rejects the input
     */
    @JvmStatic
    fun rhoTPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>): Uncertain =
        JavaPropagate.rhoTPropagate(value, stdDev, corr).toKotlin()
}
