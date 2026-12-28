// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/*.h.
// A change of a header needs a new run of that tool.
import RiceMathTeos10

func replayPlain(_ name: String, orders: [UInt32], args: [Double]) throws -> [Double]? {
    switch name {
    case "adiabatic_lapse_rate_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.adiabaticLapseRateIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "alpha":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.alpha(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "alpha_on_beta":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.alphaOnBeta(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "alpha_wrt_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.alphaWrtT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "alpha_wrt_t_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.alphaWrtTIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "beta":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.beta(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "beta_const_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.betaConstT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "chem_potential_relative_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.chemPotentialRelativeT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "chem_potential_water_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.chemPotentialWaterIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "chem_potential_water_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.chemPotentialWaterT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "coriolis":
        guard orders.count == 0, args.count == 1 else { return nil }
        let r = try Teos10.coriolis(Double(args[0]))
        return [Double(r)]

    case "cp_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.cpIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "cp_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.cpT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "ct_first_derivatives":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFirstDerivatives(Double(args[0]), Double(args[1]))
        return [Double(r.first), Double(r.second)]

    case "ct_first_derivatives_wrt_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFirstDerivativesWrtT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "ct_freezing":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFreezing(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "ct_freezing_air":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFreezingAir(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "ct_freezing_first_derivatives":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFreezingFirstDerivatives(Double(args[0]), Double(args[1]))
        return [Double(r.first), Double(r.second)]

    case "ct_from_enthalpy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFromEnthalpy(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "ct_from_entropy":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFromEntropy(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "ct_from_pt":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFromPt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "ct_from_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFromT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "ct_maxdensity":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctMaxdensity(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "dilution_coefficient_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.dilutionCoefficientT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "dynamic_enthalpy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.dynamicEnthalpy(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "enthalpy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.enthalpy(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "enthalpy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.enthalpyIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "enthalpy_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.enthalpyT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "entropy_from_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.entropyFromCt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "entropy_from_pt":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.entropyFromPt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "entropy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.entropyIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "entropy_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.entropyT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "frazil_properties":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.frazilProperties(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "frazil_properties_potential":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.frazilPropertiesPotential(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "frazil_ratios_adiabatic":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.frazilRatiosAdiabatic(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "geostrophic_velocity":
        guard orders.count == 0, args.count == 4 else { return nil }
        let r = try Teos10.geostrophicVelocity(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]))
        return [Double(r)]

    case "gibbs":
        guard orders.count == 3, args.count == 3 else { return nil }
        let r = try Teos10.gibbs(orders[0], orders[1], orders[2], Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "gibbs_ice":
        guard orders.count == 2, args.count == 2 else { return nil }
        let r = try Teos10.gibbsIce(orders[0], orders[1], Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "grav":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.grav(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "helmholtz_energy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.helmholtzEnergyIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "internal_energy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.internalEnergy(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "internal_energy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.internalEnergyIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "internal_energy_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.internalEnergyT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "kappa":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.kappa(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "kappa_const_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.kappaConstT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "kappa_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.kappaIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "kappa_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.kappaT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "kappa_t_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.kappaTIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "latentheat_melting":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.latentheatMelting(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "melting_ice_equilibrium_sa_ct_ratio":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.meltingIceEquilibriumSaCtRatio(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "melting_ice_into_seawater":
        guard orders.count == 0, args.count == 5 else { return nil }
        let r = try Teos10.meltingIceIntoSeawater(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]), Double(args[4]))
        return [Double(r.first), Double(r.second)]

    case "melting_ice_sa_ct_ratio":
        guard orders.count == 0, args.count == 4 else { return nil }
        let r = try Teos10.meltingIceSaCtRatio(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]))
        return [Double(r)]

    case "n_squared":
        guard orders.count == 0, args.count == 7 else { return nil }
        let r = try Teos10.nSquared(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]), Double(args[4]), Double(args[5]), Double(args[6]))
        return [Double(r)]

    case "pot_enthalpy_from_pt":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.potEnthalpyFromPt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pot_enthalpy_ice_freezing":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.potEnthalpyIceFreezing(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pressure_coefficient_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.pressureCoefficientIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pressure_freezing_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.pressureFreezingCt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pt0_from_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.pt0FromT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "pt0_from_t_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.pt0FromTIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pt_first_derivatives":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ptFirstDerivatives(Double(args[0]), Double(args[1]))
        return [Double(r.first), Double(r.second)]

    case "pt_from_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ptFromCt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pt_from_entropy":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ptFromEntropy(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "pt_from_t":
        guard orders.count == 0, args.count == 4 else { return nil }
        let r = try Teos10.ptFromT(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]))
        return [Double(r)]

    case "pt_from_t_ice":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ptFromTIce(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "rho":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.rho(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "rho_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.rhoIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "rho_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.rhoT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "sa_freezing_from_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.saFreezingFromCt(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sa_freezing_from_t":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.saFreezingFromT(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sa_from_rho":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.saFromRho(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "sa_from_sp":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.saFromSp(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sigma0":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma0(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sigma1":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma1(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sigma2":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma2(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sigma3":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma3(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sigma4":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma4(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sound_speed":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.soundSpeed(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "sound_speed_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.soundSpeedIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sound_speed_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.soundSpeedT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "sp_from_sa":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.spFromSa(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "sp_from_sr":
        guard orders.count == 0, args.count == 1 else { return nil }
        let r = try Teos10.spFromSr(Double(args[0]))
        return [Double(r)]

    case "specvol":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.specvol(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "specvol_anom_standard":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.specvolAnomStandard(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "specvol_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.specvolIce(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "specvol_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.specvolT(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "sr_from_sp":
        guard orders.count == 0, args.count == 1 else { return nil }
        let r = try Teos10.srFromSp(Double(args[0]))
        return [Double(r)]

    case "stability_ratio":
        guard orders.count == 0, args.count == 6 else { return nil }
        let r = try Teos10.stabilityRatio(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]), Double(args[4]), Double(args[5]))
        return [Double(r)]

    case "t_freezing":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFreezing(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "t_freezing_air":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.tFreezingAir(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "t_freezing_dp":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFreezingDp(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "t_freezing_dsa":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFreezingDsa(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "t_from_ct":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.tFromCt(Double(args[0]), Double(args[1]), Double(args[2]))
        return [Double(r)]

    case "t_from_pt0_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFromPt0Ice(Double(args[0]), Double(args[1]))
        return [Double(r)]

    case "turner_angle":
        guard orders.count == 0, args.count == 6 else { return nil }
        let r = try Teos10.turnerAngle(Double(args[0]), Double(args[1]), Double(args[2]), Double(args[3]), Double(args[4]), Double(args[5]))
        return [Double(r)]

    default:
        return nil
    }
}

func replayPlainF32(_ name: String, orders: [UInt32], args: [Double]) throws -> [Double]? {
    switch name {
    case "adiabatic_lapse_rate_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.adiabaticLapseRateIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "alpha":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.alpha(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "alpha_on_beta":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.alphaOnBeta(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "alpha_wrt_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.alphaWrtT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "alpha_wrt_t_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.alphaWrtTIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "beta":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.beta(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "beta_const_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.betaConstT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "chem_potential_relative_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.chemPotentialRelativeT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "chem_potential_water_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.chemPotentialWaterIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "chem_potential_water_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.chemPotentialWaterT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "coriolis":
        guard orders.count == 0, args.count == 1 else { return nil }
        let r = try Teos10.coriolis(Float(args[0]))
        return [Double(r)]

    case "cp_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.cpIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "cp_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.cpT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "ct_first_derivatives":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFirstDerivatives(Float(args[0]), Float(args[1]))
        return [Double(r.first), Double(r.second)]

    case "ct_first_derivatives_wrt_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFirstDerivativesWrtT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "ct_freezing":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFreezing(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "ct_freezing_air":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFreezingAir(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "ct_freezing_first_derivatives":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFreezingFirstDerivatives(Float(args[0]), Float(args[1]))
        return [Double(r.first), Double(r.second)]

    case "ct_from_enthalpy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFromEnthalpy(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "ct_from_entropy":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFromEntropy(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "ct_from_pt":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctFromPt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "ct_from_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ctFromT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "ct_maxdensity":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ctMaxdensity(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "dilution_coefficient_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.dilutionCoefficientT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "dynamic_enthalpy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.dynamicEnthalpy(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "enthalpy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.enthalpy(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "enthalpy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.enthalpyIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "enthalpy_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.enthalpyT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "entropy_from_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.entropyFromCt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "entropy_from_pt":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.entropyFromPt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "entropy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.entropyIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "entropy_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.entropyT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "frazil_properties":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.frazilProperties(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "frazil_properties_potential":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.frazilPropertiesPotential(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "frazil_ratios_adiabatic":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.frazilRatiosAdiabatic(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r.first), Double(r.second), Double(r.third)]

    case "geostrophic_velocity":
        guard orders.count == 0, args.count == 4 else { return nil }
        let r = try Teos10.geostrophicVelocity(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]))
        return [Double(r)]

    case "gibbs":
        guard orders.count == 3, args.count == 3 else { return nil }
        let r = try Teos10.gibbs(orders[0], orders[1], orders[2], Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "gibbs_ice":
        guard orders.count == 2, args.count == 2 else { return nil }
        let r = try Teos10.gibbsIce(orders[0], orders[1], Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "grav":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.grav(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "helmholtz_energy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.helmholtzEnergyIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "internal_energy":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.internalEnergy(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "internal_energy_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.internalEnergyIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "internal_energy_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.internalEnergyT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "kappa":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.kappa(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "kappa_const_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.kappaConstT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "kappa_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.kappaIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "kappa_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.kappaT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "kappa_t_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.kappaTIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "latentheat_melting":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.latentheatMelting(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "melting_ice_equilibrium_sa_ct_ratio":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.meltingIceEquilibriumSaCtRatio(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "melting_ice_into_seawater":
        guard orders.count == 0, args.count == 5 else { return nil }
        let r = try Teos10.meltingIceIntoSeawater(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]), Float(args[4]))
        return [Double(r.first), Double(r.second)]

    case "melting_ice_sa_ct_ratio":
        guard orders.count == 0, args.count == 4 else { return nil }
        let r = try Teos10.meltingIceSaCtRatio(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]))
        return [Double(r)]

    case "n_squared":
        guard orders.count == 0, args.count == 7 else { return nil }
        let r = try Teos10.nSquared(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]), Float(args[4]), Float(args[5]), Float(args[6]))
        return [Double(r)]

    case "pot_enthalpy_from_pt":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.potEnthalpyFromPt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pot_enthalpy_ice_freezing":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.potEnthalpyIceFreezing(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pressure_coefficient_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.pressureCoefficientIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pressure_freezing_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.pressureFreezingCt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pt0_from_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.pt0FromT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "pt0_from_t_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.pt0FromTIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pt_first_derivatives":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ptFirstDerivatives(Float(args[0]), Float(args[1]))
        return [Double(r.first), Double(r.second)]

    case "pt_from_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ptFromCt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pt_from_entropy":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.ptFromEntropy(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "pt_from_t":
        guard orders.count == 0, args.count == 4 else { return nil }
        let r = try Teos10.ptFromT(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]))
        return [Double(r)]

    case "pt_from_t_ice":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.ptFromTIce(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "rho":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.rho(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "rho_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.rhoIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "rho_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.rhoT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "sa_freezing_from_ct":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.saFreezingFromCt(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sa_freezing_from_t":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.saFreezingFromT(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sa_from_rho":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.saFromRho(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "sa_from_sp":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.saFromSp(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sigma0":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma0(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sigma1":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma1(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sigma2":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma2(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sigma3":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma3(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sigma4":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.sigma4(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sound_speed":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.soundSpeed(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "sound_speed_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.soundSpeedIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sound_speed_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.soundSpeedT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "sp_from_sa":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.spFromSa(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "sp_from_sr":
        guard orders.count == 0, args.count == 1 else { return nil }
        let r = try Teos10.spFromSr(Float(args[0]))
        return [Double(r)]

    case "specvol":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.specvol(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "specvol_anom_standard":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.specvolAnomStandard(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "specvol_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.specvolIce(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "specvol_t":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.specvolT(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "sr_from_sp":
        guard orders.count == 0, args.count == 1 else { return nil }
        let r = try Teos10.srFromSp(Float(args[0]))
        return [Double(r)]

    case "stability_ratio":
        guard orders.count == 0, args.count == 6 else { return nil }
        let r = try Teos10.stabilityRatio(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]), Float(args[4]), Float(args[5]))
        return [Double(r)]

    case "t_freezing":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFreezing(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "t_freezing_air":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.tFreezingAir(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "t_freezing_dp":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFreezingDp(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "t_freezing_dsa":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFreezingDsa(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "t_from_ct":
        guard orders.count == 0, args.count == 3 else { return nil }
        let r = try Teos10.tFromCt(Float(args[0]), Float(args[1]), Float(args[2]))
        return [Double(r)]

    case "t_from_pt0_ice":
        guard orders.count == 0, args.count == 2 else { return nil }
        let r = try Teos10.tFromPt0Ice(Float(args[0]), Float(args[1]))
        return [Double(r)]

    case "turner_angle":
        guard orders.count == 0, args.count == 6 else { return nil }
        let r = try Teos10.turnerAngle(Float(args[0]), Float(args[1]), Float(args[2]), Float(args[3]), Float(args[4]), Float(args[5]))
        return [Double(r)]

    default:
        return nil
    }
}

func replayPropagate(_ name: String, orders: [UInt32], value: [Double], stdDev: [Double]) throws -> Propagated<Double>? {
    switch name {
    case "adiabatic_lapse_rate_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.adiabaticLapseRateIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "alpha":
        guard orders.count == 0 else { return nil }
        return try Teos10.alphaPropagate(value: value, stdDev: stdDev, gradient: true)
    case "alpha_on_beta":
        guard orders.count == 0 else { return nil }
        return try Teos10.alphaOnBetaPropagate(value: value, stdDev: stdDev, gradient: true)
    case "alpha_wrt_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.alphaWrtTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "alpha_wrt_t_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.alphaWrtTIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "beta":
        guard orders.count == 0 else { return nil }
        return try Teos10.betaPropagate(value: value, stdDev: stdDev, gradient: true)
    case "beta_const_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.betaConstTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "chem_potential_relative_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.chemPotentialRelativeTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "chem_potential_water_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.chemPotentialWaterIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "chem_potential_water_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.chemPotentialWaterTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "coriolis":
        guard orders.count == 0 else { return nil }
        return try Teos10.coriolisPropagate(value: value, stdDev: stdDev, gradient: true)
    case "cp_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.cpIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "cp_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.cpTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_first_derivatives":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFirstDerivativesPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_first_derivatives_wrt_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFirstDerivativesWrtTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_freezing":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFreezingPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_freezing_air":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFreezingAirPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_freezing_first_derivatives":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFreezingFirstDerivativesPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_from_enthalpy":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFromEnthalpyPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_from_entropy":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFromEntropyPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_from_pt":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFromPtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_from_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctFromTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "ct_maxdensity":
        guard orders.count == 0 else { return nil }
        return try Teos10.ctMaxdensityPropagate(value: value, stdDev: stdDev, gradient: true)
    case "dilution_coefficient_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.dilutionCoefficientTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "dynamic_enthalpy":
        guard orders.count == 0 else { return nil }
        return try Teos10.dynamicEnthalpyPropagate(value: value, stdDev: stdDev, gradient: true)
    case "enthalpy":
        guard orders.count == 0 else { return nil }
        return try Teos10.enthalpyPropagate(value: value, stdDev: stdDev, gradient: true)
    case "enthalpy_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.enthalpyIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "enthalpy_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.enthalpyTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "entropy_from_ct":
        guard orders.count == 0 else { return nil }
        return try Teos10.entropyFromCtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "entropy_from_pt":
        guard orders.count == 0 else { return nil }
        return try Teos10.entropyFromPtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "entropy_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.entropyIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "entropy_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.entropyTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "frazil_properties":
        guard orders.count == 0 else { return nil }
        return try Teos10.frazilPropertiesPropagate(value: value, stdDev: stdDev, gradient: true)
    case "frazil_properties_potential":
        guard orders.count == 0 else { return nil }
        return try Teos10.frazilPropertiesPotentialPropagate(value: value, stdDev: stdDev, gradient: true)
    case "frazil_ratios_adiabatic":
        guard orders.count == 0 else { return nil }
        return try Teos10.frazilRatiosAdiabaticPropagate(value: value, stdDev: stdDev, gradient: true)
    case "geostrophic_velocity":
        guard orders.count == 0 else { return nil }
        return try Teos10.geostrophicVelocityPropagate(value: value, stdDev: stdDev, gradient: true)
    case "gibbs":
        guard orders.count == 3 else { return nil }
        return try Teos10.gibbsPropagate(orders[0], orders[1], orders[2], value: value, stdDev: stdDev, gradient: true)
    case "gibbs_ice":
        guard orders.count == 2 else { return nil }
        return try Teos10.gibbsIcePropagate(orders[0], orders[1], value: value, stdDev: stdDev, gradient: true)
    case "grav":
        guard orders.count == 0 else { return nil }
        return try Teos10.gravPropagate(value: value, stdDev: stdDev, gradient: true)
    case "helmholtz_energy_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.helmholtzEnergyIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "internal_energy":
        guard orders.count == 0 else { return nil }
        return try Teos10.internalEnergyPropagate(value: value, stdDev: stdDev, gradient: true)
    case "internal_energy_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.internalEnergyIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "internal_energy_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.internalEnergyTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "kappa":
        guard orders.count == 0 else { return nil }
        return try Teos10.kappaPropagate(value: value, stdDev: stdDev, gradient: true)
    case "kappa_const_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.kappaConstTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "kappa_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.kappaIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "kappa_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.kappaTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "kappa_t_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.kappaTIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "latentheat_melting":
        guard orders.count == 0 else { return nil }
        return try Teos10.latentheatMeltingPropagate(value: value, stdDev: stdDev, gradient: true)
    case "melting_ice_equilibrium_sa_ct_ratio":
        guard orders.count == 0 else { return nil }
        return try Teos10.meltingIceEquilibriumSaCtRatioPropagate(value: value, stdDev: stdDev, gradient: true)
    case "melting_ice_into_seawater":
        guard orders.count == 0 else { return nil }
        return try Teos10.meltingIceIntoSeawaterPropagate(value: value, stdDev: stdDev, gradient: true)
    case "melting_ice_sa_ct_ratio":
        guard orders.count == 0 else { return nil }
        return try Teos10.meltingIceSaCtRatioPropagate(value: value, stdDev: stdDev, gradient: true)
    case "n_squared":
        guard orders.count == 0 else { return nil }
        return try Teos10.nSquaredPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pot_enthalpy_from_pt":
        guard orders.count == 0 else { return nil }
        return try Teos10.potEnthalpyFromPtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pot_enthalpy_ice_freezing":
        guard orders.count == 0 else { return nil }
        return try Teos10.potEnthalpyIceFreezingPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pressure_coefficient_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.pressureCoefficientIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "pressure_freezing_ct":
        guard orders.count == 0 else { return nil }
        return try Teos10.pressureFreezingCtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt0_from_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.pt0FromTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt0_from_t_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.pt0FromTIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt_first_derivatives":
        guard orders.count == 0 else { return nil }
        return try Teos10.ptFirstDerivativesPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt_from_ct":
        guard orders.count == 0 else { return nil }
        return try Teos10.ptFromCtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt_from_entropy":
        guard orders.count == 0 else { return nil }
        return try Teos10.ptFromEntropyPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt_from_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.ptFromTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "pt_from_t_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.ptFromTIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "rho":
        guard orders.count == 0 else { return nil }
        return try Teos10.rhoPropagate(value: value, stdDev: stdDev, gradient: true)
    case "rho_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.rhoIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "rho_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.rhoTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sa_freezing_from_ct":
        guard orders.count == 0 else { return nil }
        return try Teos10.saFreezingFromCtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sa_freezing_from_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.saFreezingFromTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sa_from_rho":
        guard orders.count == 0 else { return nil }
        return try Teos10.saFromRhoPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sa_from_sp":
        guard orders.count == 0 else { return nil }
        return try Teos10.saFromSpPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sigma0":
        guard orders.count == 0 else { return nil }
        return try Teos10.sigma0Propagate(value: value, stdDev: stdDev, gradient: true)
    case "sigma1":
        guard orders.count == 0 else { return nil }
        return try Teos10.sigma1Propagate(value: value, stdDev: stdDev, gradient: true)
    case "sigma2":
        guard orders.count == 0 else { return nil }
        return try Teos10.sigma2Propagate(value: value, stdDev: stdDev, gradient: true)
    case "sigma3":
        guard orders.count == 0 else { return nil }
        return try Teos10.sigma3Propagate(value: value, stdDev: stdDev, gradient: true)
    case "sigma4":
        guard orders.count == 0 else { return nil }
        return try Teos10.sigma4Propagate(value: value, stdDev: stdDev, gradient: true)
    case "sound_speed":
        guard orders.count == 0 else { return nil }
        return try Teos10.soundSpeedPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sound_speed_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.soundSpeedIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "sound_speed_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.soundSpeedTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sp_from_sa":
        guard orders.count == 0 else { return nil }
        return try Teos10.spFromSaPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sp_from_sr":
        guard orders.count == 0 else { return nil }
        return try Teos10.spFromSrPropagate(value: value, stdDev: stdDev, gradient: true)
    case "specvol":
        guard orders.count == 0 else { return nil }
        return try Teos10.specvolPropagate(value: value, stdDev: stdDev, gradient: true)
    case "specvol_anom_standard":
        guard orders.count == 0 else { return nil }
        return try Teos10.specvolAnomStandardPropagate(value: value, stdDev: stdDev, gradient: true)
    case "specvol_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.specvolIcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "specvol_t":
        guard orders.count == 0 else { return nil }
        return try Teos10.specvolTPropagate(value: value, stdDev: stdDev, gradient: true)
    case "sr_from_sp":
        guard orders.count == 0 else { return nil }
        return try Teos10.srFromSpPropagate(value: value, stdDev: stdDev, gradient: true)
    case "stability_ratio":
        guard orders.count == 0 else { return nil }
        return try Teos10.stabilityRatioPropagate(value: value, stdDev: stdDev, gradient: true)
    case "t_freezing":
        guard orders.count == 0 else { return nil }
        return try Teos10.tFreezingPropagate(value: value, stdDev: stdDev, gradient: true)
    case "t_freezing_air":
        guard orders.count == 0 else { return nil }
        return try Teos10.tFreezingAirPropagate(value: value, stdDev: stdDev, gradient: true)
    case "t_freezing_dp":
        guard orders.count == 0 else { return nil }
        return try Teos10.tFreezingDpPropagate(value: value, stdDev: stdDev, gradient: true)
    case "t_freezing_dsa":
        guard orders.count == 0 else { return nil }
        return try Teos10.tFreezingDsaPropagate(value: value, stdDev: stdDev, gradient: true)
    case "t_from_ct":
        guard orders.count == 0 else { return nil }
        return try Teos10.tFromCtPropagate(value: value, stdDev: stdDev, gradient: true)
    case "t_from_pt0_ice":
        guard orders.count == 0 else { return nil }
        return try Teos10.tFromPt0IcePropagate(value: value, stdDev: stdDev, gradient: true)
    case "turner_angle":
        guard orders.count == 0 else { return nil }
        return try Teos10.turnerAnglePropagate(value: value, stdDev: stdDev, gradient: true)
    default:
        return nil
    }
}
