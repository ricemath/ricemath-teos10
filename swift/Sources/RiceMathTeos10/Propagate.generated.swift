// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/*.h.
// A change of a header needs a new run of that tool.
import CRiceMathTeos10

extension Teos10 {
    /// Calls `rm_teos10_adiabatic_lapse_rate_ice_propagate`.
    public static func adiabaticLapseRateIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_adiabatic_lapse_rate_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_adiabatic_lapse_rate_ice_propagate_f32`.
    public static func adiabaticLapseRateIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_adiabatic_lapse_rate_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_propagate`.
    public static func alphaPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_propagate_f32`.
    public static func alphaPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_on_beta_propagate`.
    public static func alphaOnBetaPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_on_beta_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_on_beta_propagate_f32`.
    public static func alphaOnBetaPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_on_beta_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_wrt_t_propagate`.
    public static func alphaWrtTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_wrt_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_wrt_t_propagate_f32`.
    public static func alphaWrtTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_wrt_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_wrt_t_ice_propagate`.
    public static func alphaWrtTIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_wrt_t_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_alpha_wrt_t_ice_propagate_f32`.
    public static func alphaWrtTIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_alpha_wrt_t_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_beta_propagate`.
    public static func betaPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_beta_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_beta_propagate_f32`.
    public static func betaPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_beta_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_beta_const_t_propagate`.
    public static func betaConstTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_beta_const_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_beta_const_t_propagate_f32`.
    public static func betaConstTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_beta_const_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_chem_potential_relative_t_propagate`.
    public static func chemPotentialRelativeTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_chem_potential_relative_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_chem_potential_relative_t_propagate_f32`.
    public static func chemPotentialRelativeTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_chem_potential_relative_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_chem_potential_water_ice_propagate`.
    public static func chemPotentialWaterIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_chem_potential_water_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_chem_potential_water_ice_propagate_f32`.
    public static func chemPotentialWaterIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_chem_potential_water_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_chem_potential_water_t_propagate`.
    public static func chemPotentialWaterTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_chem_potential_water_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_chem_potential_water_t_propagate_f32`.
    public static func chemPotentialWaterTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_chem_potential_water_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_coriolis_propagate`.
    public static func coriolisPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 1, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_coriolis_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_coriolis_propagate_f32`.
    public static func coriolisPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 1, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_coriolis_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_cp_ice_propagate`.
    public static func cpIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_cp_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_cp_ice_propagate_f32`.
    public static func cpIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_cp_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_cp_t_propagate`.
    public static func cpTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_cp_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_cp_t_propagate_f32`.
    public static func cpTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_cp_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_first_derivatives_propagate`.
    public static func ctFirstDerivativesPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_first_derivatives_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_first_derivatives_propagate_f32`.
    public static func ctFirstDerivativesPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_first_derivatives_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_first_derivatives_wrt_t_propagate`.
    public static func ctFirstDerivativesWrtTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_first_derivatives_wrt_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_first_derivatives_wrt_t_propagate_f32`.
    public static func ctFirstDerivativesWrtTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_first_derivatives_wrt_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_freezing_propagate`.
    public static func ctFreezingPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_freezing_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_freezing_propagate_f32`.
    public static func ctFreezingPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_freezing_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_freezing_air_propagate`.
    public static func ctFreezingAirPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_freezing_air_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_freezing_air_propagate_f32`.
    public static func ctFreezingAirPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_freezing_air_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_freezing_first_derivatives_propagate`.
    public static func ctFreezingFirstDerivativesPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_freezing_first_derivatives_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_freezing_first_derivatives_propagate_f32`.
    public static func ctFreezingFirstDerivativesPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_freezing_first_derivatives_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_enthalpy_propagate`.
    public static func ctFromEnthalpyPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_enthalpy_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_enthalpy_propagate_f32`.
    public static func ctFromEnthalpyPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_enthalpy_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_entropy_propagate`.
    public static func ctFromEntropyPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_entropy_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_entropy_propagate_f32`.
    public static func ctFromEntropyPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_entropy_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_pt_propagate`.
    public static func ctFromPtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_pt_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_pt_propagate_f32`.
    public static func ctFromPtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_pt_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_t_propagate`.
    public static func ctFromTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_from_t_propagate_f32`.
    public static func ctFromTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_from_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_maxdensity_propagate`.
    public static func ctMaxdensityPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_maxdensity_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_ct_maxdensity_propagate_f32`.
    public static func ctMaxdensityPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_ct_maxdensity_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_dilution_coefficient_t_propagate`.
    public static func dilutionCoefficientTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_dilution_coefficient_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_dilution_coefficient_t_propagate_f32`.
    public static func dilutionCoefficientTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_dilution_coefficient_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_dynamic_enthalpy_propagate`.
    public static func dynamicEnthalpyPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_dynamic_enthalpy_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_dynamic_enthalpy_propagate_f32`.
    public static func dynamicEnthalpyPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_dynamic_enthalpy_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_enthalpy_propagate`.
    public static func enthalpyPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_enthalpy_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_enthalpy_propagate_f32`.
    public static func enthalpyPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_enthalpy_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_enthalpy_ice_propagate`.
    public static func enthalpyIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_enthalpy_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_enthalpy_ice_propagate_f32`.
    public static func enthalpyIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_enthalpy_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_enthalpy_t_propagate`.
    public static func enthalpyTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_enthalpy_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_enthalpy_t_propagate_f32`.
    public static func enthalpyTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_enthalpy_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_from_ct_propagate`.
    public static func entropyFromCtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_from_ct_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_from_ct_propagate_f32`.
    public static func entropyFromCtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_from_ct_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_from_pt_propagate`.
    public static func entropyFromPtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_from_pt_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_from_pt_propagate_f32`.
    public static func entropyFromPtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_from_pt_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_ice_propagate`.
    public static func entropyIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_ice_propagate_f32`.
    public static func entropyIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_t_propagate`.
    public static func entropyTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_entropy_t_propagate_f32`.
    public static func entropyTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_entropy_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_frazil_properties_propagate`.
    public static func frazilPropertiesPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_frazil_properties_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_frazil_properties_propagate_f32`.
    public static func frazilPropertiesPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_frazil_properties_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_frazil_properties_potential_propagate`.
    public static func frazilPropertiesPotentialPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_frazil_properties_potential_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_frazil_properties_potential_propagate_f32`.
    public static func frazilPropertiesPotentialPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_frazil_properties_potential_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_frazil_ratios_adiabatic_propagate`.
    public static func frazilRatiosAdiabaticPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_frazil_ratios_adiabatic_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_frazil_ratios_adiabatic_propagate_f32`.
    public static func frazilRatiosAdiabaticPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 3, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_frazil_ratios_adiabatic_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_geostrophic_velocity_propagate`.
    public static func geostrophicVelocityPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 4, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_geostrophic_velocity_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_geostrophic_velocity_propagate_f32`.
    public static func geostrophicVelocityPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 4, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_geostrophic_velocity_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_gibbs_propagate`.
    public static func gibbsPropagate(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_gibbs_propagate(ns, nt, np, v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_gibbs_propagate_f32`.
    public static func gibbsPropagate(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_gibbs_propagate_f32(ns, nt, np, v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_gibbs_ice_propagate`.
    public static func gibbsIcePropagate(_ nt: UInt32, _ np: UInt32, value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_gibbs_ice_propagate(nt, np, v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_gibbs_ice_propagate_f32`.
    public static func gibbsIcePropagate(_ nt: UInt32, _ np: UInt32, value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_gibbs_ice_propagate_f32(nt, np, v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_grav_propagate`.
    public static func gravPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_grav_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_grav_propagate_f32`.
    public static func gravPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_grav_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_helmholtz_energy_ice_propagate`.
    public static func helmholtzEnergyIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_helmholtz_energy_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_helmholtz_energy_ice_propagate_f32`.
    public static func helmholtzEnergyIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_helmholtz_energy_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_internal_energy_propagate`.
    public static func internalEnergyPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_internal_energy_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_internal_energy_propagate_f32`.
    public static func internalEnergyPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_internal_energy_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_internal_energy_ice_propagate`.
    public static func internalEnergyIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_internal_energy_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_internal_energy_ice_propagate_f32`.
    public static func internalEnergyIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_internal_energy_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_internal_energy_t_propagate`.
    public static func internalEnergyTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_internal_energy_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_internal_energy_t_propagate_f32`.
    public static func internalEnergyTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_internal_energy_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_propagate`.
    public static func kappaPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_propagate_f32`.
    public static func kappaPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_const_t_propagate`.
    public static func kappaConstTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_const_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_const_t_propagate_f32`.
    public static func kappaConstTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_const_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_ice_propagate`.
    public static func kappaIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_ice_propagate_f32`.
    public static func kappaIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_t_propagate`.
    public static func kappaTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_t_propagate_f32`.
    public static func kappaTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_t_ice_propagate`.
    public static func kappaTIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_t_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_kappa_t_ice_propagate_f32`.
    public static func kappaTIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_kappa_t_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_latentheat_melting_propagate`.
    public static func latentheatMeltingPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_latentheat_melting_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_latentheat_melting_propagate_f32`.
    public static func latentheatMeltingPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_latentheat_melting_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate`.
    public static func meltingIceEquilibriumSaCtRatioPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate_f32`.
    public static func meltingIceEquilibriumSaCtRatioPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_melting_ice_equilibrium_sa_ct_ratio_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_melting_ice_into_seawater_propagate`.
    public static func meltingIceIntoSeawaterPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 5, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_melting_ice_into_seawater_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_melting_ice_into_seawater_propagate_f32`.
    public static func meltingIceIntoSeawaterPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 5, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_melting_ice_into_seawater_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_melting_ice_sa_ct_ratio_propagate`.
    public static func meltingIceSaCtRatioPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 4, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_melting_ice_sa_ct_ratio_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_melting_ice_sa_ct_ratio_propagate_f32`.
    public static func meltingIceSaCtRatioPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 4, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_melting_ice_sa_ct_ratio_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_n_squared_propagate`.
    public static func nSquaredPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 7, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_n_squared_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_n_squared_propagate_f32`.
    public static func nSquaredPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 7, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_n_squared_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pot_enthalpy_from_pt_propagate`.
    public static func potEnthalpyFromPtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pot_enthalpy_from_pt_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pot_enthalpy_from_pt_propagate_f32`.
    public static func potEnthalpyFromPtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pot_enthalpy_from_pt_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pot_enthalpy_ice_freezing_propagate`.
    public static func potEnthalpyIceFreezingPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pot_enthalpy_ice_freezing_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pot_enthalpy_ice_freezing_propagate_f32`.
    public static func potEnthalpyIceFreezingPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pot_enthalpy_ice_freezing_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pressure_coefficient_ice_propagate`.
    public static func pressureCoefficientIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pressure_coefficient_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pressure_coefficient_ice_propagate_f32`.
    public static func pressureCoefficientIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pressure_coefficient_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pressure_freezing_ct_propagate`.
    public static func pressureFreezingCtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pressure_freezing_ct_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pressure_freezing_ct_propagate_f32`.
    public static func pressureFreezingCtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pressure_freezing_ct_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt0_from_t_propagate`.
    public static func pt0FromTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt0_from_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt0_from_t_propagate_f32`.
    public static func pt0FromTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt0_from_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt0_from_t_ice_propagate`.
    public static func pt0FromTIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt0_from_t_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt0_from_t_ice_propagate_f32`.
    public static func pt0FromTIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt0_from_t_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_first_derivatives_propagate`.
    public static func ptFirstDerivativesPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_first_derivatives_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_first_derivatives_propagate_f32`.
    public static func ptFirstDerivativesPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 2, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_first_derivatives_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_ct_propagate`.
    public static func ptFromCtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_ct_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_ct_propagate_f32`.
    public static func ptFromCtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_ct_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_entropy_propagate`.
    public static func ptFromEntropyPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_entropy_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_entropy_propagate_f32`.
    public static func ptFromEntropyPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_entropy_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_t_propagate`.
    public static func ptFromTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 4, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_t_propagate_f32`.
    public static func ptFromTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 4, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_t_ice_propagate`.
    public static func ptFromTIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_t_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_pt_from_t_ice_propagate_f32`.
    public static func ptFromTIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_pt_from_t_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_rho_propagate`.
    public static func rhoPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_rho_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_rho_propagate_f32`.
    public static func rhoPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_rho_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_rho_ice_propagate`.
    public static func rhoIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_rho_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_rho_ice_propagate_f32`.
    public static func rhoIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_rho_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_rho_t_propagate`.
    public static func rhoTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_rho_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_rho_t_propagate_f32`.
    public static func rhoTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_rho_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_freezing_from_ct_propagate`.
    public static func saFreezingFromCtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_freezing_from_ct_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_freezing_from_ct_propagate_f32`.
    public static func saFreezingFromCtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_freezing_from_ct_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_freezing_from_t_propagate`.
    public static func saFreezingFromTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_freezing_from_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_freezing_from_t_propagate_f32`.
    public static func saFreezingFromTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_freezing_from_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_from_rho_propagate`.
    public static func saFromRhoPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_from_rho_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_from_rho_propagate_f32`.
    public static func saFromRhoPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_from_rho_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_from_sp_propagate`.
    public static func saFromSpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_from_sp_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sa_from_sp_propagate_f32`.
    public static func saFromSpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sa_from_sp_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma0_propagate`.
    public static func sigma0Propagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma0_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma0_propagate_f32`.
    public static func sigma0Propagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma0_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma1_propagate`.
    public static func sigma1Propagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma1_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma1_propagate_f32`.
    public static func sigma1Propagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma1_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma2_propagate`.
    public static func sigma2Propagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma2_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma2_propagate_f32`.
    public static func sigma2Propagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma2_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma3_propagate`.
    public static func sigma3Propagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma3_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma3_propagate_f32`.
    public static func sigma3Propagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma3_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma4_propagate`.
    public static func sigma4Propagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma4_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sigma4_propagate_f32`.
    public static func sigma4Propagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sigma4_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sound_speed_propagate`.
    public static func soundSpeedPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sound_speed_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sound_speed_propagate_f32`.
    public static func soundSpeedPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sound_speed_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sound_speed_ice_propagate`.
    public static func soundSpeedIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sound_speed_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sound_speed_ice_propagate_f32`.
    public static func soundSpeedIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sound_speed_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sound_speed_t_propagate`.
    public static func soundSpeedTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sound_speed_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sound_speed_t_propagate_f32`.
    public static func soundSpeedTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sound_speed_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sp_from_sa_propagate`.
    public static func spFromSaPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sp_from_sa_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sp_from_sa_propagate_f32`.
    public static func spFromSaPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sp_from_sa_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sp_from_sr_propagate`.
    public static func spFromSrPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 1, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sp_from_sr_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sp_from_sr_propagate_f32`.
    public static func spFromSrPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 1, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sp_from_sr_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_propagate`.
    public static func specvolPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_propagate_f32`.
    public static func specvolPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_anom_standard_propagate`.
    public static func specvolAnomStandardPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_anom_standard_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_anom_standard_propagate_f32`.
    public static func specvolAnomStandardPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_anom_standard_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_ice_propagate`.
    public static func specvolIcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_ice_propagate_f32`.
    public static func specvolIcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_t_propagate`.
    public static func specvolTPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_t_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_specvol_t_propagate_f32`.
    public static func specvolTPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_specvol_t_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sr_from_sp_propagate`.
    public static func srFromSpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 1, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sr_from_sp_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_sr_from_sp_propagate_f32`.
    public static func srFromSpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 1, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_sr_from_sp_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_stability_ratio_propagate`.
    public static func stabilityRatioPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 6, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_stability_ratio_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_stability_ratio_propagate_f32`.
    public static func stabilityRatioPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 6, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_stability_ratio_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_propagate`.
    public static func tFreezingPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_propagate_f32`.
    public static func tFreezingPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_air_propagate`.
    public static func tFreezingAirPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_air_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_air_propagate_f32`.
    public static func tFreezingAirPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_air_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_dp_propagate`.
    public static func tFreezingDpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_dp_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_dp_propagate_f32`.
    public static func tFreezingDpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_dp_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_dsa_propagate`.
    public static func tFreezingDsaPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_dsa_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_freezing_dsa_propagate_f32`.
    public static func tFreezingDsaPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_freezing_dsa_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_from_ct_propagate`.
    public static func tFromCtPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_from_ct_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_from_ct_propagate_f32`.
    public static func tFromCtPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 3, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_from_ct_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_from_pt0_ice_propagate`.
    public static func tFromPt0IcePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_from_pt0_ice_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_t_from_pt0_ice_propagate_f32`.
    public static func tFromPt0IcePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 2, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_t_from_pt0_ice_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_turner_angle_propagate`.
    public static func turnerAnglePropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil, gradient: Bool = false) throws -> Propagated<Double> {
        try propagateCall(inputs: 6, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_turner_angle_propagate(v, s, c, ov, os, on, og, d)
        }
    }

    /// Calls `rm_teos10_turner_angle_propagate_f32`.
    public static func turnerAnglePropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil, gradient: Bool = false) throws -> Propagated<Float> {
        try propagateCall(inputs: 6, outputs: 1, value: value, stdDev: stdDev, correlation: correlation, gradient: gradient) { v, s, c, ov, os, on, og, d in
            rm_teos10_turner_angle_propagate_f32(v, s, c, ov, os, on, og, d)
        }
    }

}
