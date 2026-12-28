<?php
// DO NOT EDIT: made by tools/gen_php.py from the headers in capi/include.
declare(strict_types=1);

namespace RiceMath\Teos10;

/** Static methods over the C library: one for each function. */
final class Teos10
{
    /** Calls rm_teos10_sr_from_sp. */
    public static function srFromSp(float $sp): float
    {
        return Native::call('rm_teos10_sr_from_sp', 'double', [$sp], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sr_from_sp_f32. */
    public static function srFromSpF32(float $sp): float
    {
        return Native::call('rm_teos10_sr_from_sp_f32', 'float', [$sp], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sp_from_sr. */
    public static function spFromSr(float $sr): float
    {
        return Native::call('rm_teos10_sp_from_sr', 'double', [$sr], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sp_from_sr_f32. */
    public static function spFromSrF32(float $sr): float
    {
        return Native::call('rm_teos10_sp_from_sr_f32', 'float', [$sr], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_from_sp. */
    public static function saFromSp(float $sp, float $delta_sa): float
    {
        return Native::call('rm_teos10_sa_from_sp', 'double', [$sp, $delta_sa], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_from_sp_f32. */
    public static function saFromSpF32(float $sp, float $delta_sa): float
    {
        return Native::call('rm_teos10_sa_from_sp_f32', 'float', [$sp, $delta_sa], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sp_from_sa. */
    public static function spFromSa(float $sa, float $delta_sa): float
    {
        return Native::call('rm_teos10_sp_from_sa', 'double', [$sa, $delta_sa], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sp_from_sa_f32. */
    public static function spFromSaF32(float $sa, float $delta_sa): float
    {
        return Native::call('rm_teos10_sp_from_sa_f32', 'float', [$sa, $delta_sa], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_t. */
    public static function ptFromT(float $sa, float $t, float $p, float $p_ref): float
    {
        return Native::call('rm_teos10_pt_from_t', 'double', [$sa, $t, $p, $p_ref], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_t_f32. */
    public static function ptFromTF32(float $sa, float $t, float $p, float $p_ref): float
    {
        return Native::call('rm_teos10_pt_from_t_f32', 'float', [$sa, $t, $p, $p_ref], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt0_from_t. */
    public static function pt0FromT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_pt0_from_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt0_from_t_f32. */
    public static function pt0FromTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_pt0_from_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_rho_t. */
    public static function rhoT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_rho_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_rho_t_f32. */
    public static function rhoTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_rho_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_t. */
    public static function specvolT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_specvol_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_t_f32. */
    public static function specvolTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_specvol_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_wrt_t. */
    public static function alphaWrtT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_alpha_wrt_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_wrt_t_f32. */
    public static function alphaWrtTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_alpha_wrt_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_beta_const_t. */
    public static function betaConstT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_beta_const_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_beta_const_t_f32. */
    public static function betaConstTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_beta_const_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_t. */
    public static function kappaT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_t_f32. */
    public static function kappaTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_const_t. */
    public static function kappaConstT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_const_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_const_t_f32. */
    public static function kappaConstTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_const_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sound_speed_t. */
    public static function soundSpeedT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_sound_speed_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sound_speed_t_f32. */
    public static function soundSpeedTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_sound_speed_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_gibbs. */
    public static function gibbs(int $ns, int $nt, int $np, float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_gibbs', 'double', [$ns, $nt, $np, $sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_gibbs_f32. */
    public static function gibbsF32(int $ns, int $nt, int $np, float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_gibbs_f32', 'float', [$ns, $nt, $np, $sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pot_enthalpy_from_pt. */
    public static function potEnthalpyFromPt(float $sa, float $pt): float
    {
        return Native::call('rm_teos10_pot_enthalpy_from_pt', 'double', [$sa, $pt], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pot_enthalpy_from_pt_f32. */
    public static function potEnthalpyFromPtF32(float $sa, float $pt): float
    {
        return Native::call('rm_teos10_pot_enthalpy_from_pt_f32', 'float', [$sa, $pt], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_pt. */
    public static function ctFromPt(float $sa, float $pt): float
    {
        return Native::call('rm_teos10_ct_from_pt', 'double', [$sa, $pt], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_pt_f32. */
    public static function ctFromPtF32(float $sa, float $pt): float
    {
        return Native::call('rm_teos10_ct_from_pt_f32', 'float', [$sa, $pt], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_ct. */
    public static function ptFromCt(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_pt_from_ct', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_ct_f32. */
    public static function ptFromCtF32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_pt_from_ct_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_t. */
    public static function ctFromT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_ct_from_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_t_f32. */
    public static function ctFromTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_ct_from_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_from_ct. */
    public static function tFromCt(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_t_from_ct', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_from_ct_f32. */
    public static function tFromCtF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_t_from_ct_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_rho. */
    public static function rho(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_rho', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_rho_f32. */
    public static function rhoF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_rho_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol. */
    public static function specvol(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_specvol', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_f32. */
    public static function specvolF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_specvol_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha. */
    public static function alpha(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_alpha', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_f32. */
    public static function alphaF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_alpha_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_beta. */
    public static function beta(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_beta', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_beta_f32. */
    public static function betaF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_beta_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sound_speed. */
    public static function soundSpeed(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_sound_speed', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sound_speed_f32. */
    public static function soundSpeedF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_sound_speed_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma0. */
    public static function sigma0(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma0', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma0_f32. */
    public static function sigma0F32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma0_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_t. */
    public static function entropyT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_entropy_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_t_f32. */
    public static function entropyTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_entropy_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_enthalpy_t. */
    public static function enthalpyT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_enthalpy_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_enthalpy_t_f32. */
    public static function enthalpyTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_enthalpy_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_internal_energy_t. */
    public static function internalEnergyT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_internal_energy_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_internal_energy_t_f32. */
    public static function internalEnergyTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_internal_energy_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_cp_t. */
    public static function cpT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_cp_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_cp_t_f32. */
    public static function cpTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_cp_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_chem_potential_water_t. */
    public static function chemPotentialWaterT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_chem_potential_water_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_chem_potential_water_t_f32. */
    public static function chemPotentialWaterTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_chem_potential_water_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_chem_potential_relative_t. */
    public static function chemPotentialRelativeT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_chem_potential_relative_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_chem_potential_relative_t_f32. */
    public static function chemPotentialRelativeTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_chem_potential_relative_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_dilution_coefficient_t. */
    public static function dilutionCoefficientT(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_dilution_coefficient_t', 'double', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_dilution_coefficient_t_f32. */
    public static function dilutionCoefficientTF32(float $sa, float $t, float $p): float
    {
        return Native::call('rm_teos10_dilution_coefficient_t_f32', 'float', [$sa, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing. */
    public static function tFreezing(float $sa, float $p): float
    {
        return Native::call('rm_teos10_t_freezing', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_f32. */
    public static function tFreezingF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_t_freezing_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_freezing. */
    public static function ctFreezing(float $sa, float $p): float
    {
        return Native::call('rm_teos10_ct_freezing', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_freezing_f32. */
    public static function ctFreezingF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_ct_freezing_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_rho_ice. */
    public static function rhoIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_rho_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_rho_ice_f32. */
    public static function rhoIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_rho_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_n_squared. */
    public static function nSquared(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2, float $grav): float
    {
        return Native::call('rm_teos10_n_squared', 'double', [$sa1, $ct1, $p1, $sa2, $ct2, $p2, $grav], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_n_squared_f32. */
    public static function nSquaredF32(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2, float $grav): float
    {
        return Native::call('rm_teos10_n_squared_f32', 'float', [$sa1, $ct1, $p1, $sa2, $ct2, $p2, $grav], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_gibbs_ice. */
    public static function gibbsIce(int $nt, int $np, float $t, float $p): float
    {
        return Native::call('rm_teos10_gibbs_ice', 'double', [$nt, $np, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_gibbs_ice_f32. */
    public static function gibbsIceF32(int $nt, int $np, float $t, float $p): float
    {
        return Native::call('rm_teos10_gibbs_ice_f32', 'float', [$nt, $np, $t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_n_squared_profile. */
    public static function nSquaredProfile(array $sa, array $ct, array $p, float $grav): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_n_squared_profile', 'double', [$sa, $ct, $p, $n, $grav], ['n2' => max($n - 1, 0), 'p_mid' => max($n - 1, 0)]);
    }

    /** Calls rm_teos10_n_squared_profile_f32. */
    public static function nSquaredProfileF32(array $sa, array $ct, array $p, float $grav): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_n_squared_profile_f32', 'float', [$sa, $ct, $p, $n, $grav], ['n2' => max($n - 1, 0), 'p_mid' => max($n - 1, 0)]);
    }

    /** Calls rm_teos10_coriolis. */
    public static function coriolis(float $lat): float
    {
        return Native::call('rm_teos10_coriolis', 'double', [$lat], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_coriolis_f32. */
    public static function coriolisF32(float $lat): float
    {
        return Native::call('rm_teos10_coriolis_f32', 'float', [$lat], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_geostrophic_velocity. */
    public static function geostrophicVelocity(float $strf_a, float $strf_b, float $distance, float $lat): float
    {
        return Native::call('rm_teos10_geostrophic_velocity', 'double', [$strf_a, $strf_b, $distance, $lat], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_geostrophic_velocity_f32. */
    public static function geostrophicVelocityF32(float $strf_a, float $strf_b, float $distance, float $lat): float
    {
        return Native::call('rm_teos10_geostrophic_velocity_f32', 'float', [$strf_a, $strf_b, $distance, $lat], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_geo_strf_dyn_height_trapz. */
    public static function geoStrfDynHeightTrapz(array $sa, array $ct, array $p, float $p_ref): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_geo_strf_dyn_height_trapz', 'double', [$sa, $ct, $p, $n, $p_ref], ['out' => $n])['out'];
    }

    /** Calls rm_teos10_geo_strf_dyn_height_trapz_f32. */
    public static function geoStrfDynHeightTrapzF32(array $sa, array $ct, array $p, float $p_ref): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_geo_strf_dyn_height_trapz_f32', 'float', [$sa, $ct, $p, $n, $p_ref], ['out' => $n])['out'];
    }

    /** Calls rm_teos10_geo_strf_montgomery_trapz. */
    public static function geoStrfMontgomeryTrapz(array $sa, array $ct, array $p, float $p_ref): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_geo_strf_montgomery_trapz', 'double', [$sa, $ct, $p, $n, $p_ref], ['out' => $n])['out'];
    }

    /** Calls rm_teos10_geo_strf_montgomery_trapz_f32. */
    public static function geoStrfMontgomeryTrapzF32(array $sa, array $ct, array $p, float $p_ref): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_geo_strf_montgomery_trapz_f32', 'float', [$sa, $ct, $p, $n, $p_ref], ['out' => $n])['out'];
    }

    /** Calls rm_teos10_entropy_from_pt. */
    public static function entropyFromPt(float $sa, float $pt): float
    {
        return Native::call('rm_teos10_entropy_from_pt', 'double', [$sa, $pt], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_from_pt_f32. */
    public static function entropyFromPtF32(float $sa, float $pt): float
    {
        return Native::call('rm_teos10_entropy_from_pt_f32', 'float', [$sa, $pt], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_entropy. */
    public static function ptFromEntropy(float $sa, float $entropy): float
    {
        return Native::call('rm_teos10_pt_from_entropy', 'double', [$sa, $entropy], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_entropy_f32. */
    public static function ptFromEntropyF32(float $sa, float $entropy): float
    {
        return Native::call('rm_teos10_pt_from_entropy_f32', 'float', [$sa, $entropy], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_from_ct. */
    public static function entropyFromCt(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_entropy_from_ct', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_from_ct_f32. */
    public static function entropyFromCtF32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_entropy_from_ct_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_entropy. */
    public static function ctFromEntropy(float $sa, float $entropy): float
    {
        return Native::call('rm_teos10_ct_from_entropy', 'double', [$sa, $entropy], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_entropy_f32. */
    public static function ctFromEntropyF32(float $sa, float $entropy): float
    {
        return Native::call('rm_teos10_ct_from_entropy_f32', 'float', [$sa, $entropy], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_first_derivatives. */
    public static function ctFirstDerivatives(float $sa, float $pt): array
    {
        return Native::call('rm_teos10_ct_first_derivatives', 'double', [$sa, $pt], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_ct_first_derivatives_f32. */
    public static function ctFirstDerivativesF32(float $sa, float $pt): array
    {
        return Native::call('rm_teos10_ct_first_derivatives_f32', 'float', [$sa, $pt], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_ct_first_derivatives_wrt_t. */
    public static function ctFirstDerivativesWrtT(float $sa, float $t, float $p): array
    {
        return Native::call('rm_teos10_ct_first_derivatives_wrt_t', 'double', [$sa, $t, $p], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_ct_first_derivatives_wrt_t_f32. */
    public static function ctFirstDerivativesWrtTF32(float $sa, float $t, float $p): array
    {
        return Native::call('rm_teos10_ct_first_derivatives_wrt_t_f32', 'float', [$sa, $t, $p], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_pt_first_derivatives. */
    public static function ptFirstDerivatives(float $sa, float $ct): array
    {
        return Native::call('rm_teos10_pt_first_derivatives', 'double', [$sa, $ct], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_pt_first_derivatives_f32. */
    public static function ptFirstDerivativesF32(float $sa, float $ct): array
    {
        return Native::call('rm_teos10_pt_first_derivatives_f32', 'float', [$sa, $ct], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_ct_from_enthalpy. */
    public static function ctFromEnthalpy(float $sa, float $h, float $p): float
    {
        return Native::call('rm_teos10_ct_from_enthalpy', 'double', [$sa, $h, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_from_enthalpy_f32. */
    public static function ctFromEnthalpyF32(float $sa, float $h, float $p): float
    {
        return Native::call('rm_teos10_ct_from_enthalpy_f32', 'float', [$sa, $h, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma1. */
    public static function sigma1(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma1', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma1_f32. */
    public static function sigma1F32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma1_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma2. */
    public static function sigma2(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma2', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma2_f32. */
    public static function sigma2F32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma2_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma3. */
    public static function sigma3(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma3', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma3_f32. */
    public static function sigma3F32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma3_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma4. */
    public static function sigma4(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma4', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sigma4_f32. */
    public static function sigma4F32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_sigma4_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_enthalpy. */
    public static function enthalpy(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_enthalpy', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_enthalpy_f32. */
    public static function enthalpyF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_enthalpy_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_internal_energy. */
    public static function internalEnergy(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_internal_energy', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_internal_energy_f32. */
    public static function internalEnergyF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_internal_energy_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa. */
    public static function kappa(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_kappa', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_f32. */
    public static function kappaF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_kappa_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_on_beta. */
    public static function alphaOnBeta(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_alpha_on_beta', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_on_beta_f32. */
    public static function alphaOnBetaF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_alpha_on_beta_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_anom_standard. */
    public static function specvolAnomStandard(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_specvol_anom_standard', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_anom_standard_f32. */
    public static function specvolAnomStandardF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_specvol_anom_standard_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_dynamic_enthalpy. */
    public static function dynamicEnthalpy(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_dynamic_enthalpy', 'double', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_dynamic_enthalpy_f32. */
    public static function dynamicEnthalpyF32(float $sa, float $ct, float $p): float
    {
        return Native::call('rm_teos10_dynamic_enthalpy_f32', 'float', [$sa, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_from_rho. */
    public static function saFromRho(float $rho, float $ct, float $p): float
    {
        return Native::call('rm_teos10_sa_from_rho', 'double', [$rho, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_from_rho_f32. */
    public static function saFromRhoF32(float $rho, float $ct, float $p): float
    {
        return Native::call('rm_teos10_sa_from_rho_f32', 'float', [$rho, $ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_maxdensity. */
    public static function ctMaxdensity(float $sa, float $p): float
    {
        return Native::call('rm_teos10_ct_maxdensity', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_maxdensity_f32. */
    public static function ctMaxdensityF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_ct_maxdensity_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_dsa. */
    public static function tFreezingDsa(float $sa, float $p): float
    {
        return Native::call('rm_teos10_t_freezing_dsa', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_dsa_f32. */
    public static function tFreezingDsaF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_t_freezing_dsa_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_dp. */
    public static function tFreezingDp(float $sa, float $p): float
    {
        return Native::call('rm_teos10_t_freezing_dp', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_dp_f32. */
    public static function tFreezingDpF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_t_freezing_dp_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_latentheat_melting. */
    public static function latentheatMelting(float $sa, float $p): float
    {
        return Native::call('rm_teos10_latentheat_melting', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_latentheat_melting_f32. */
    public static function latentheatMeltingF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_latentheat_melting_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_freezing_from_t. */
    public static function saFreezingFromT(float $t, float $p): float
    {
        return Native::call('rm_teos10_sa_freezing_from_t', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_freezing_from_t_f32. */
    public static function saFreezingFromTF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_sa_freezing_from_t_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_melting_ice_sa_ct_ratio. */
    public static function meltingIceSaCtRatio(float $sa, float $ct, float $p, float $t_ih): float
    {
        return Native::call('rm_teos10_melting_ice_sa_ct_ratio', 'double', [$sa, $ct, $p, $t_ih], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_melting_ice_sa_ct_ratio_f32. */
    public static function meltingIceSaCtRatioF32(float $sa, float $ct, float $p, float $t_ih): float
    {
        return Native::call('rm_teos10_melting_ice_sa_ct_ratio_f32', 'float', [$sa, $ct, $p, $t_ih], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_melting_ice_equilibrium_sa_ct_ratio. */
    public static function meltingIceEquilibriumSaCtRatio(float $sa, float $p): float
    {
        return Native::call('rm_teos10_melting_ice_equilibrium_sa_ct_ratio', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32. */
    public static function meltingIceEquilibriumSaCtRatioF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_melting_ice_into_seawater. */
    public static function meltingIceIntoSeawater(float $sa, float $ct, float $p, float $w_ih, float $t_ih): array
    {
        return Native::call('rm_teos10_melting_ice_into_seawater', 'double', [$sa, $ct, $p, $w_ih, $t_ih], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_melting_ice_into_seawater_f32. */
    public static function meltingIceIntoSeawaterF32(float $sa, float $ct, float $p, float $w_ih, float $t_ih): array
    {
        return Native::call('rm_teos10_melting_ice_into_seawater_f32', 'float', [$sa, $ct, $p, $w_ih, $t_ih], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_ct_freezing_first_derivatives. */
    public static function ctFreezingFirstDerivatives(float $sa, float $p): array
    {
        return Native::call('rm_teos10_ct_freezing_first_derivatives', 'double', [$sa, $p], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_ct_freezing_first_derivatives_f32. */
    public static function ctFreezingFirstDerivativesF32(float $sa, float $p): array
    {
        return Native::call('rm_teos10_ct_freezing_first_derivatives_f32', 'float', [$sa, $p], ['out' => 2])['out'];
    }

    /** Calls rm_teos10_sa_freezing_from_ct. */
    public static function saFreezingFromCt(float $ct, float $p): float
    {
        return Native::call('rm_teos10_sa_freezing_from_ct', 'double', [$ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sa_freezing_from_ct_f32. */
    public static function saFreezingFromCtF32(float $ct, float $p): float
    {
        return Native::call('rm_teos10_sa_freezing_from_ct_f32', 'float', [$ct, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_frazil_ratios_adiabatic. */
    public static function frazilRatiosAdiabatic(float $sa, float $p, float $w_ih): array
    {
        return Native::call('rm_teos10_frazil_ratios_adiabatic', 'double', [$sa, $p, $w_ih], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_frazil_ratios_adiabatic_f32. */
    public static function frazilRatiosAdiabaticF32(float $sa, float $p, float $w_ih): array
    {
        return Native::call('rm_teos10_frazil_ratios_adiabatic_f32', 'float', [$sa, $p, $w_ih], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_frazil_properties. */
    public static function frazilProperties(float $sa_bulk, float $h_bulk, float $p): array
    {
        return Native::call('rm_teos10_frazil_properties', 'double', [$sa_bulk, $h_bulk, $p], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_frazil_properties_f32. */
    public static function frazilPropertiesF32(float $sa_bulk, float $h_bulk, float $p): array
    {
        return Native::call('rm_teos10_frazil_properties_f32', 'float', [$sa_bulk, $h_bulk, $p], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_frazil_properties_potential. */
    public static function frazilPropertiesPotential(float $sa_bulk, float $h_pot_bulk, float $p): array
    {
        return Native::call('rm_teos10_frazil_properties_potential', 'double', [$sa_bulk, $h_pot_bulk, $p], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_frazil_properties_potential_f32. */
    public static function frazilPropertiesPotentialF32(float $sa_bulk, float $h_pot_bulk, float $p): array
    {
        return Native::call('rm_teos10_frazil_properties_potential_f32', 'float', [$sa_bulk, $h_pot_bulk, $p], ['out' => 3])['out'];
    }

    /** Calls rm_teos10_pressure_freezing_ct. */
    public static function pressureFreezingCt(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_pressure_freezing_ct', 'double', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pressure_freezing_ct_f32. */
    public static function pressureFreezingCtF32(float $sa, float $ct): float
    {
        return Native::call('rm_teos10_pressure_freezing_ct_f32', 'float', [$sa, $ct], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pot_enthalpy_ice_freezing. */
    public static function potEnthalpyIceFreezing(float $sa, float $p): float
    {
        return Native::call('rm_teos10_pot_enthalpy_ice_freezing', 'double', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pot_enthalpy_ice_freezing_f32. */
    public static function potEnthalpyIceFreezingF32(float $sa, float $p): float
    {
        return Native::call('rm_teos10_pot_enthalpy_ice_freezing_f32', 'float', [$sa, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_turner_angle. */
    public static function turnerAngle(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2): float
    {
        return Native::call('rm_teos10_turner_angle', 'double', [$sa1, $ct1, $p1, $sa2, $ct2, $p2], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_turner_angle_f32. */
    public static function turnerAngleF32(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2): float
    {
        return Native::call('rm_teos10_turner_angle_f32', 'float', [$sa1, $ct1, $p1, $sa2, $ct2, $p2], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_stability_ratio. */
    public static function stabilityRatio(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2): float
    {
        return Native::call('rm_teos10_stability_ratio', 'double', [$sa1, $ct1, $p1, $sa2, $ct2, $p2], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_stability_ratio_f32. */
    public static function stabilityRatioF32(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2): float
    {
        return Native::call('rm_teos10_stability_ratio_f32', 'float', [$sa1, $ct1, $p1, $sa2, $ct2, $p2], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_turner_profile. */
    public static function turnerProfile(array $sa, array $ct, array $p): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_turner_profile', 'double', [$sa, $ct, $p, $n], ['tu' => max($n - 1, 0), 'rsubrho' => max($n - 1, 0), 'p_mid' => max($n - 1, 0)]);
    }

    /** Calls rm_teos10_turner_profile_f32. */
    public static function turnerProfileF32(array $sa, array $ct, array $p): array
    {
        $n = Native::sameLength($sa, $ct, $p);
        return Native::call('rm_teos10_turner_profile_f32', 'float', [$sa, $ct, $p, $n], ['tu' => max($n - 1, 0), 'rsubrho' => max($n - 1, 0), 'p_mid' => max($n - 1, 0)]);
    }

    /** Calls rm_teos10_grav. */
    public static function grav(float $lat, float $z): float
    {
        return Native::call('rm_teos10_grav', 'double', [$lat, $z], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_grav_f32. */
    public static function gravF32(float $lat, float $z): float
    {
        return Native::call('rm_teos10_grav_f32', 'float', [$lat, $z], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_ice. */
    public static function entropyIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_entropy_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_entropy_ice_f32. */
    public static function entropyIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_entropy_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_enthalpy_ice. */
    public static function enthalpyIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_enthalpy_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_enthalpy_ice_f32. */
    public static function enthalpyIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_enthalpy_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_internal_energy_ice. */
    public static function internalEnergyIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_internal_energy_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_internal_energy_ice_f32. */
    public static function internalEnergyIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_internal_energy_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_cp_ice. */
    public static function cpIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_cp_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_cp_ice_f32. */
    public static function cpIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_cp_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_ice. */
    public static function specvolIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_specvol_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_specvol_ice_f32. */
    public static function specvolIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_specvol_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_wrt_t_ice. */
    public static function alphaWrtTIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_alpha_wrt_t_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_alpha_wrt_t_ice_f32. */
    public static function alphaWrtTIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_alpha_wrt_t_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_t_ice. */
    public static function kappaTIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_t_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_t_ice_f32. */
    public static function kappaTIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_t_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt0_from_t_ice. */
    public static function pt0FromTIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_pt0_from_t_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt0_from_t_ice_f32. */
    public static function pt0FromTIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_pt0_from_t_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_ice. */
    public static function kappaIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_kappa_ice_f32. */
    public static function kappaIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_kappa_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sound_speed_ice. */
    public static function soundSpeedIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_sound_speed_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_sound_speed_ice_f32. */
    public static function soundSpeedIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_sound_speed_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_adiabatic_lapse_rate_ice. */
    public static function adiabaticLapseRateIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_adiabatic_lapse_rate_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_adiabatic_lapse_rate_ice_f32. */
    public static function adiabaticLapseRateIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_adiabatic_lapse_rate_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pressure_coefficient_ice. */
    public static function pressureCoefficientIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_pressure_coefficient_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pressure_coefficient_ice_f32. */
    public static function pressureCoefficientIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_pressure_coefficient_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_helmholtz_energy_ice. */
    public static function helmholtzEnergyIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_helmholtz_energy_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_helmholtz_energy_ice_f32. */
    public static function helmholtzEnergyIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_helmholtz_energy_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_chem_potential_water_ice. */
    public static function chemPotentialWaterIce(float $t, float $p): float
    {
        return Native::call('rm_teos10_chem_potential_water_ice', 'double', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_chem_potential_water_ice_f32. */
    public static function chemPotentialWaterIceF32(float $t, float $p): float
    {
        return Native::call('rm_teos10_chem_potential_water_ice_f32', 'float', [$t, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_t_ice. */
    public static function ptFromTIce(float $t, float $p, float $p_ref): float
    {
        return Native::call('rm_teos10_pt_from_t_ice', 'double', [$t, $p, $p_ref], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_pt_from_t_ice_f32. */
    public static function ptFromTIceF32(float $t, float $p, float $p_ref): float
    {
        return Native::call('rm_teos10_pt_from_t_ice_f32', 'float', [$t, $p, $p_ref], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_from_pt0_ice. */
    public static function tFromPt0Ice(float $pt0, float $p): float
    {
        return Native::call('rm_teos10_t_from_pt0_ice', 'double', [$pt0, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_from_pt0_ice_f32. */
    public static function tFromPt0IceF32(float $pt0, float $p): float
    {
        return Native::call('rm_teos10_t_from_pt0_ice_f32', 'float', [$pt0, $p], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_air. */
    public static function tFreezingAir(float $sa, float $p, float $saturation_fraction): float
    {
        return Native::call('rm_teos10_t_freezing_air', 'double', [$sa, $p, $saturation_fraction], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_t_freezing_air_f32. */
    public static function tFreezingAirF32(float $sa, float $p, float $saturation_fraction): float
    {
        return Native::call('rm_teos10_t_freezing_air_f32', 'float', [$sa, $p, $saturation_fraction], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_freezing_air. */
    public static function ctFreezingAir(float $sa, float $p, float $saturation_fraction): float
    {
        return Native::call('rm_teos10_ct_freezing_air', 'double', [$sa, $p, $saturation_fraction], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_ct_freezing_air_f32. */
    public static function ctFreezingAirF32(float $sa, float $p, float $saturation_fraction): float
    {
        return Native::call('rm_teos10_ct_freezing_air_f32', 'float', [$sa, $p, $saturation_fraction], ['out' => 1])['out'][0];
    }

    /** Calls rm_teos10_adiabatic_lapse_rate_ice_propagate. */
    public static function adiabaticLapseRateIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_adiabatic_lapse_rate_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_adiabatic_lapse_rate_ice_propagate_f32. */
    public static function adiabaticLapseRateIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_adiabatic_lapse_rate_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_propagate. */
    public static function alphaPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_propagate_f32. */
    public static function alphaF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_on_beta_propagate. */
    public static function alphaOnBetaPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_on_beta_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_on_beta_propagate_f32. */
    public static function alphaOnBetaF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_on_beta_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_wrt_t_propagate. */
    public static function alphaWrtTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_wrt_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_wrt_t_propagate_f32. */
    public static function alphaWrtTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_wrt_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_wrt_t_ice_propagate. */
    public static function alphaWrtTIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_wrt_t_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_alpha_wrt_t_ice_propagate_f32. */
    public static function alphaWrtTIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_alpha_wrt_t_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_beta_propagate. */
    public static function betaPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_beta_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_beta_propagate_f32. */
    public static function betaF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_beta_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_beta_const_t_propagate. */
    public static function betaConstTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_beta_const_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_beta_const_t_propagate_f32. */
    public static function betaConstTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_beta_const_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_chem_potential_relative_t_propagate. */
    public static function chemPotentialRelativeTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_chem_potential_relative_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_chem_potential_relative_t_propagate_f32. */
    public static function chemPotentialRelativeTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_chem_potential_relative_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_chem_potential_water_ice_propagate. */
    public static function chemPotentialWaterIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_chem_potential_water_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_chem_potential_water_ice_propagate_f32. */
    public static function chemPotentialWaterIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_chem_potential_water_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_chem_potential_water_t_propagate. */
    public static function chemPotentialWaterTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_chem_potential_water_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_chem_potential_water_t_propagate_f32. */
    public static function chemPotentialWaterTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_chem_potential_water_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_coriolis_propagate. */
    public static function coriolisPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_coriolis_propagate', 'double', [1, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_coriolis_propagate_f32. */
    public static function coriolisF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_coriolis_propagate_f32', 'float', [1, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_cp_ice_propagate. */
    public static function cpIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_cp_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_cp_ice_propagate_f32. */
    public static function cpIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_cp_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_cp_t_propagate. */
    public static function cpTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_cp_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_cp_t_propagate_f32. */
    public static function cpTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_cp_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_first_derivatives_propagate. */
    public static function ctFirstDerivativesPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_first_derivatives_propagate', 'double', [2, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_first_derivatives_propagate_f32. */
    public static function ctFirstDerivativesF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_first_derivatives_propagate_f32', 'float', [2, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_first_derivatives_wrt_t_propagate. */
    public static function ctFirstDerivativesWrtTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_first_derivatives_wrt_t_propagate', 'double', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_first_derivatives_wrt_t_propagate_f32. */
    public static function ctFirstDerivativesWrtTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_first_derivatives_wrt_t_propagate_f32', 'float', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_freezing_propagate. */
    public static function ctFreezingPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_freezing_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_freezing_propagate_f32. */
    public static function ctFreezingF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_freezing_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_freezing_air_propagate. */
    public static function ctFreezingAirPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_freezing_air_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_freezing_air_propagate_f32. */
    public static function ctFreezingAirF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_freezing_air_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_freezing_first_derivatives_propagate. */
    public static function ctFreezingFirstDerivativesPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_freezing_first_derivatives_propagate', 'double', [2, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_freezing_first_derivatives_propagate_f32. */
    public static function ctFreezingFirstDerivativesF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_freezing_first_derivatives_propagate_f32', 'float', [2, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_enthalpy_propagate. */
    public static function ctFromEnthalpyPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_enthalpy_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_enthalpy_propagate_f32. */
    public static function ctFromEnthalpyF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_enthalpy_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_entropy_propagate. */
    public static function ctFromEntropyPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_entropy_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_entropy_propagate_f32. */
    public static function ctFromEntropyF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_entropy_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_pt_propagate. */
    public static function ctFromPtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_pt_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_pt_propagate_f32. */
    public static function ctFromPtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_pt_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_t_propagate. */
    public static function ctFromTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_from_t_propagate_f32. */
    public static function ctFromTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_from_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_maxdensity_propagate. */
    public static function ctMaxdensityPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_maxdensity_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_ct_maxdensity_propagate_f32. */
    public static function ctMaxdensityF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_ct_maxdensity_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_dilution_coefficient_t_propagate. */
    public static function dilutionCoefficientTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_dilution_coefficient_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_dilution_coefficient_t_propagate_f32. */
    public static function dilutionCoefficientTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_dilution_coefficient_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_dynamic_enthalpy_propagate. */
    public static function dynamicEnthalpyPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_dynamic_enthalpy_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_dynamic_enthalpy_propagate_f32. */
    public static function dynamicEnthalpyF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_dynamic_enthalpy_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_enthalpy_propagate. */
    public static function enthalpyPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_enthalpy_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_enthalpy_propagate_f32. */
    public static function enthalpyF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_enthalpy_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_enthalpy_ice_propagate. */
    public static function enthalpyIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_enthalpy_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_enthalpy_ice_propagate_f32. */
    public static function enthalpyIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_enthalpy_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_enthalpy_t_propagate. */
    public static function enthalpyTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_enthalpy_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_enthalpy_t_propagate_f32. */
    public static function enthalpyTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_enthalpy_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_from_ct_propagate. */
    public static function entropyFromCtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_from_ct_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_from_ct_propagate_f32. */
    public static function entropyFromCtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_from_ct_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_from_pt_propagate. */
    public static function entropyFromPtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_from_pt_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_from_pt_propagate_f32. */
    public static function entropyFromPtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_from_pt_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_ice_propagate. */
    public static function entropyIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_ice_propagate_f32. */
    public static function entropyIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_t_propagate. */
    public static function entropyTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_entropy_t_propagate_f32. */
    public static function entropyTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_entropy_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_frazil_properties_propagate. */
    public static function frazilPropertiesPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_frazil_properties_propagate', 'double', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_frazil_properties_propagate_f32. */
    public static function frazilPropertiesF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_frazil_properties_propagate_f32', 'float', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_frazil_properties_potential_propagate. */
    public static function frazilPropertiesPotentialPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_frazil_properties_potential_propagate', 'double', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_frazil_properties_potential_propagate_f32. */
    public static function frazilPropertiesPotentialF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_frazil_properties_potential_propagate_f32', 'float', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_frazil_ratios_adiabatic_propagate. */
    public static function frazilRatiosAdiabaticPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_frazil_ratios_adiabatic_propagate', 'double', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_frazil_ratios_adiabatic_propagate_f32. */
    public static function frazilRatiosAdiabaticF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_frazil_ratios_adiabatic_propagate_f32', 'float', [3, 3], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_geostrophic_velocity_propagate. */
    public static function geostrophicVelocityPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_geostrophic_velocity_propagate', 'double', [4, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_geostrophic_velocity_propagate_f32. */
    public static function geostrophicVelocityF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_geostrophic_velocity_propagate_f32', 'float', [4, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_gibbs_propagate. */
    public static function gibbsPropagate(int $ns, int $nt, int $np, array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_gibbs_propagate', 'double', [3, 1], [$ns, $nt, $np], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_gibbs_propagate_f32. */
    public static function gibbsF32Propagate(int $ns, int $nt, int $np, array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_gibbs_propagate_f32', 'float', [3, 1], [$ns, $nt, $np], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_gibbs_ice_propagate. */
    public static function gibbsIcePropagate(int $nt, int $np, array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_gibbs_ice_propagate', 'double', [2, 1], [$nt, $np], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_gibbs_ice_propagate_f32. */
    public static function gibbsIceF32Propagate(int $nt, int $np, array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_gibbs_ice_propagate_f32', 'float', [2, 1], [$nt, $np], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_grav_propagate. */
    public static function gravPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_grav_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_grav_propagate_f32. */
    public static function gravF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_grav_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_helmholtz_energy_ice_propagate. */
    public static function helmholtzEnergyIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_helmholtz_energy_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_helmholtz_energy_ice_propagate_f32. */
    public static function helmholtzEnergyIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_helmholtz_energy_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_internal_energy_propagate. */
    public static function internalEnergyPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_internal_energy_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_internal_energy_propagate_f32. */
    public static function internalEnergyF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_internal_energy_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_internal_energy_ice_propagate. */
    public static function internalEnergyIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_internal_energy_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_internal_energy_ice_propagate_f32. */
    public static function internalEnergyIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_internal_energy_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_internal_energy_t_propagate. */
    public static function internalEnergyTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_internal_energy_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_internal_energy_t_propagate_f32. */
    public static function internalEnergyTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_internal_energy_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_propagate. */
    public static function kappaPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_propagate_f32. */
    public static function kappaF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_const_t_propagate. */
    public static function kappaConstTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_const_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_const_t_propagate_f32. */
    public static function kappaConstTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_const_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_ice_propagate. */
    public static function kappaIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_ice_propagate_f32. */
    public static function kappaIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_t_propagate. */
    public static function kappaTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_t_propagate_f32. */
    public static function kappaTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_t_ice_propagate. */
    public static function kappaTIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_t_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_kappa_t_ice_propagate_f32. */
    public static function kappaTIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_kappa_t_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_latentheat_melting_propagate. */
    public static function latentheatMeltingPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_latentheat_melting_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_latentheat_melting_propagate_f32. */
    public static function latentheatMeltingF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_latentheat_melting_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate. */
    public static function meltingIceEquilibriumSaCtRatioPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate_f32. */
    public static function meltingIceEquilibriumSaCtRatioF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_melting_ice_into_seawater_propagate. */
    public static function meltingIceIntoSeawaterPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_melting_ice_into_seawater_propagate', 'double', [5, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_melting_ice_into_seawater_propagate_f32. */
    public static function meltingIceIntoSeawaterF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_melting_ice_into_seawater_propagate_f32', 'float', [5, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_melting_ice_sa_ct_ratio_propagate. */
    public static function meltingIceSaCtRatioPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_melting_ice_sa_ct_ratio_propagate', 'double', [4, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_melting_ice_sa_ct_ratio_propagate_f32. */
    public static function meltingIceSaCtRatioF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_melting_ice_sa_ct_ratio_propagate_f32', 'float', [4, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_n_squared_propagate. */
    public static function nSquaredPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_n_squared_propagate', 'double', [7, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_n_squared_propagate_f32. */
    public static function nSquaredF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_n_squared_propagate_f32', 'float', [7, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pot_enthalpy_from_pt_propagate. */
    public static function potEnthalpyFromPtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pot_enthalpy_from_pt_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pot_enthalpy_from_pt_propagate_f32. */
    public static function potEnthalpyFromPtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pot_enthalpy_from_pt_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pot_enthalpy_ice_freezing_propagate. */
    public static function potEnthalpyIceFreezingPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pot_enthalpy_ice_freezing_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pot_enthalpy_ice_freezing_propagate_f32. */
    public static function potEnthalpyIceFreezingF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pot_enthalpy_ice_freezing_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pressure_coefficient_ice_propagate. */
    public static function pressureCoefficientIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pressure_coefficient_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pressure_coefficient_ice_propagate_f32. */
    public static function pressureCoefficientIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pressure_coefficient_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pressure_freezing_ct_propagate. */
    public static function pressureFreezingCtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pressure_freezing_ct_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pressure_freezing_ct_propagate_f32. */
    public static function pressureFreezingCtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pressure_freezing_ct_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt0_from_t_propagate. */
    public static function pt0FromTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt0_from_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt0_from_t_propagate_f32. */
    public static function pt0FromTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt0_from_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt0_from_t_ice_propagate. */
    public static function pt0FromTIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt0_from_t_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt0_from_t_ice_propagate_f32. */
    public static function pt0FromTIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt0_from_t_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_first_derivatives_propagate. */
    public static function ptFirstDerivativesPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_first_derivatives_propagate', 'double', [2, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_first_derivatives_propagate_f32. */
    public static function ptFirstDerivativesF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_first_derivatives_propagate_f32', 'float', [2, 2], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_ct_propagate. */
    public static function ptFromCtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_ct_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_ct_propagate_f32. */
    public static function ptFromCtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_ct_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_entropy_propagate. */
    public static function ptFromEntropyPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_entropy_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_entropy_propagate_f32. */
    public static function ptFromEntropyF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_entropy_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_t_propagate. */
    public static function ptFromTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_t_propagate', 'double', [4, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_t_propagate_f32. */
    public static function ptFromTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_t_propagate_f32', 'float', [4, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_t_ice_propagate. */
    public static function ptFromTIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_t_ice_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_pt_from_t_ice_propagate_f32. */
    public static function ptFromTIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_pt_from_t_ice_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_rho_propagate. */
    public static function rhoPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_rho_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_rho_propagate_f32. */
    public static function rhoF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_rho_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_rho_ice_propagate. */
    public static function rhoIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_rho_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_rho_ice_propagate_f32. */
    public static function rhoIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_rho_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_rho_t_propagate. */
    public static function rhoTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_rho_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_rho_t_propagate_f32. */
    public static function rhoTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_rho_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_freezing_from_ct_propagate. */
    public static function saFreezingFromCtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_freezing_from_ct_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_freezing_from_ct_propagate_f32. */
    public static function saFreezingFromCtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_freezing_from_ct_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_freezing_from_t_propagate. */
    public static function saFreezingFromTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_freezing_from_t_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_freezing_from_t_propagate_f32. */
    public static function saFreezingFromTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_freezing_from_t_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_from_rho_propagate. */
    public static function saFromRhoPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_from_rho_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_from_rho_propagate_f32. */
    public static function saFromRhoF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_from_rho_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_from_sp_propagate. */
    public static function saFromSpPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_from_sp_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sa_from_sp_propagate_f32. */
    public static function saFromSpF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sa_from_sp_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma0_propagate. */
    public static function sigma0Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma0_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma0_propagate_f32. */
    public static function sigma0F32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma0_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma1_propagate. */
    public static function sigma1Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma1_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma1_propagate_f32. */
    public static function sigma1F32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma1_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma2_propagate. */
    public static function sigma2Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma2_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma2_propagate_f32. */
    public static function sigma2F32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma2_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma3_propagate. */
    public static function sigma3Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma3_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma3_propagate_f32. */
    public static function sigma3F32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma3_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma4_propagate. */
    public static function sigma4Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma4_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sigma4_propagate_f32. */
    public static function sigma4F32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sigma4_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sound_speed_propagate. */
    public static function soundSpeedPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sound_speed_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sound_speed_propagate_f32. */
    public static function soundSpeedF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sound_speed_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sound_speed_ice_propagate. */
    public static function soundSpeedIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sound_speed_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sound_speed_ice_propagate_f32. */
    public static function soundSpeedIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sound_speed_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sound_speed_t_propagate. */
    public static function soundSpeedTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sound_speed_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sound_speed_t_propagate_f32. */
    public static function soundSpeedTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sound_speed_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sp_from_sa_propagate. */
    public static function spFromSaPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sp_from_sa_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sp_from_sa_propagate_f32. */
    public static function spFromSaF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sp_from_sa_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sp_from_sr_propagate. */
    public static function spFromSrPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sp_from_sr_propagate', 'double', [1, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sp_from_sr_propagate_f32. */
    public static function spFromSrF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sp_from_sr_propagate_f32', 'float', [1, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_propagate. */
    public static function specvolPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_propagate_f32. */
    public static function specvolF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_anom_standard_propagate. */
    public static function specvolAnomStandardPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_anom_standard_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_anom_standard_propagate_f32. */
    public static function specvolAnomStandardF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_anom_standard_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_ice_propagate. */
    public static function specvolIcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_ice_propagate_f32. */
    public static function specvolIceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_t_propagate. */
    public static function specvolTPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_t_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_specvol_t_propagate_f32. */
    public static function specvolTF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_specvol_t_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sr_from_sp_propagate. */
    public static function srFromSpPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sr_from_sp_propagate', 'double', [1, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_sr_from_sp_propagate_f32. */
    public static function srFromSpF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_sr_from_sp_propagate_f32', 'float', [1, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_stability_ratio_propagate. */
    public static function stabilityRatioPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_stability_ratio_propagate', 'double', [6, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_stability_ratio_propagate_f32. */
    public static function stabilityRatioF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_stability_ratio_propagate_f32', 'float', [6, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_propagate. */
    public static function tFreezingPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_propagate_f32. */
    public static function tFreezingF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_air_propagate. */
    public static function tFreezingAirPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_air_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_air_propagate_f32. */
    public static function tFreezingAirF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_air_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_dp_propagate. */
    public static function tFreezingDpPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_dp_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_dp_propagate_f32. */
    public static function tFreezingDpF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_dp_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_dsa_propagate. */
    public static function tFreezingDsaPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_dsa_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_freezing_dsa_propagate_f32. */
    public static function tFreezingDsaF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_freezing_dsa_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_from_ct_propagate. */
    public static function tFromCtPropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_from_ct_propagate', 'double', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_from_ct_propagate_f32. */
    public static function tFromCtF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_from_ct_propagate_f32', 'float', [3, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_from_pt0_ice_propagate. */
    public static function tFromPt0IcePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_from_pt0_ice_propagate', 'double', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_t_from_pt0_ice_propagate_f32. */
    public static function tFromPt0IceF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_t_from_pt0_ice_propagate_f32', 'float', [2, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_turner_angle_propagate. */
    public static function turnerAnglePropagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_turner_angle_propagate', 'double', [6, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_turner_angle_propagate_f32. */
    public static function turnerAngleF32Propagate(array $values, array $stdDevs, ?array $corr = null): array
    {
        return Native::propagate('rm_teos10_turner_angle_propagate_f32', 'float', [6, 1], [], [$values, $stdDevs, $corr]);
    }

    /** Calls rm_teos10_adiabatic_lapse_rate_ice_u. */
    public static function adiabaticLapseRateIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_adiabatic_lapse_rate_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_adiabatic_lapse_rate_ice_f32_u. */
    public static function adiabaticLapseRateIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_adiabatic_lapse_rate_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_alpha_u. */
    public static function alphaMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_alpha_f32_u. */
    public static function alphaF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_alpha_on_beta_u. */
    public static function alphaOnBetaMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_on_beta_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_alpha_on_beta_f32_u. */
    public static function alphaOnBetaF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_on_beta_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_alpha_wrt_t_u. */
    public static function alphaWrtTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_wrt_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_alpha_wrt_t_f32_u. */
    public static function alphaWrtTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_wrt_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_alpha_wrt_t_ice_u. */
    public static function alphaWrtTIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_wrt_t_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_alpha_wrt_t_ice_f32_u. */
    public static function alphaWrtTIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_alpha_wrt_t_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_beta_u. */
    public static function betaMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_beta_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_beta_f32_u. */
    public static function betaF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_beta_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_beta_const_t_u. */
    public static function betaConstTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_beta_const_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_beta_const_t_f32_u. */
    public static function betaConstTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_beta_const_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_chem_potential_relative_t_u. */
    public static function chemPotentialRelativeTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_chem_potential_relative_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_chem_potential_relative_t_f32_u. */
    public static function chemPotentialRelativeTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_chem_potential_relative_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_chem_potential_water_ice_u. */
    public static function chemPotentialWaterIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_chem_potential_water_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_chem_potential_water_ice_f32_u. */
    public static function chemPotentialWaterIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_chem_potential_water_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_chem_potential_water_t_u. */
    public static function chemPotentialWaterTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_chem_potential_water_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_chem_potential_water_t_f32_u. */
    public static function chemPotentialWaterTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_chem_potential_water_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_coriolis_u. */
    public static function coriolisMeasured(Measured $lat): Result
    {
        return Native::measured('rm_teos10_coriolis_u', 'double', 1, [$lat])[0];
    }

    /** Calls rm_teos10_coriolis_f32_u. */
    public static function coriolisF32Measured(Measured $lat): Result
    {
        return Native::measured('rm_teos10_coriolis_f32_u', 'float', 1, [$lat])[0];
    }

    /** Calls rm_teos10_cp_ice_u. */
    public static function cpIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_cp_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_cp_ice_f32_u. */
    public static function cpIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_cp_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_cp_t_u. */
    public static function cpTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_cp_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_cp_t_f32_u. */
    public static function cpTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_cp_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_ct_first_derivatives_u. */
    public static function ctFirstDerivativesMeasured(Measured $sa, Measured $pt): array
    {
        return Native::measured('rm_teos10_ct_first_derivatives_u', 'double', 2, [$sa, $pt]);
    }

    /** Calls rm_teos10_ct_first_derivatives_f32_u. */
    public static function ctFirstDerivativesF32Measured(Measured $sa, Measured $pt): array
    {
        return Native::measured('rm_teos10_ct_first_derivatives_f32_u', 'float', 2, [$sa, $pt]);
    }

    /** Calls rm_teos10_ct_first_derivatives_wrt_t_u. */
    public static function ctFirstDerivativesWrtTMeasured(Measured $sa, Measured $t, Measured $p): array
    {
        return Native::measured('rm_teos10_ct_first_derivatives_wrt_t_u', 'double', 3, [$sa, $t, $p]);
    }

    /** Calls rm_teos10_ct_first_derivatives_wrt_t_f32_u. */
    public static function ctFirstDerivativesWrtTF32Measured(Measured $sa, Measured $t, Measured $p): array
    {
        return Native::measured('rm_teos10_ct_first_derivatives_wrt_t_f32_u', 'float', 3, [$sa, $t, $p]);
    }

    /** Calls rm_teos10_ct_freezing_u. */
    public static function ctFreezingMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_freezing_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_ct_freezing_f32_u. */
    public static function ctFreezingF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_freezing_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_ct_freezing_air_u. */
    public static function ctFreezingAirMeasured(Measured $sa, Measured $p, Measured $saturation_fraction): Result
    {
        return Native::measured('rm_teos10_ct_freezing_air_u', 'double', 1, [$sa, $p, $saturation_fraction])[0];
    }

    /** Calls rm_teos10_ct_freezing_air_f32_u. */
    public static function ctFreezingAirF32Measured(Measured $sa, Measured $p, Measured $saturation_fraction): Result
    {
        return Native::measured('rm_teos10_ct_freezing_air_f32_u', 'float', 1, [$sa, $p, $saturation_fraction])[0];
    }

    /** Calls rm_teos10_ct_freezing_first_derivatives_u. */
    public static function ctFreezingFirstDerivativesMeasured(Measured $sa, Measured $p): array
    {
        return Native::measured('rm_teos10_ct_freezing_first_derivatives_u', 'double', 2, [$sa, $p]);
    }

    /** Calls rm_teos10_ct_freezing_first_derivatives_f32_u. */
    public static function ctFreezingFirstDerivativesF32Measured(Measured $sa, Measured $p): array
    {
        return Native::measured('rm_teos10_ct_freezing_first_derivatives_f32_u', 'float', 2, [$sa, $p]);
    }

    /** Calls rm_teos10_ct_from_enthalpy_u. */
    public static function ctFromEnthalpyMeasured(Measured $sa, Measured $h, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_from_enthalpy_u', 'double', 1, [$sa, $h, $p])[0];
    }

    /** Calls rm_teos10_ct_from_enthalpy_f32_u. */
    public static function ctFromEnthalpyF32Measured(Measured $sa, Measured $h, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_from_enthalpy_f32_u', 'float', 1, [$sa, $h, $p])[0];
    }

    /** Calls rm_teos10_ct_from_entropy_u. */
    public static function ctFromEntropyMeasured(Measured $sa, Measured $entropy): Result
    {
        return Native::measured('rm_teos10_ct_from_entropy_u', 'double', 1, [$sa, $entropy])[0];
    }

    /** Calls rm_teos10_ct_from_entropy_f32_u. */
    public static function ctFromEntropyF32Measured(Measured $sa, Measured $entropy): Result
    {
        return Native::measured('rm_teos10_ct_from_entropy_f32_u', 'float', 1, [$sa, $entropy])[0];
    }

    /** Calls rm_teos10_ct_from_pt_u. */
    public static function ctFromPtMeasured(Measured $sa, Measured $pt): Result
    {
        return Native::measured('rm_teos10_ct_from_pt_u', 'double', 1, [$sa, $pt])[0];
    }

    /** Calls rm_teos10_ct_from_pt_f32_u. */
    public static function ctFromPtF32Measured(Measured $sa, Measured $pt): Result
    {
        return Native::measured('rm_teos10_ct_from_pt_f32_u', 'float', 1, [$sa, $pt])[0];
    }

    /** Calls rm_teos10_ct_from_t_u. */
    public static function ctFromTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_from_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_ct_from_t_f32_u. */
    public static function ctFromTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_from_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_ct_maxdensity_u. */
    public static function ctMaxdensityMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_maxdensity_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_ct_maxdensity_f32_u. */
    public static function ctMaxdensityF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_ct_maxdensity_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_dilution_coefficient_t_u. */
    public static function dilutionCoefficientTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_dilution_coefficient_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_dilution_coefficient_t_f32_u. */
    public static function dilutionCoefficientTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_dilution_coefficient_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_dynamic_enthalpy_u. */
    public static function dynamicEnthalpyMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_dynamic_enthalpy_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_dynamic_enthalpy_f32_u. */
    public static function dynamicEnthalpyF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_dynamic_enthalpy_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_enthalpy_u. */
    public static function enthalpyMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_enthalpy_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_enthalpy_f32_u. */
    public static function enthalpyF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_enthalpy_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_enthalpy_ice_u. */
    public static function enthalpyIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_enthalpy_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_enthalpy_ice_f32_u. */
    public static function enthalpyIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_enthalpy_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_enthalpy_t_u. */
    public static function enthalpyTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_enthalpy_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_enthalpy_t_f32_u. */
    public static function enthalpyTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_enthalpy_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_entropy_from_ct_u. */
    public static function entropyFromCtMeasured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_entropy_from_ct_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_entropy_from_ct_f32_u. */
    public static function entropyFromCtF32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_entropy_from_ct_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_entropy_from_pt_u. */
    public static function entropyFromPtMeasured(Measured $sa, Measured $pt): Result
    {
        return Native::measured('rm_teos10_entropy_from_pt_u', 'double', 1, [$sa, $pt])[0];
    }

    /** Calls rm_teos10_entropy_from_pt_f32_u. */
    public static function entropyFromPtF32Measured(Measured $sa, Measured $pt): Result
    {
        return Native::measured('rm_teos10_entropy_from_pt_f32_u', 'float', 1, [$sa, $pt])[0];
    }

    /** Calls rm_teos10_entropy_ice_u. */
    public static function entropyIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_entropy_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_entropy_ice_f32_u. */
    public static function entropyIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_entropy_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_entropy_t_u. */
    public static function entropyTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_entropy_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_entropy_t_f32_u. */
    public static function entropyTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_entropy_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_frazil_properties_u. */
    public static function frazilPropertiesMeasured(Measured $sa_bulk, Measured $h_bulk, Measured $p): array
    {
        return Native::measured('rm_teos10_frazil_properties_u', 'double', 3, [$sa_bulk, $h_bulk, $p]);
    }

    /** Calls rm_teos10_frazil_properties_f32_u. */
    public static function frazilPropertiesF32Measured(Measured $sa_bulk, Measured $h_bulk, Measured $p): array
    {
        return Native::measured('rm_teos10_frazil_properties_f32_u', 'float', 3, [$sa_bulk, $h_bulk, $p]);
    }

    /** Calls rm_teos10_frazil_properties_potential_u. */
    public static function frazilPropertiesPotentialMeasured(Measured $sa_bulk, Measured $h_pot_bulk, Measured $p): array
    {
        return Native::measured('rm_teos10_frazil_properties_potential_u', 'double', 3, [$sa_bulk, $h_pot_bulk, $p]);
    }

    /** Calls rm_teos10_frazil_properties_potential_f32_u. */
    public static function frazilPropertiesPotentialF32Measured(Measured $sa_bulk, Measured $h_pot_bulk, Measured $p): array
    {
        return Native::measured('rm_teos10_frazil_properties_potential_f32_u', 'float', 3, [$sa_bulk, $h_pot_bulk, $p]);
    }

    /** Calls rm_teos10_frazil_ratios_adiabatic_u. */
    public static function frazilRatiosAdiabaticMeasured(Measured $sa, Measured $p, Measured $w_ih): array
    {
        return Native::measured('rm_teos10_frazil_ratios_adiabatic_u', 'double', 3, [$sa, $p, $w_ih]);
    }

    /** Calls rm_teos10_frazil_ratios_adiabatic_f32_u. */
    public static function frazilRatiosAdiabaticF32Measured(Measured $sa, Measured $p, Measured $w_ih): array
    {
        return Native::measured('rm_teos10_frazil_ratios_adiabatic_f32_u', 'float', 3, [$sa, $p, $w_ih]);
    }

    /** Calls rm_teos10_geostrophic_velocity_u. */
    public static function geostrophicVelocityMeasured(Measured $strf_a, Measured $strf_b, Measured $distance, Measured $lat): Result
    {
        return Native::measured('rm_teos10_geostrophic_velocity_u', 'double', 1, [$strf_a, $strf_b, $distance, $lat])[0];
    }

    /** Calls rm_teos10_geostrophic_velocity_f32_u. */
    public static function geostrophicVelocityF32Measured(Measured $strf_a, Measured $strf_b, Measured $distance, Measured $lat): Result
    {
        return Native::measured('rm_teos10_geostrophic_velocity_f32_u', 'float', 1, [$strf_a, $strf_b, $distance, $lat])[0];
    }

    /** Calls rm_teos10_gibbs_u. */
    public static function gibbsMeasured(int $ns, int $nt, int $np, Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_gibbs_u', 'double', 1, [$ns, $nt, $np, $sa, $t, $p])[0];
    }

    /** Calls rm_teos10_gibbs_f32_u. */
    public static function gibbsF32Measured(int $ns, int $nt, int $np, Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_gibbs_f32_u', 'float', 1, [$ns, $nt, $np, $sa, $t, $p])[0];
    }

    /** Calls rm_teos10_gibbs_ice_u. */
    public static function gibbsIceMeasured(int $nt, int $np, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_gibbs_ice_u', 'double', 1, [$nt, $np, $t, $p])[0];
    }

    /** Calls rm_teos10_gibbs_ice_f32_u. */
    public static function gibbsIceF32Measured(int $nt, int $np, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_gibbs_ice_f32_u', 'float', 1, [$nt, $np, $t, $p])[0];
    }

    /** Calls rm_teos10_grav_u. */
    public static function gravMeasured(Measured $lat, Measured $z): Result
    {
        return Native::measured('rm_teos10_grav_u', 'double', 1, [$lat, $z])[0];
    }

    /** Calls rm_teos10_grav_f32_u. */
    public static function gravF32Measured(Measured $lat, Measured $z): Result
    {
        return Native::measured('rm_teos10_grav_f32_u', 'float', 1, [$lat, $z])[0];
    }

    /** Calls rm_teos10_helmholtz_energy_ice_u. */
    public static function helmholtzEnergyIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_helmholtz_energy_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_helmholtz_energy_ice_f32_u. */
    public static function helmholtzEnergyIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_helmholtz_energy_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_internal_energy_u. */
    public static function internalEnergyMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_internal_energy_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_internal_energy_f32_u. */
    public static function internalEnergyF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_internal_energy_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_internal_energy_ice_u. */
    public static function internalEnergyIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_internal_energy_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_internal_energy_ice_f32_u. */
    public static function internalEnergyIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_internal_energy_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_internal_energy_t_u. */
    public static function internalEnergyTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_internal_energy_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_internal_energy_t_f32_u. */
    public static function internalEnergyTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_internal_energy_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_kappa_u. */
    public static function kappaMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_kappa_f32_u. */
    public static function kappaF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_kappa_const_t_u. */
    public static function kappaConstTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_const_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_kappa_const_t_f32_u. */
    public static function kappaConstTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_const_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_kappa_ice_u. */
    public static function kappaIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_kappa_ice_f32_u. */
    public static function kappaIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_kappa_t_u. */
    public static function kappaTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_kappa_t_f32_u. */
    public static function kappaTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_kappa_t_ice_u. */
    public static function kappaTIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_t_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_kappa_t_ice_f32_u. */
    public static function kappaTIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_kappa_t_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_latentheat_melting_u. */
    public static function latentheatMeltingMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_latentheat_melting_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_latentheat_melting_f32_u. */
    public static function latentheatMeltingF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_latentheat_melting_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_melting_ice_equilibrium_sa_ct_ratio_u. */
    public static function meltingIceEquilibriumSaCtRatioMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_melting_ice_equilibrium_sa_ct_ratio_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32_u. */
    public static function meltingIceEquilibriumSaCtRatioF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_melting_ice_into_seawater_u. */
    public static function meltingIceIntoSeawaterMeasured(Measured $sa, Measured $ct, Measured $p, Measured $w_ih, Measured $t_ih): array
    {
        return Native::measured('rm_teos10_melting_ice_into_seawater_u', 'double', 2, [$sa, $ct, $p, $w_ih, $t_ih]);
    }

    /** Calls rm_teos10_melting_ice_into_seawater_f32_u. */
    public static function meltingIceIntoSeawaterF32Measured(Measured $sa, Measured $ct, Measured $p, Measured $w_ih, Measured $t_ih): array
    {
        return Native::measured('rm_teos10_melting_ice_into_seawater_f32_u', 'float', 2, [$sa, $ct, $p, $w_ih, $t_ih]);
    }

    /** Calls rm_teos10_melting_ice_sa_ct_ratio_u. */
    public static function meltingIceSaCtRatioMeasured(Measured $sa, Measured $ct, Measured $p, Measured $t_ih): Result
    {
        return Native::measured('rm_teos10_melting_ice_sa_ct_ratio_u', 'double', 1, [$sa, $ct, $p, $t_ih])[0];
    }

    /** Calls rm_teos10_melting_ice_sa_ct_ratio_f32_u. */
    public static function meltingIceSaCtRatioF32Measured(Measured $sa, Measured $ct, Measured $p, Measured $t_ih): Result
    {
        return Native::measured('rm_teos10_melting_ice_sa_ct_ratio_f32_u', 'float', 1, [$sa, $ct, $p, $t_ih])[0];
    }

    /** Calls rm_teos10_n_squared_u. */
    public static function nSquaredMeasured(Measured $sa1, Measured $ct1, Measured $p1, Measured $sa2, Measured $ct2, Measured $p2, Measured $grav): Result
    {
        return Native::measured('rm_teos10_n_squared_u', 'double', 1, [$sa1, $ct1, $p1, $sa2, $ct2, $p2, $grav])[0];
    }

    /** Calls rm_teos10_n_squared_f32_u. */
    public static function nSquaredF32Measured(Measured $sa1, Measured $ct1, Measured $p1, Measured $sa2, Measured $ct2, Measured $p2, Measured $grav): Result
    {
        return Native::measured('rm_teos10_n_squared_f32_u', 'float', 1, [$sa1, $ct1, $p1, $sa2, $ct2, $p2, $grav])[0];
    }

    /** Calls rm_teos10_pot_enthalpy_from_pt_u. */
    public static function potEnthalpyFromPtMeasured(Measured $sa, Measured $pt): Result
    {
        return Native::measured('rm_teos10_pot_enthalpy_from_pt_u', 'double', 1, [$sa, $pt])[0];
    }

    /** Calls rm_teos10_pot_enthalpy_from_pt_f32_u. */
    public static function potEnthalpyFromPtF32Measured(Measured $sa, Measured $pt): Result
    {
        return Native::measured('rm_teos10_pot_enthalpy_from_pt_f32_u', 'float', 1, [$sa, $pt])[0];
    }

    /** Calls rm_teos10_pot_enthalpy_ice_freezing_u. */
    public static function potEnthalpyIceFreezingMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_pot_enthalpy_ice_freezing_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_pot_enthalpy_ice_freezing_f32_u. */
    public static function potEnthalpyIceFreezingF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_pot_enthalpy_ice_freezing_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_pressure_coefficient_ice_u. */
    public static function pressureCoefficientIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_pressure_coefficient_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_pressure_coefficient_ice_f32_u. */
    public static function pressureCoefficientIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_pressure_coefficient_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_pressure_freezing_ct_u. */
    public static function pressureFreezingCtMeasured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_pressure_freezing_ct_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_pressure_freezing_ct_f32_u. */
    public static function pressureFreezingCtF32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_pressure_freezing_ct_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_pt0_from_t_u. */
    public static function pt0FromTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_pt0_from_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_pt0_from_t_f32_u. */
    public static function pt0FromTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_pt0_from_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_pt0_from_t_ice_u. */
    public static function pt0FromTIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_pt0_from_t_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_pt0_from_t_ice_f32_u. */
    public static function pt0FromTIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_pt0_from_t_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_pt_first_derivatives_u. */
    public static function ptFirstDerivativesMeasured(Measured $sa, Measured $ct): array
    {
        return Native::measured('rm_teos10_pt_first_derivatives_u', 'double', 2, [$sa, $ct]);
    }

    /** Calls rm_teos10_pt_first_derivatives_f32_u. */
    public static function ptFirstDerivativesF32Measured(Measured $sa, Measured $ct): array
    {
        return Native::measured('rm_teos10_pt_first_derivatives_f32_u', 'float', 2, [$sa, $ct]);
    }

    /** Calls rm_teos10_pt_from_ct_u. */
    public static function ptFromCtMeasured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_pt_from_ct_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_pt_from_ct_f32_u. */
    public static function ptFromCtF32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_pt_from_ct_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_pt_from_entropy_u. */
    public static function ptFromEntropyMeasured(Measured $sa, Measured $entropy): Result
    {
        return Native::measured('rm_teos10_pt_from_entropy_u', 'double', 1, [$sa, $entropy])[0];
    }

    /** Calls rm_teos10_pt_from_entropy_f32_u. */
    public static function ptFromEntropyF32Measured(Measured $sa, Measured $entropy): Result
    {
        return Native::measured('rm_teos10_pt_from_entropy_f32_u', 'float', 1, [$sa, $entropy])[0];
    }

    /** Calls rm_teos10_pt_from_t_u. */
    public static function ptFromTMeasured(Measured $sa, Measured $t, Measured $p, Measured $p_ref): Result
    {
        return Native::measured('rm_teos10_pt_from_t_u', 'double', 1, [$sa, $t, $p, $p_ref])[0];
    }

    /** Calls rm_teos10_pt_from_t_f32_u. */
    public static function ptFromTF32Measured(Measured $sa, Measured $t, Measured $p, Measured $p_ref): Result
    {
        return Native::measured('rm_teos10_pt_from_t_f32_u', 'float', 1, [$sa, $t, $p, $p_ref])[0];
    }

    /** Calls rm_teos10_pt_from_t_ice_u. */
    public static function ptFromTIceMeasured(Measured $t, Measured $p, Measured $p_ref): Result
    {
        return Native::measured('rm_teos10_pt_from_t_ice_u', 'double', 1, [$t, $p, $p_ref])[0];
    }

    /** Calls rm_teos10_pt_from_t_ice_f32_u. */
    public static function ptFromTIceF32Measured(Measured $t, Measured $p, Measured $p_ref): Result
    {
        return Native::measured('rm_teos10_pt_from_t_ice_f32_u', 'float', 1, [$t, $p, $p_ref])[0];
    }

    /** Calls rm_teos10_rho_u. */
    public static function rhoMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_rho_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_rho_f32_u. */
    public static function rhoF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_rho_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_rho_ice_u. */
    public static function rhoIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_rho_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_rho_ice_f32_u. */
    public static function rhoIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_rho_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_rho_t_u. */
    public static function rhoTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_rho_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_rho_t_f32_u. */
    public static function rhoTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_rho_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_sa_freezing_from_ct_u. */
    public static function saFreezingFromCtMeasured(Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_sa_freezing_from_ct_u', 'double', 1, [$ct, $p])[0];
    }

    /** Calls rm_teos10_sa_freezing_from_ct_f32_u. */
    public static function saFreezingFromCtF32Measured(Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_sa_freezing_from_ct_f32_u', 'float', 1, [$ct, $p])[0];
    }

    /** Calls rm_teos10_sa_freezing_from_t_u. */
    public static function saFreezingFromTMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_sa_freezing_from_t_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_sa_freezing_from_t_f32_u. */
    public static function saFreezingFromTF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_sa_freezing_from_t_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_sa_from_rho_u. */
    public static function saFromRhoMeasured(Measured $rho, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_sa_from_rho_u', 'double', 1, [$rho, $ct, $p])[0];
    }

    /** Calls rm_teos10_sa_from_rho_f32_u. */
    public static function saFromRhoF32Measured(Measured $rho, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_sa_from_rho_f32_u', 'float', 1, [$rho, $ct, $p])[0];
    }

    /** Calls rm_teos10_sa_from_sp_u. */
    public static function saFromSpMeasured(Measured $sp, Measured $delta_sa): Result
    {
        return Native::measured('rm_teos10_sa_from_sp_u', 'double', 1, [$sp, $delta_sa])[0];
    }

    /** Calls rm_teos10_sa_from_sp_f32_u. */
    public static function saFromSpF32Measured(Measured $sp, Measured $delta_sa): Result
    {
        return Native::measured('rm_teos10_sa_from_sp_f32_u', 'float', 1, [$sp, $delta_sa])[0];
    }

    /** Calls rm_teos10_sigma0_u. */
    public static function sigma0Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma0_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma0_f32_u. */
    public static function sigma0F32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma0_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma1_u. */
    public static function sigma1Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma1_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma1_f32_u. */
    public static function sigma1F32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma1_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma2_u. */
    public static function sigma2Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma2_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma2_f32_u. */
    public static function sigma2F32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma2_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma3_u. */
    public static function sigma3Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma3_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma3_f32_u. */
    public static function sigma3F32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma3_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma4_u. */
    public static function sigma4Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma4_u', 'double', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sigma4_f32_u. */
    public static function sigma4F32Measured(Measured $sa, Measured $ct): Result
    {
        return Native::measured('rm_teos10_sigma4_f32_u', 'float', 1, [$sa, $ct])[0];
    }

    /** Calls rm_teos10_sound_speed_u. */
    public static function soundSpeedMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_sound_speed_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_sound_speed_f32_u. */
    public static function soundSpeedF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_sound_speed_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_sound_speed_ice_u. */
    public static function soundSpeedIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_sound_speed_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_sound_speed_ice_f32_u. */
    public static function soundSpeedIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_sound_speed_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_sound_speed_t_u. */
    public static function soundSpeedTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_sound_speed_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_sound_speed_t_f32_u. */
    public static function soundSpeedTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_sound_speed_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_sp_from_sa_u. */
    public static function spFromSaMeasured(Measured $sa, Measured $delta_sa): Result
    {
        return Native::measured('rm_teos10_sp_from_sa_u', 'double', 1, [$sa, $delta_sa])[0];
    }

    /** Calls rm_teos10_sp_from_sa_f32_u. */
    public static function spFromSaF32Measured(Measured $sa, Measured $delta_sa): Result
    {
        return Native::measured('rm_teos10_sp_from_sa_f32_u', 'float', 1, [$sa, $delta_sa])[0];
    }

    /** Calls rm_teos10_sp_from_sr_u. */
    public static function spFromSrMeasured(Measured $sr): Result
    {
        return Native::measured('rm_teos10_sp_from_sr_u', 'double', 1, [$sr])[0];
    }

    /** Calls rm_teos10_sp_from_sr_f32_u. */
    public static function spFromSrF32Measured(Measured $sr): Result
    {
        return Native::measured('rm_teos10_sp_from_sr_f32_u', 'float', 1, [$sr])[0];
    }

    /** Calls rm_teos10_specvol_u. */
    public static function specvolMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_specvol_f32_u. */
    public static function specvolF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_specvol_anom_standard_u. */
    public static function specvolAnomStandardMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_anom_standard_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_specvol_anom_standard_f32_u. */
    public static function specvolAnomStandardF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_anom_standard_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_specvol_ice_u. */
    public static function specvolIceMeasured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_ice_u', 'double', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_specvol_ice_f32_u. */
    public static function specvolIceF32Measured(Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_ice_f32_u', 'float', 1, [$t, $p])[0];
    }

    /** Calls rm_teos10_specvol_t_u. */
    public static function specvolTMeasured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_t_u', 'double', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_specvol_t_f32_u. */
    public static function specvolTF32Measured(Measured $sa, Measured $t, Measured $p): Result
    {
        return Native::measured('rm_teos10_specvol_t_f32_u', 'float', 1, [$sa, $t, $p])[0];
    }

    /** Calls rm_teos10_sr_from_sp_u. */
    public static function srFromSpMeasured(Measured $sp): Result
    {
        return Native::measured('rm_teos10_sr_from_sp_u', 'double', 1, [$sp])[0];
    }

    /** Calls rm_teos10_sr_from_sp_f32_u. */
    public static function srFromSpF32Measured(Measured $sp): Result
    {
        return Native::measured('rm_teos10_sr_from_sp_f32_u', 'float', 1, [$sp])[0];
    }

    /** Calls rm_teos10_stability_ratio_u. */
    public static function stabilityRatioMeasured(Measured $sa1, Measured $ct1, Measured $p1, Measured $sa2, Measured $ct2, Measured $p2): Result
    {
        return Native::measured('rm_teos10_stability_ratio_u', 'double', 1, [$sa1, $ct1, $p1, $sa2, $ct2, $p2])[0];
    }

    /** Calls rm_teos10_stability_ratio_f32_u. */
    public static function stabilityRatioF32Measured(Measured $sa1, Measured $ct1, Measured $p1, Measured $sa2, Measured $ct2, Measured $p2): Result
    {
        return Native::measured('rm_teos10_stability_ratio_f32_u', 'float', 1, [$sa1, $ct1, $p1, $sa2, $ct2, $p2])[0];
    }

    /** Calls rm_teos10_t_freezing_u. */
    public static function tFreezingMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_freezing_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_t_freezing_f32_u. */
    public static function tFreezingF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_freezing_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_t_freezing_air_u. */
    public static function tFreezingAirMeasured(Measured $sa, Measured $p, Measured $saturation_fraction): Result
    {
        return Native::measured('rm_teos10_t_freezing_air_u', 'double', 1, [$sa, $p, $saturation_fraction])[0];
    }

    /** Calls rm_teos10_t_freezing_air_f32_u. */
    public static function tFreezingAirF32Measured(Measured $sa, Measured $p, Measured $saturation_fraction): Result
    {
        return Native::measured('rm_teos10_t_freezing_air_f32_u', 'float', 1, [$sa, $p, $saturation_fraction])[0];
    }

    /** Calls rm_teos10_t_freezing_dp_u. */
    public static function tFreezingDpMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_freezing_dp_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_t_freezing_dp_f32_u. */
    public static function tFreezingDpF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_freezing_dp_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_t_freezing_dsa_u. */
    public static function tFreezingDsaMeasured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_freezing_dsa_u', 'double', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_t_freezing_dsa_f32_u. */
    public static function tFreezingDsaF32Measured(Measured $sa, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_freezing_dsa_f32_u', 'float', 1, [$sa, $p])[0];
    }

    /** Calls rm_teos10_t_from_ct_u. */
    public static function tFromCtMeasured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_from_ct_u', 'double', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_t_from_ct_f32_u. */
    public static function tFromCtF32Measured(Measured $sa, Measured $ct, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_from_ct_f32_u', 'float', 1, [$sa, $ct, $p])[0];
    }

    /** Calls rm_teos10_t_from_pt0_ice_u. */
    public static function tFromPt0IceMeasured(Measured $pt0, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_from_pt0_ice_u', 'double', 1, [$pt0, $p])[0];
    }

    /** Calls rm_teos10_t_from_pt0_ice_f32_u. */
    public static function tFromPt0IceF32Measured(Measured $pt0, Measured $p): Result
    {
        return Native::measured('rm_teos10_t_from_pt0_ice_f32_u', 'float', 1, [$pt0, $p])[0];
    }

    /** Calls rm_teos10_turner_angle_u. */
    public static function turnerAngleMeasured(Measured $sa1, Measured $ct1, Measured $p1, Measured $sa2, Measured $ct2, Measured $p2): Result
    {
        return Native::measured('rm_teos10_turner_angle_u', 'double', 1, [$sa1, $ct1, $p1, $sa2, $ct2, $p2])[0];
    }

    /** Calls rm_teos10_turner_angle_f32_u. */
    public static function turnerAngleF32Measured(Measured $sa1, Measured $ct1, Measured $p1, Measured $sa2, Measured $ct2, Measured $p2): Result
    {
        return Native::measured('rm_teos10_turner_angle_f32_u', 'float', 1, [$sa1, $ct1, $p1, $sa2, $ct2, $p2])[0];
    }
}
