// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/*.h.
// A change of a header needs a new run of that tool.
import CRiceMathTeos10

extension Teos10 {
    /// Calls `rm_teos10_adiabatic_lapse_rate_ice_u`.
    public static func adiabaticLapseRateIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_adiabatic_lapse_rate_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_adiabatic_lapse_rate_ice_f32_u`.
    public static func adiabaticLapseRateIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_adiabatic_lapse_rate_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_u`.
    public static func alpha(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_alpha_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_f32_u`.
    public static func alpha(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_alpha_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_on_beta_u`.
    public static func alphaOnBeta(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_alpha_on_beta_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_on_beta_f32_u`.
    public static func alphaOnBeta(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_alpha_on_beta_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_wrt_t_u`.
    public static func alphaWrtT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_alpha_wrt_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_wrt_t_f32_u`.
    public static func alphaWrtT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_alpha_wrt_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_wrt_t_ice_u`.
    public static func alphaWrtTIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_alpha_wrt_t_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_alpha_wrt_t_ice_f32_u`.
    public static func alphaWrtTIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_alpha_wrt_t_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_beta_u`.
    public static func beta(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_beta_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_beta_f32_u`.
    public static func beta(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_beta_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_beta_const_t_u`.
    public static func betaConstT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_beta_const_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_beta_const_t_f32_u`.
    public static func betaConstT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_beta_const_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_chem_potential_relative_t_u`.
    public static func chemPotentialRelativeT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_chem_potential_relative_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_chem_potential_relative_t_f32_u`.
    public static func chemPotentialRelativeT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_chem_potential_relative_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_chem_potential_water_ice_u`.
    public static func chemPotentialWaterIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_chem_potential_water_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_chem_potential_water_ice_f32_u`.
    public static func chemPotentialWaterIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_chem_potential_water_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_chem_potential_water_t_u`.
    public static func chemPotentialWaterT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_chem_potential_water_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_chem_potential_water_t_f32_u`.
    public static func chemPotentialWaterT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_chem_potential_water_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_coriolis_u`.
    public static func coriolis(_ lat: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_coriolis_u(lat.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_coriolis_f32_u`.
    public static func coriolis(_ lat: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_coriolis_f32_u(lat.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_cp_ice_u`.
    public static func cpIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_cp_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_cp_ice_f32_u`.
    public static func cpIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_cp_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_cp_t_u`.
    public static func cpT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_cp_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_cp_t_f32_u`.
    public static func cpT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_cp_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_first_derivatives_u`.
    public static func ctFirstDerivatives(_ sa: Measured<Double>, _ pt: Measured<Double>) throws -> Pair<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 2) { o, d in rm_teos10_ct_first_derivatives_u(sa.c, pt.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_ct_first_derivatives_f32_u`.
    public static func ctFirstDerivatives(_ sa: Measured<Float>, _ pt: Measured<Float>) throws -> Pair<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 2) { o, d in rm_teos10_ct_first_derivatives_f32_u(sa.c, pt.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_ct_first_derivatives_wrt_t_u`.
    public static func ctFirstDerivativesWrtT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> Triple<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 3) { o, d in rm_teos10_ct_first_derivatives_wrt_t_u(sa.c, t.c, p.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_ct_first_derivatives_wrt_t_f32_u`.
    public static func ctFirstDerivativesWrtT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> Triple<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 3) { o, d in rm_teos10_ct_first_derivatives_wrt_t_f32_u(sa.c, t.c, p.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_ct_freezing_u`.
    public static func ctFreezing(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_freezing_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_freezing_f32_u`.
    public static func ctFreezing(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_freezing_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_freezing_air_u`.
    public static func ctFreezingAir(_ sa: Measured<Double>, _ p: Measured<Double>, _ saturationFraction: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_freezing_air_u(sa.c, p.c, saturationFraction.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_freezing_air_f32_u`.
    public static func ctFreezingAir(_ sa: Measured<Float>, _ p: Measured<Float>, _ saturationFraction: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_freezing_air_f32_u(sa.c, p.c, saturationFraction.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_freezing_first_derivatives_u`.
    public static func ctFreezingFirstDerivatives(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> Pair<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 2) { o, d in rm_teos10_ct_freezing_first_derivatives_u(sa.c, p.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_ct_freezing_first_derivatives_f32_u`.
    public static func ctFreezingFirstDerivatives(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> Pair<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 2) { o, d in rm_teos10_ct_freezing_first_derivatives_f32_u(sa.c, p.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_ct_from_enthalpy_u`.
    public static func ctFromEnthalpy(_ sa: Measured<Double>, _ h: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_from_enthalpy_u(sa.c, h.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_enthalpy_f32_u`.
    public static func ctFromEnthalpy(_ sa: Measured<Float>, _ h: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_from_enthalpy_f32_u(sa.c, h.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_entropy_u`.
    public static func ctFromEntropy(_ sa: Measured<Double>, _ entropy: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_from_entropy_u(sa.c, entropy.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_entropy_f32_u`.
    public static func ctFromEntropy(_ sa: Measured<Float>, _ entropy: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_from_entropy_f32_u(sa.c, entropy.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_pt_u`.
    public static func ctFromPt(_ sa: Measured<Double>, _ pt: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_from_pt_u(sa.c, pt.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_pt_f32_u`.
    public static func ctFromPt(_ sa: Measured<Float>, _ pt: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_from_pt_f32_u(sa.c, pt.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_t_u`.
    public static func ctFromT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_from_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_from_t_f32_u`.
    public static func ctFromT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_from_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_maxdensity_u`.
    public static func ctMaxdensity(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_ct_maxdensity_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_ct_maxdensity_f32_u`.
    public static func ctMaxdensity(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_ct_maxdensity_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_dilution_coefficient_t_u`.
    public static func dilutionCoefficientT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_dilution_coefficient_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_dilution_coefficient_t_f32_u`.
    public static func dilutionCoefficientT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_dilution_coefficient_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_dynamic_enthalpy_u`.
    public static func dynamicEnthalpy(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_dynamic_enthalpy_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_dynamic_enthalpy_f32_u`.
    public static func dynamicEnthalpy(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_dynamic_enthalpy_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_enthalpy_u`.
    public static func enthalpy(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_enthalpy_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_enthalpy_f32_u`.
    public static func enthalpy(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_enthalpy_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_enthalpy_ice_u`.
    public static func enthalpyIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_enthalpy_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_enthalpy_ice_f32_u`.
    public static func enthalpyIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_enthalpy_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_enthalpy_t_u`.
    public static func enthalpyT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_enthalpy_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_enthalpy_t_f32_u`.
    public static func enthalpyT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_enthalpy_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_from_ct_u`.
    public static func entropyFromCt(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_entropy_from_ct_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_from_ct_f32_u`.
    public static func entropyFromCt(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_entropy_from_ct_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_from_pt_u`.
    public static func entropyFromPt(_ sa: Measured<Double>, _ pt: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_entropy_from_pt_u(sa.c, pt.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_from_pt_f32_u`.
    public static func entropyFromPt(_ sa: Measured<Float>, _ pt: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_entropy_from_pt_f32_u(sa.c, pt.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_ice_u`.
    public static func entropyIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_entropy_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_ice_f32_u`.
    public static func entropyIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_entropy_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_t_u`.
    public static func entropyT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_entropy_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_entropy_t_f32_u`.
    public static func entropyT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_entropy_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_frazil_properties_u`.
    public static func frazilProperties(_ saBulk: Measured<Double>, _ hBulk: Measured<Double>, _ p: Measured<Double>) throws -> Triple<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 3) { o, d in rm_teos10_frazil_properties_u(saBulk.c, hBulk.c, p.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_frazil_properties_f32_u`.
    public static func frazilProperties(_ saBulk: Measured<Float>, _ hBulk: Measured<Float>, _ p: Measured<Float>) throws -> Triple<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 3) { o, d in rm_teos10_frazil_properties_f32_u(saBulk.c, hBulk.c, p.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_frazil_properties_potential_u`.
    public static func frazilPropertiesPotential(_ saBulk: Measured<Double>, _ hPotBulk: Measured<Double>, _ p: Measured<Double>) throws -> Triple<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 3) { o, d in rm_teos10_frazil_properties_potential_u(saBulk.c, hPotBulk.c, p.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_frazil_properties_potential_f32_u`.
    public static func frazilPropertiesPotential(_ saBulk: Measured<Float>, _ hPotBulk: Measured<Float>, _ p: Measured<Float>) throws -> Triple<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 3) { o, d in rm_teos10_frazil_properties_potential_f32_u(saBulk.c, hPotBulk.c, p.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_frazil_ratios_adiabatic_u`.
    public static func frazilRatiosAdiabatic(_ sa: Measured<Double>, _ p: Measured<Double>, _ wIh: Measured<Double>) throws -> Triple<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 3) { o, d in rm_teos10_frazil_ratios_adiabatic_u(sa.c, p.c, wIh.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_frazil_ratios_adiabatic_f32_u`.
    public static func frazilRatiosAdiabatic(_ sa: Measured<Float>, _ p: Measured<Float>, _ wIh: Measured<Float>) throws -> Triple<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 3) { o, d in rm_teos10_frazil_ratios_adiabatic_f32_u(sa.c, p.c, wIh.c, o, d) }
        return Triple(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]), third: MeasuredOut(r[2]))
    }

    /// Calls `rm_teos10_geostrophic_velocity_u`.
    public static func geostrophicVelocity(_ strfA: Measured<Double>, _ strfB: Measured<Double>, _ distance: Measured<Double>, _ lat: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_geostrophic_velocity_u(strfA.c, strfB.c, distance.c, lat.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_geostrophic_velocity_f32_u`.
    public static func geostrophicVelocity(_ strfA: Measured<Float>, _ strfB: Measured<Float>, _ distance: Measured<Float>, _ lat: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_geostrophic_velocity_f32_u(strfA.c, strfB.c, distance.c, lat.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_gibbs_u`.
    public static func gibbs(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, _ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_gibbs_u(ns, nt, np, sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_gibbs_f32_u`.
    public static func gibbs(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, _ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_gibbs_f32_u(ns, nt, np, sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_gibbs_ice_u`.
    public static func gibbsIce(_ nt: UInt32, _ np: UInt32, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_gibbs_ice_u(nt, np, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_gibbs_ice_f32_u`.
    public static func gibbsIce(_ nt: UInt32, _ np: UInt32, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_gibbs_ice_f32_u(nt, np, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_grav_u`.
    public static func grav(_ lat: Measured<Double>, _ z: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_grav_u(lat.c, z.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_grav_f32_u`.
    public static func grav(_ lat: Measured<Float>, _ z: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_grav_f32_u(lat.c, z.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_helmholtz_energy_ice_u`.
    public static func helmholtzEnergyIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_helmholtz_energy_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_helmholtz_energy_ice_f32_u`.
    public static func helmholtzEnergyIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_helmholtz_energy_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_internal_energy_u`.
    public static func internalEnergy(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_internal_energy_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_internal_energy_f32_u`.
    public static func internalEnergy(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_internal_energy_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_internal_energy_ice_u`.
    public static func internalEnergyIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_internal_energy_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_internal_energy_ice_f32_u`.
    public static func internalEnergyIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_internal_energy_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_internal_energy_t_u`.
    public static func internalEnergyT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_internal_energy_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_internal_energy_t_f32_u`.
    public static func internalEnergyT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_internal_energy_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_u`.
    public static func kappa(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_kappa_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_f32_u`.
    public static func kappa(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_kappa_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_const_t_u`.
    public static func kappaConstT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_kappa_const_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_const_t_f32_u`.
    public static func kappaConstT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_kappa_const_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_ice_u`.
    public static func kappaIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_kappa_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_ice_f32_u`.
    public static func kappaIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_kappa_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_t_u`.
    public static func kappaT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_kappa_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_t_f32_u`.
    public static func kappaT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_kappa_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_t_ice_u`.
    public static func kappaTIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_kappa_t_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_kappa_t_ice_f32_u`.
    public static func kappaTIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_kappa_t_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_latentheat_melting_u`.
    public static func latentheatMelting(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_latentheat_melting_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_latentheat_melting_f32_u`.
    public static func latentheatMelting(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_latentheat_melting_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_u`.
    public static func meltingIceEquilibriumSaCtRatio(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_melting_ice_equilibrium_sa_ct_ratio_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32_u`.
    public static func meltingIceEquilibriumSaCtRatio(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_melting_ice_into_seawater_u`.
    public static func meltingIceIntoSeawater(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>, _ wIh: Measured<Double>, _ tIh: Measured<Double>) throws -> Pair<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 2) { o, d in rm_teos10_melting_ice_into_seawater_u(sa.c, ct.c, p.c, wIh.c, tIh.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_melting_ice_into_seawater_f32_u`.
    public static func meltingIceIntoSeawater(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>, _ wIh: Measured<Float>, _ tIh: Measured<Float>) throws -> Pair<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 2) { o, d in rm_teos10_melting_ice_into_seawater_f32_u(sa.c, ct.c, p.c, wIh.c, tIh.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_melting_ice_sa_ct_ratio_u`.
    public static func meltingIceSaCtRatio(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>, _ tIh: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_melting_ice_sa_ct_ratio_u(sa.c, ct.c, p.c, tIh.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_melting_ice_sa_ct_ratio_f32_u`.
    public static func meltingIceSaCtRatio(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>, _ tIh: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_melting_ice_sa_ct_ratio_f32_u(sa.c, ct.c, p.c, tIh.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_n_squared_u`.
    public static func nSquared(_ sa1: Measured<Double>, _ ct1: Measured<Double>, _ p1: Measured<Double>, _ sa2: Measured<Double>, _ ct2: Measured<Double>, _ p2: Measured<Double>, _ grav: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_n_squared_u(sa1.c, ct1.c, p1.c, sa2.c, ct2.c, p2.c, grav.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_n_squared_f32_u`.
    public static func nSquared(_ sa1: Measured<Float>, _ ct1: Measured<Float>, _ p1: Measured<Float>, _ sa2: Measured<Float>, _ ct2: Measured<Float>, _ p2: Measured<Float>, _ grav: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_n_squared_f32_u(sa1.c, ct1.c, p1.c, sa2.c, ct2.c, p2.c, grav.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pot_enthalpy_from_pt_u`.
    public static func potEnthalpyFromPt(_ sa: Measured<Double>, _ pt: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pot_enthalpy_from_pt_u(sa.c, pt.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pot_enthalpy_from_pt_f32_u`.
    public static func potEnthalpyFromPt(_ sa: Measured<Float>, _ pt: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pot_enthalpy_from_pt_f32_u(sa.c, pt.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pot_enthalpy_ice_freezing_u`.
    public static func potEnthalpyIceFreezing(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pot_enthalpy_ice_freezing_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pot_enthalpy_ice_freezing_f32_u`.
    public static func potEnthalpyIceFreezing(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pot_enthalpy_ice_freezing_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pressure_coefficient_ice_u`.
    public static func pressureCoefficientIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pressure_coefficient_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pressure_coefficient_ice_f32_u`.
    public static func pressureCoefficientIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pressure_coefficient_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pressure_freezing_ct_u`.
    public static func pressureFreezingCt(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pressure_freezing_ct_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pressure_freezing_ct_f32_u`.
    public static func pressureFreezingCt(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pressure_freezing_ct_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt0_from_t_u`.
    public static func pt0FromT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pt0_from_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt0_from_t_f32_u`.
    public static func pt0FromT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pt0_from_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt0_from_t_ice_u`.
    public static func pt0FromTIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pt0_from_t_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt0_from_t_ice_f32_u`.
    public static func pt0FromTIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pt0_from_t_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_first_derivatives_u`.
    public static func ptFirstDerivatives(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> Pair<MeasuredOut<Double>> {
        let r = try callStruct(rm_measured_out(), 2) { o, d in rm_teos10_pt_first_derivatives_u(sa.c, ct.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_pt_first_derivatives_f32_u`.
    public static func ptFirstDerivatives(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> Pair<MeasuredOut<Float>> {
        let r = try callStruct(rm_measured_out_f32(), 2) { o, d in rm_teos10_pt_first_derivatives_f32_u(sa.c, ct.c, o, d) }
        return Pair(first: MeasuredOut(r[0]), second: MeasuredOut(r[1]))
    }

    /// Calls `rm_teos10_pt_from_ct_u`.
    public static func ptFromCt(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pt_from_ct_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_ct_f32_u`.
    public static func ptFromCt(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pt_from_ct_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_entropy_u`.
    public static func ptFromEntropy(_ sa: Measured<Double>, _ entropy: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pt_from_entropy_u(sa.c, entropy.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_entropy_f32_u`.
    public static func ptFromEntropy(_ sa: Measured<Float>, _ entropy: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pt_from_entropy_f32_u(sa.c, entropy.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_t_u`.
    public static func ptFromT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>, _ pRef: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pt_from_t_u(sa.c, t.c, p.c, pRef.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_t_f32_u`.
    public static func ptFromT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>, _ pRef: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pt_from_t_f32_u(sa.c, t.c, p.c, pRef.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_t_ice_u`.
    public static func ptFromTIce(_ t: Measured<Double>, _ p: Measured<Double>, _ pRef: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_pt_from_t_ice_u(t.c, p.c, pRef.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_pt_from_t_ice_f32_u`.
    public static func ptFromTIce(_ t: Measured<Float>, _ p: Measured<Float>, _ pRef: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_pt_from_t_ice_f32_u(t.c, p.c, pRef.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_rho_u`.
    public static func rho(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_rho_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_rho_f32_u`.
    public static func rho(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_rho_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_rho_ice_u`.
    public static func rhoIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_rho_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_rho_ice_f32_u`.
    public static func rhoIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_rho_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_rho_t_u`.
    public static func rhoT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_rho_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_rho_t_f32_u`.
    public static func rhoT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_rho_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_freezing_from_ct_u`.
    public static func saFreezingFromCt(_ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sa_freezing_from_ct_u(ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_freezing_from_ct_f32_u`.
    public static func saFreezingFromCt(_ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sa_freezing_from_ct_f32_u(ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_freezing_from_t_u`.
    public static func saFreezingFromT(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sa_freezing_from_t_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_freezing_from_t_f32_u`.
    public static func saFreezingFromT(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sa_freezing_from_t_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_from_rho_u`.
    public static func saFromRho(_ rho: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sa_from_rho_u(rho.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_from_rho_f32_u`.
    public static func saFromRho(_ rho: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sa_from_rho_f32_u(rho.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_from_sp_u`.
    public static func saFromSp(_ sp: Measured<Double>, _ deltaSa: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sa_from_sp_u(sp.c, deltaSa.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sa_from_sp_f32_u`.
    public static func saFromSp(_ sp: Measured<Float>, _ deltaSa: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sa_from_sp_f32_u(sp.c, deltaSa.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma0_u`.
    public static func sigma0(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sigma0_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma0_f32_u`.
    public static func sigma0(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sigma0_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma1_u`.
    public static func sigma1(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sigma1_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma1_f32_u`.
    public static func sigma1(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sigma1_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma2_u`.
    public static func sigma2(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sigma2_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma2_f32_u`.
    public static func sigma2(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sigma2_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma3_u`.
    public static func sigma3(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sigma3_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma3_f32_u`.
    public static func sigma3(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sigma3_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma4_u`.
    public static func sigma4(_ sa: Measured<Double>, _ ct: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sigma4_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sigma4_f32_u`.
    public static func sigma4(_ sa: Measured<Float>, _ ct: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sigma4_f32_u(sa.c, ct.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sound_speed_u`.
    public static func soundSpeed(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sound_speed_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sound_speed_f32_u`.
    public static func soundSpeed(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sound_speed_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sound_speed_ice_u`.
    public static func soundSpeedIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sound_speed_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sound_speed_ice_f32_u`.
    public static func soundSpeedIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sound_speed_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sound_speed_t_u`.
    public static func soundSpeedT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sound_speed_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sound_speed_t_f32_u`.
    public static func soundSpeedT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sound_speed_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sp_from_sa_u`.
    public static func spFromSa(_ sa: Measured<Double>, _ deltaSa: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sp_from_sa_u(sa.c, deltaSa.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sp_from_sa_f32_u`.
    public static func spFromSa(_ sa: Measured<Float>, _ deltaSa: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sp_from_sa_f32_u(sa.c, deltaSa.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sp_from_sr_u`.
    public static func spFromSr(_ sr: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sp_from_sr_u(sr.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sp_from_sr_f32_u`.
    public static func spFromSr(_ sr: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sp_from_sr_f32_u(sr.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_u`.
    public static func specvol(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_specvol_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_f32_u`.
    public static func specvol(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_specvol_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_anom_standard_u`.
    public static func specvolAnomStandard(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_specvol_anom_standard_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_anom_standard_f32_u`.
    public static func specvolAnomStandard(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_specvol_anom_standard_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_ice_u`.
    public static func specvolIce(_ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_specvol_ice_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_ice_f32_u`.
    public static func specvolIce(_ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_specvol_ice_f32_u(t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_t_u`.
    public static func specvolT(_ sa: Measured<Double>, _ t: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_specvol_t_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_specvol_t_f32_u`.
    public static func specvolT(_ sa: Measured<Float>, _ t: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_specvol_t_f32_u(sa.c, t.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sr_from_sp_u`.
    public static func srFromSp(_ sp: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_sr_from_sp_u(sp.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_sr_from_sp_f32_u`.
    public static func srFromSp(_ sp: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_sr_from_sp_f32_u(sp.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_stability_ratio_u`.
    public static func stabilityRatio(_ sa1: Measured<Double>, _ ct1: Measured<Double>, _ p1: Measured<Double>, _ sa2: Measured<Double>, _ ct2: Measured<Double>, _ p2: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_stability_ratio_u(sa1.c, ct1.c, p1.c, sa2.c, ct2.c, p2.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_stability_ratio_f32_u`.
    public static func stabilityRatio(_ sa1: Measured<Float>, _ ct1: Measured<Float>, _ p1: Measured<Float>, _ sa2: Measured<Float>, _ ct2: Measured<Float>, _ p2: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_stability_ratio_f32_u(sa1.c, ct1.c, p1.c, sa2.c, ct2.c, p2.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_u`.
    public static func tFreezing(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_t_freezing_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_f32_u`.
    public static func tFreezing(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_t_freezing_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_air_u`.
    public static func tFreezingAir(_ sa: Measured<Double>, _ p: Measured<Double>, _ saturationFraction: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_t_freezing_air_u(sa.c, p.c, saturationFraction.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_air_f32_u`.
    public static func tFreezingAir(_ sa: Measured<Float>, _ p: Measured<Float>, _ saturationFraction: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_t_freezing_air_f32_u(sa.c, p.c, saturationFraction.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_dp_u`.
    public static func tFreezingDp(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_t_freezing_dp_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_dp_f32_u`.
    public static func tFreezingDp(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_t_freezing_dp_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_dsa_u`.
    public static func tFreezingDsa(_ sa: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_t_freezing_dsa_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_freezing_dsa_f32_u`.
    public static func tFreezingDsa(_ sa: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_t_freezing_dsa_f32_u(sa.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_from_ct_u`.
    public static func tFromCt(_ sa: Measured<Double>, _ ct: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_t_from_ct_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_from_ct_f32_u`.
    public static func tFromCt(_ sa: Measured<Float>, _ ct: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_t_from_ct_f32_u(sa.c, ct.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_from_pt0_ice_u`.
    public static func tFromPt0Ice(_ pt0: Measured<Double>, _ p: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_t_from_pt0_ice_u(pt0.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_t_from_pt0_ice_f32_u`.
    public static func tFromPt0Ice(_ pt0: Measured<Float>, _ p: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_t_from_pt0_ice_f32_u(pt0.c, p.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_turner_angle_u`.
    public static func turnerAngle(_ sa1: Measured<Double>, _ ct1: Measured<Double>, _ p1: Measured<Double>, _ sa2: Measured<Double>, _ ct2: Measured<Double>, _ p2: Measured<Double>) throws -> MeasuredOut<Double> {
        let r = try callStruct(rm_measured_out(), 1) { o, d in rm_teos10_turner_angle_u(sa1.c, ct1.c, p1.c, sa2.c, ct2.c, p2.c, o, d) }
        return MeasuredOut(r[0])
    }

    /// Calls `rm_teos10_turner_angle_f32_u`.
    public static func turnerAngle(_ sa1: Measured<Float>, _ ct1: Measured<Float>, _ p1: Measured<Float>, _ sa2: Measured<Float>, _ ct2: Measured<Float>, _ p2: Measured<Float>) throws -> MeasuredOut<Float> {
        let r = try callStruct(rm_measured_out_f32(), 1) { o, d in rm_teos10_turner_angle_f32_u(sa1.c, ct1.c, p1.c, sa2.c, ct2.c, p2.c, o, d) }
        return MeasuredOut(r[0])
    }

}
