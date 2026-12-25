# Copyright (c) 2026 Kevin J. Rice
"""The table of scalar functions: name, order arguments and float arguments, in C order.

It loads no native code, so the pyo3 module and the ctypes layer both use it.
"""

from __future__ import annotations

_T3 = ("sa", "t", "p")
_CT3 = ("sa", "ct", "p")

TABLE: tuple[tuple[str, tuple[str, ...], tuple[str, ...]], ...] = (
    ("sr_from_sp", (), ("sp",)),
    ("sp_from_sr", (), ("sr",)),
    ("sa_from_sp", (), ("sp", "delta_sa")),
    ("sp_from_sa", (), ("sa", "delta_sa")),
    ("pt_from_t", (), ("sa", "t", "p", "p_ref")),
    ("pt0_from_t", (), _T3),
    ("rho_t", (), _T3),
    ("specvol_t", (), _T3),
    ("alpha_wrt_t", (), _T3),
    ("beta_const_t", (), _T3),
    ("kappa_t", (), _T3),
    ("kappa_const_t", (), _T3),
    ("sound_speed_t", (), _T3),
    ("gibbs", ("ns", "nt", "np"), _T3),
    ("pot_enthalpy_from_pt", (), ("sa", "pt")),
    ("ct_from_pt", (), ("sa", "pt")),
    ("pt_from_ct", (), ("sa", "ct")),
    ("ct_from_t", (), _T3),
    ("t_from_ct", (), _CT3),
    ("rho", (), _CT3),
    ("specvol", (), _CT3),
    ("alpha", (), _CT3),
    ("beta", (), _CT3),
    ("sound_speed", (), _CT3),
    ("sigma0", (), ("sa", "ct")),
    ("entropy_t", (), _T3),
    ("enthalpy_t", (), _T3),
    ("internal_energy_t", (), _T3),
    ("cp_t", (), _T3),
    ("chem_potential_water_t", (), _T3),
    ("chem_potential_relative_t", (), _T3),
    ("dilution_coefficient_t", (), _T3),
    ("t_freezing_air", (), ("sa", "p", "saturation_fraction")),
    ("ct_freezing_air", (), ("sa", "p", "saturation_fraction")),
    ("t_freezing", (), ("sa", "p")),
    ("ct_freezing", (), ("sa", "p")),
    ("rho_ice", (), ("t", "p")),
    ("n_squared", (), ("sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav")),
    ("gibbs_ice", ("nt", "np"), ("t", "p")),
    ("alpha_on_beta", (), _CT3),
    ("specvol_anom_standard", (), _CT3),
    ("dynamic_enthalpy", (), _CT3),
    ("sa_from_rho", (), ("rho", "ct", "p")),
    ("ct_maxdensity", (), ("sa", "p")),
    ("t_freezing_dsa", (), ("sa", "p")),
    ("t_freezing_dp", (), ("sa", "p")),
    ("latentheat_melting", (), ("sa", "p")),
    ("melting_ice_sa_ct_ratio", (), ("sa", "ct", "p", "t_ih")),
    ("melting_ice_equilibrium_sa_ct_ratio", (), ("sa", "p")),
    ("pot_enthalpy_ice_freezing", (), ("sa", "p")),
    ("turner_angle", (), ("sa1", "ct1", "p1", "sa2", "ct2", "p2")),
    ("stability_ratio", (), ("sa1", "ct1", "p1", "sa2", "ct2", "p2")),
)
