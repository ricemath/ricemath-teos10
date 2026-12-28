// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/*.h.
// A change of a header needs a new run of that tool.
import CRiceMathTeos10

extension Teos10 {
    /// Calls `rm_teos10_adiabatic_lapse_rate_ice`.
    public static func adiabaticLapseRateIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_adiabatic_lapse_rate_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_adiabatic_lapse_rate_ice_f32`.
    public static func adiabaticLapseRateIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_adiabatic_lapse_rate_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha`.
    public static func alpha(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_alpha(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_f32`.
    public static func alpha(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_alpha_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_on_beta`.
    public static func alphaOnBeta(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_alpha_on_beta(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_on_beta_f32`.
    public static func alphaOnBeta(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_alpha_on_beta_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_wrt_t`.
    public static func alphaWrtT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_alpha_wrt_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_wrt_t_f32`.
    public static func alphaWrtT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_alpha_wrt_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_wrt_t_ice`.
    public static func alphaWrtTIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_alpha_wrt_t_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_alpha_wrt_t_ice_f32`.
    public static func alphaWrtTIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_alpha_wrt_t_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_beta`.
    public static func beta(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_beta(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_beta_f32`.
    public static func beta(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_beta_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_beta_const_t`.
    public static func betaConstT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_beta_const_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_beta_const_t_f32`.
    public static func betaConstT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_beta_const_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_chem_potential_relative_t`.
    public static func chemPotentialRelativeT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_chem_potential_relative_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_chem_potential_relative_t_f32`.
    public static func chemPotentialRelativeT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_chem_potential_relative_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_chem_potential_water_ice`.
    public static func chemPotentialWaterIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_chem_potential_water_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_chem_potential_water_ice_f32`.
    public static func chemPotentialWaterIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_chem_potential_water_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_chem_potential_water_t`.
    public static func chemPotentialWaterT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_chem_potential_water_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_chem_potential_water_t_f32`.
    public static func chemPotentialWaterT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_chem_potential_water_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_coriolis`.
    public static func coriolis(_ lat: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_coriolis(lat, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_coriolis_f32`.
    public static func coriolis(_ lat: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_coriolis_f32(lat, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_cp_ice`.
    public static func cpIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_cp_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_cp_ice_f32`.
    public static func cpIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_cp_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_cp_t`.
    public static func cpT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_cp_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_cp_t_f32`.
    public static func cpT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_cp_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_first_derivatives`.
    public static func ctFirstDerivatives(_ sa: Double, _ pt: Double) throws -> Pair<Double> {
        let r: [Double] = try callOut(2) { o, d in rm_teos10_ct_first_derivatives(sa, pt, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_ct_first_derivatives_f32`.
    public static func ctFirstDerivatives(_ sa: Float, _ pt: Float) throws -> Pair<Float> {
        let r: [Float] = try callOut(2) { o, d in rm_teos10_ct_first_derivatives_f32(sa, pt, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_ct_first_derivatives_wrt_t`.
    public static func ctFirstDerivativesWrtT(_ sa: Double, _ t: Double, _ p: Double) throws -> Triple<Double> {
        let r: [Double] = try callOut(3) { o, d in rm_teos10_ct_first_derivatives_wrt_t(sa, t, p, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_ct_first_derivatives_wrt_t_f32`.
    public static func ctFirstDerivativesWrtT(_ sa: Float, _ t: Float, _ p: Float) throws -> Triple<Float> {
        let r: [Float] = try callOut(3) { o, d in rm_teos10_ct_first_derivatives_wrt_t_f32(sa, t, p, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_ct_freezing`.
    public static func ctFreezing(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_freezing(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_freezing_f32`.
    public static func ctFreezing(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_freezing_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_freezing_air`.
    public static func ctFreezingAir(_ sa: Double, _ p: Double, _ saturationFraction: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_freezing_air(sa, p, saturationFraction, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_freezing_air_f32`.
    public static func ctFreezingAir(_ sa: Float, _ p: Float, _ saturationFraction: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_freezing_air_f32(sa, p, saturationFraction, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_freezing_first_derivatives`.
    public static func ctFreezingFirstDerivatives(_ sa: Double, _ p: Double) throws -> Pair<Double> {
        let r: [Double] = try callOut(2) { o, d in rm_teos10_ct_freezing_first_derivatives(sa, p, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_ct_freezing_first_derivatives_f32`.
    public static func ctFreezingFirstDerivatives(_ sa: Float, _ p: Float) throws -> Pair<Float> {
        let r: [Float] = try callOut(2) { o, d in rm_teos10_ct_freezing_first_derivatives_f32(sa, p, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_ct_from_enthalpy`.
    public static func ctFromEnthalpy(_ sa: Double, _ h: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_from_enthalpy(sa, h, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_enthalpy_f32`.
    public static func ctFromEnthalpy(_ sa: Float, _ h: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_from_enthalpy_f32(sa, h, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_entropy`.
    public static func ctFromEntropy(_ sa: Double, _ entropy: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_from_entropy(sa, entropy, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_entropy_f32`.
    public static func ctFromEntropy(_ sa: Float, _ entropy: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_from_entropy_f32(sa, entropy, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_pt`.
    public static func ctFromPt(_ sa: Double, _ pt: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_from_pt(sa, pt, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_pt_f32`.
    public static func ctFromPt(_ sa: Float, _ pt: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_from_pt_f32(sa, pt, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_t`.
    public static func ctFromT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_from_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_from_t_f32`.
    public static func ctFromT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_from_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_maxdensity`.
    public static func ctMaxdensity(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_ct_maxdensity(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_ct_maxdensity_f32`.
    public static func ctMaxdensity(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_ct_maxdensity_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_dilution_coefficient_t`.
    public static func dilutionCoefficientT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_dilution_coefficient_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_dilution_coefficient_t_f32`.
    public static func dilutionCoefficientT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_dilution_coefficient_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_dynamic_enthalpy`.
    public static func dynamicEnthalpy(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_dynamic_enthalpy(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_dynamic_enthalpy_f32`.
    public static func dynamicEnthalpy(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_dynamic_enthalpy_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_enthalpy`.
    public static func enthalpy(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_enthalpy(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_enthalpy_f32`.
    public static func enthalpy(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_enthalpy_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_enthalpy_ice`.
    public static func enthalpyIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_enthalpy_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_enthalpy_ice_f32`.
    public static func enthalpyIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_enthalpy_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_enthalpy_t`.
    public static func enthalpyT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_enthalpy_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_enthalpy_t_f32`.
    public static func enthalpyT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_enthalpy_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_from_ct`.
    public static func entropyFromCt(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_entropy_from_ct(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_from_ct_f32`.
    public static func entropyFromCt(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_entropy_from_ct_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_from_pt`.
    public static func entropyFromPt(_ sa: Double, _ pt: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_entropy_from_pt(sa, pt, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_from_pt_f32`.
    public static func entropyFromPt(_ sa: Float, _ pt: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_entropy_from_pt_f32(sa, pt, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_ice`.
    public static func entropyIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_entropy_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_ice_f32`.
    public static func entropyIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_entropy_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_t`.
    public static func entropyT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_entropy_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_entropy_t_f32`.
    public static func entropyT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_entropy_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_frazil_properties`.
    public static func frazilProperties(_ saBulk: Double, _ hBulk: Double, _ p: Double) throws -> Triple<Double> {
        let r: [Double] = try callOut(3) { o, d in rm_teos10_frazil_properties(saBulk, hBulk, p, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_frazil_properties_f32`.
    public static func frazilProperties(_ saBulk: Float, _ hBulk: Float, _ p: Float) throws -> Triple<Float> {
        let r: [Float] = try callOut(3) { o, d in rm_teos10_frazil_properties_f32(saBulk, hBulk, p, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_frazil_properties_potential`.
    public static func frazilPropertiesPotential(_ saBulk: Double, _ hPotBulk: Double, _ p: Double) throws -> Triple<Double> {
        let r: [Double] = try callOut(3) { o, d in rm_teos10_frazil_properties_potential(saBulk, hPotBulk, p, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_frazil_properties_potential_f32`.
    public static func frazilPropertiesPotential(_ saBulk: Float, _ hPotBulk: Float, _ p: Float) throws -> Triple<Float> {
        let r: [Float] = try callOut(3) { o, d in rm_teos10_frazil_properties_potential_f32(saBulk, hPotBulk, p, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_frazil_ratios_adiabatic`.
    public static func frazilRatiosAdiabatic(_ sa: Double, _ p: Double, _ wIh: Double) throws -> Triple<Double> {
        let r: [Double] = try callOut(3) { o, d in rm_teos10_frazil_ratios_adiabatic(sa, p, wIh, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_frazil_ratios_adiabatic_f32`.
    public static func frazilRatiosAdiabatic(_ sa: Float, _ p: Float, _ wIh: Float) throws -> Triple<Float> {
        let r: [Float] = try callOut(3) { o, d in rm_teos10_frazil_ratios_adiabatic_f32(sa, p, wIh, o, d) }
        return Triple(first: r[0], second: r[1], third: r[2])
    }

    /// Calls `rm_teos10_geo_strf_dyn_height_trapz`.
    public static func geoStrfDynHeightTrapz(_ sa: [Double], _ ct: [Double], _ p: [Double], pRef: Double) throws -> [Double] {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Double]] = try callProfile(sa, ct, p, [sa.count]) { a, b, c, n, o, d in
            rm_teos10_geo_strf_dyn_height_trapz(a, b, c, n, pRef, o[0], d)
        }
        return r[0]
    }

    /// Calls `rm_teos10_geo_strf_dyn_height_trapz_f32`.
    public static func geoStrfDynHeightTrapz(_ sa: [Float], _ ct: [Float], _ p: [Float], pRef: Float) throws -> [Float] {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Float]] = try callProfile(sa, ct, p, [sa.count]) { a, b, c, n, o, d in
            rm_teos10_geo_strf_dyn_height_trapz_f32(a, b, c, n, pRef, o[0], d)
        }
        return r[0]
    }

    /// Calls `rm_teos10_geo_strf_montgomery_trapz`.
    public static func geoStrfMontgomeryTrapz(_ sa: [Double], _ ct: [Double], _ p: [Double], pRef: Double) throws -> [Double] {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Double]] = try callProfile(sa, ct, p, [sa.count]) { a, b, c, n, o, d in
            rm_teos10_geo_strf_montgomery_trapz(a, b, c, n, pRef, o[0], d)
        }
        return r[0]
    }

    /// Calls `rm_teos10_geo_strf_montgomery_trapz_f32`.
    public static func geoStrfMontgomeryTrapz(_ sa: [Float], _ ct: [Float], _ p: [Float], pRef: Float) throws -> [Float] {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Float]] = try callProfile(sa, ct, p, [sa.count]) { a, b, c, n, o, d in
            rm_teos10_geo_strf_montgomery_trapz_f32(a, b, c, n, pRef, o[0], d)
        }
        return r[0]
    }

    /// Calls `rm_teos10_geostrophic_velocity`.
    public static func geostrophicVelocity(_ strfA: Double, _ strfB: Double, _ distance: Double, _ lat: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_geostrophic_velocity(strfA, strfB, distance, lat, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_geostrophic_velocity_f32`.
    public static func geostrophicVelocity(_ strfA: Float, _ strfB: Float, _ distance: Float, _ lat: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_geostrophic_velocity_f32(strfA, strfB, distance, lat, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_gibbs`.
    public static func gibbs(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, _ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_gibbs(ns, nt, np, sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_gibbs_f32`.
    public static func gibbs(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, _ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_gibbs_f32(ns, nt, np, sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_gibbs_ice`.
    public static func gibbsIce(_ nt: UInt32, _ np: UInt32, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_gibbs_ice(nt, np, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_gibbs_ice_f32`.
    public static func gibbsIce(_ nt: UInt32, _ np: UInt32, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_gibbs_ice_f32(nt, np, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_grav`.
    public static func grav(_ lat: Double, _ z: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_grav(lat, z, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_grav_f32`.
    public static func grav(_ lat: Float, _ z: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_grav_f32(lat, z, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_helmholtz_energy_ice`.
    public static func helmholtzEnergyIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_helmholtz_energy_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_helmholtz_energy_ice_f32`.
    public static func helmholtzEnergyIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_helmholtz_energy_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_internal_energy`.
    public static func internalEnergy(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_internal_energy(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_internal_energy_f32`.
    public static func internalEnergy(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_internal_energy_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_internal_energy_ice`.
    public static func internalEnergyIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_internal_energy_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_internal_energy_ice_f32`.
    public static func internalEnergyIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_internal_energy_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_internal_energy_t`.
    public static func internalEnergyT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_internal_energy_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_internal_energy_t_f32`.
    public static func internalEnergyT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_internal_energy_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa`.
    public static func kappa(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_kappa(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_f32`.
    public static func kappa(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_kappa_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_const_t`.
    public static func kappaConstT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_kappa_const_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_const_t_f32`.
    public static func kappaConstT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_kappa_const_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_ice`.
    public static func kappaIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_kappa_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_ice_f32`.
    public static func kappaIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_kappa_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_t`.
    public static func kappaT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_kappa_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_t_f32`.
    public static func kappaT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_kappa_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_t_ice`.
    public static func kappaTIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_kappa_t_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_kappa_t_ice_f32`.
    public static func kappaTIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_kappa_t_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_latentheat_melting`.
    public static func latentheatMelting(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_latentheat_melting(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_latentheat_melting_f32`.
    public static func latentheatMelting(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_latentheat_melting_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_melting_ice_equilibrium_sa_ct_ratio`.
    public static func meltingIceEquilibriumSaCtRatio(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_melting_ice_equilibrium_sa_ct_ratio(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32`.
    public static func meltingIceEquilibriumSaCtRatio(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_melting_ice_into_seawater`.
    public static func meltingIceIntoSeawater(_ sa: Double, _ ct: Double, _ p: Double, _ wIh: Double, _ tIh: Double) throws -> Pair<Double> {
        let r: [Double] = try callOut(2) { o, d in rm_teos10_melting_ice_into_seawater(sa, ct, p, wIh, tIh, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_melting_ice_into_seawater_f32`.
    public static func meltingIceIntoSeawater(_ sa: Float, _ ct: Float, _ p: Float, _ wIh: Float, _ tIh: Float) throws -> Pair<Float> {
        let r: [Float] = try callOut(2) { o, d in rm_teos10_melting_ice_into_seawater_f32(sa, ct, p, wIh, tIh, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_melting_ice_sa_ct_ratio`.
    public static func meltingIceSaCtRatio(_ sa: Double, _ ct: Double, _ p: Double, _ tIh: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_melting_ice_sa_ct_ratio(sa, ct, p, tIh, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_melting_ice_sa_ct_ratio_f32`.
    public static func meltingIceSaCtRatio(_ sa: Float, _ ct: Float, _ p: Float, _ tIh: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_melting_ice_sa_ct_ratio_f32(sa, ct, p, tIh, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_n_squared`.
    public static func nSquared(_ sa1: Double, _ ct1: Double, _ p1: Double, _ sa2: Double, _ ct2: Double, _ p2: Double, _ grav: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_n_squared(sa1, ct1, p1, sa2, ct2, p2, grav, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_n_squared_f32`.
    public static func nSquared(_ sa1: Float, _ ct1: Float, _ p1: Float, _ sa2: Float, _ ct2: Float, _ p2: Float, _ grav: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_n_squared_f32(sa1, ct1, p1, sa2, ct2, p2, grav, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_n_squared_profile`.
    public static func nSquaredProfile(_ sa: [Double], _ ct: [Double], _ p: [Double], grav: Double) throws -> NSquaredProfile<Double> {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Double]] = try callProfile(sa, ct, p, [m, m]) { a, b, c, n, o, d in
            rm_teos10_n_squared_profile(a, b, c, n, grav, o[0], o[1], d)
        }
        return NSquaredProfile(n2: r[0], pMid: r[1])
    }

    /// Calls `rm_teos10_n_squared_profile_f32`.
    public static func nSquaredProfile(_ sa: [Float], _ ct: [Float], _ p: [Float], grav: Float) throws -> NSquaredProfile<Float> {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Float]] = try callProfile(sa, ct, p, [m, m]) { a, b, c, n, o, d in
            rm_teos10_n_squared_profile_f32(a, b, c, n, grav, o[0], o[1], d)
        }
        return NSquaredProfile(n2: r[0], pMid: r[1])
    }

    /// Calls `rm_teos10_pot_enthalpy_from_pt`.
    public static func potEnthalpyFromPt(_ sa: Double, _ pt: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pot_enthalpy_from_pt(sa, pt, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pot_enthalpy_from_pt_f32`.
    public static func potEnthalpyFromPt(_ sa: Float, _ pt: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pot_enthalpy_from_pt_f32(sa, pt, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pot_enthalpy_ice_freezing`.
    public static func potEnthalpyIceFreezing(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pot_enthalpy_ice_freezing(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pot_enthalpy_ice_freezing_f32`.
    public static func potEnthalpyIceFreezing(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pot_enthalpy_ice_freezing_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pressure_coefficient_ice`.
    public static func pressureCoefficientIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pressure_coefficient_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pressure_coefficient_ice_f32`.
    public static func pressureCoefficientIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pressure_coefficient_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pressure_freezing_ct`.
    public static func pressureFreezingCt(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pressure_freezing_ct(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pressure_freezing_ct_f32`.
    public static func pressureFreezingCt(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pressure_freezing_ct_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt0_from_t`.
    public static func pt0FromT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pt0_from_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt0_from_t_f32`.
    public static func pt0FromT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pt0_from_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt0_from_t_ice`.
    public static func pt0FromTIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pt0_from_t_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt0_from_t_ice_f32`.
    public static func pt0FromTIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pt0_from_t_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_first_derivatives`.
    public static func ptFirstDerivatives(_ sa: Double, _ ct: Double) throws -> Pair<Double> {
        let r: [Double] = try callOut(2) { o, d in rm_teos10_pt_first_derivatives(sa, ct, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_pt_first_derivatives_f32`.
    public static func ptFirstDerivatives(_ sa: Float, _ ct: Float) throws -> Pair<Float> {
        let r: [Float] = try callOut(2) { o, d in rm_teos10_pt_first_derivatives_f32(sa, ct, o, d) }
        return Pair(first: r[0], second: r[1])
    }

    /// Calls `rm_teos10_pt_from_ct`.
    public static func ptFromCt(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pt_from_ct(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_ct_f32`.
    public static func ptFromCt(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pt_from_ct_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_entropy`.
    public static func ptFromEntropy(_ sa: Double, _ entropy: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pt_from_entropy(sa, entropy, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_entropy_f32`.
    public static func ptFromEntropy(_ sa: Float, _ entropy: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pt_from_entropy_f32(sa, entropy, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_t`.
    public static func ptFromT(_ sa: Double, _ t: Double, _ p: Double, _ pRef: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pt_from_t(sa, t, p, pRef, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_t_f32`.
    public static func ptFromT(_ sa: Float, _ t: Float, _ p: Float, _ pRef: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pt_from_t_f32(sa, t, p, pRef, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_t_ice`.
    public static func ptFromTIce(_ t: Double, _ p: Double, _ pRef: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_pt_from_t_ice(t, p, pRef, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_pt_from_t_ice_f32`.
    public static func ptFromTIce(_ t: Float, _ p: Float, _ pRef: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_pt_from_t_ice_f32(t, p, pRef, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_rho`.
    public static func rho(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_rho(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_rho_f32`.
    public static func rho(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_rho_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_rho_ice`.
    public static func rhoIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_rho_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_rho_ice_f32`.
    public static func rhoIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_rho_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_rho_t`.
    public static func rhoT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_rho_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_rho_t_f32`.
    public static func rhoT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_rho_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_freezing_from_ct`.
    public static func saFreezingFromCt(_ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sa_freezing_from_ct(ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_freezing_from_ct_f32`.
    public static func saFreezingFromCt(_ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sa_freezing_from_ct_f32(ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_freezing_from_t`.
    public static func saFreezingFromT(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sa_freezing_from_t(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_freezing_from_t_f32`.
    public static func saFreezingFromT(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sa_freezing_from_t_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_from_rho`.
    public static func saFromRho(_ rho: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sa_from_rho(rho, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_from_rho_f32`.
    public static func saFromRho(_ rho: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sa_from_rho_f32(rho, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_from_sp`.
    public static func saFromSp(_ sp: Double, _ deltaSa: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sa_from_sp(sp, deltaSa, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sa_from_sp_f32`.
    public static func saFromSp(_ sp: Float, _ deltaSa: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sa_from_sp_f32(sp, deltaSa, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma0`.
    public static func sigma0(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sigma0(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma0_f32`.
    public static func sigma0(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sigma0_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma1`.
    public static func sigma1(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sigma1(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma1_f32`.
    public static func sigma1(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sigma1_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma2`.
    public static func sigma2(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sigma2(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma2_f32`.
    public static func sigma2(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sigma2_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma3`.
    public static func sigma3(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sigma3(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma3_f32`.
    public static func sigma3(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sigma3_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma4`.
    public static func sigma4(_ sa: Double, _ ct: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sigma4(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sigma4_f32`.
    public static func sigma4(_ sa: Float, _ ct: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sigma4_f32(sa, ct, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sound_speed`.
    public static func soundSpeed(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sound_speed(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sound_speed_f32`.
    public static func soundSpeed(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sound_speed_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sound_speed_ice`.
    public static func soundSpeedIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sound_speed_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sound_speed_ice_f32`.
    public static func soundSpeedIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sound_speed_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sound_speed_t`.
    public static func soundSpeedT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sound_speed_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sound_speed_t_f32`.
    public static func soundSpeedT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sound_speed_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sp_from_sa`.
    public static func spFromSa(_ sa: Double, _ deltaSa: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sp_from_sa(sa, deltaSa, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sp_from_sa_f32`.
    public static func spFromSa(_ sa: Float, _ deltaSa: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sp_from_sa_f32(sa, deltaSa, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sp_from_sr`.
    public static func spFromSr(_ sr: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sp_from_sr(sr, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sp_from_sr_f32`.
    public static func spFromSr(_ sr: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sp_from_sr_f32(sr, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol`.
    public static func specvol(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_specvol(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_f32`.
    public static func specvol(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_specvol_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_anom_standard`.
    public static func specvolAnomStandard(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_specvol_anom_standard(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_anom_standard_f32`.
    public static func specvolAnomStandard(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_specvol_anom_standard_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_ice`.
    public static func specvolIce(_ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_specvol_ice(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_ice_f32`.
    public static func specvolIce(_ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_specvol_ice_f32(t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_t`.
    public static func specvolT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_specvol_t(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_specvol_t_f32`.
    public static func specvolT(_ sa: Float, _ t: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_specvol_t_f32(sa, t, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sr_from_sp`.
    public static func srFromSp(_ sp: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_sr_from_sp(sp, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_sr_from_sp_f32`.
    public static func srFromSp(_ sp: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_sr_from_sp_f32(sp, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_stability_ratio`.
    public static func stabilityRatio(_ sa1: Double, _ ct1: Double, _ p1: Double, _ sa2: Double, _ ct2: Double, _ p2: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_stability_ratio(sa1, ct1, p1, sa2, ct2, p2, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_stability_ratio_f32`.
    public static func stabilityRatio(_ sa1: Float, _ ct1: Float, _ p1: Float, _ sa2: Float, _ ct2: Float, _ p2: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_stability_ratio_f32(sa1, ct1, p1, sa2, ct2, p2, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing`.
    public static func tFreezing(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_t_freezing(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_f32`.
    public static func tFreezing(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_t_freezing_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_air`.
    public static func tFreezingAir(_ sa: Double, _ p: Double, _ saturationFraction: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_t_freezing_air(sa, p, saturationFraction, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_air_f32`.
    public static func tFreezingAir(_ sa: Float, _ p: Float, _ saturationFraction: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_t_freezing_air_f32(sa, p, saturationFraction, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_dp`.
    public static func tFreezingDp(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_t_freezing_dp(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_dp_f32`.
    public static func tFreezingDp(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_t_freezing_dp_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_dsa`.
    public static func tFreezingDsa(_ sa: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_t_freezing_dsa(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_freezing_dsa_f32`.
    public static func tFreezingDsa(_ sa: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_t_freezing_dsa_f32(sa, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_from_ct`.
    public static func tFromCt(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_t_from_ct(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_from_ct_f32`.
    public static func tFromCt(_ sa: Float, _ ct: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_t_from_ct_f32(sa, ct, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_from_pt0_ice`.
    public static func tFromPt0Ice(_ pt0: Double, _ p: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_t_from_pt0_ice(pt0, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_t_from_pt0_ice_f32`.
    public static func tFromPt0Ice(_ pt0: Float, _ p: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_t_from_pt0_ice_f32(pt0, p, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_turner_angle`.
    public static func turnerAngle(_ sa1: Double, _ ct1: Double, _ p1: Double, _ sa2: Double, _ ct2: Double, _ p2: Double) throws -> Double {
        let r: [Double] = try callOut(1) { o, d in rm_teos10_turner_angle(sa1, ct1, p1, sa2, ct2, p2, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_turner_angle_f32`.
    public static func turnerAngle(_ sa1: Float, _ ct1: Float, _ p1: Float, _ sa2: Float, _ ct2: Float, _ p2: Float) throws -> Float {
        let r: [Float] = try callOut(1) { o, d in rm_teos10_turner_angle_f32(sa1, ct1, p1, sa2, ct2, p2, o, d) }
        return r[0]
    }

    /// Calls `rm_teos10_turner_profile`.
    public static func turnerProfile(_ sa: [Double], _ ct: [Double], _ p: [Double]) throws -> TurnerProfile<Double> {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Double]] = try callProfile(sa, ct, p, [m, m, m]) { a, b, c, n, o, d in
            rm_teos10_turner_profile(a, b, c, n, o[0], o[1], o[2], d)
        }
        return TurnerProfile(tu: r[0], rsubRho: r[1], pMid: r[2])
    }

    /// Calls `rm_teos10_turner_profile_f32`.
    public static func turnerProfile(_ sa: [Float], _ ct: [Float], _ p: [Float]) throws -> TurnerProfile<Float> {
        let m = Swift.max(sa.count - 1, 0)
        let r: [[Float]] = try callProfile(sa, ct, p, [m, m, m]) { a, b, c, n, o, d in
            rm_teos10_turner_profile_f32(a, b, c, n, o[0], o[1], o[2], d)
        }
        return TurnerProfile(tu: r[0], rsubRho: r[1], pMid: r[2])
    }

}
