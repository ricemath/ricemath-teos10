# Copyright (c) 2026 Kevin J. Rice
"""The scalar functions of the table, made by one factory over the C library."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from pyrmathteos10._errors import check
from pyrmathteos10._native import ERROR_DETAIL, LIB
from pyrmathteos10._table import TABLE

if TYPE_CHECKING:
    from collections.abc import Callable

_ORDER_MAX = 2**32 - 1

DOCS = {
    "sr_from_sp": "Reference Salinity in g/kg from Practical Salinity.",
    "sp_from_sr": "Practical Salinity (dimensionless) from Reference Salinity.",
    "sa_from_sp": "Absolute Salinity in g/kg with a caller-given anomaly.",
    "sp_from_sa": "Practical Salinity (dimensionless) with a caller-given anomaly.",
    "pt_from_t": "Potential temperature in degrees C at a reference pressure in dbar.",
    "pt0_from_t": "Potential temperature in degrees C at zero sea pressure.",
    "rho_t": "In-situ density in kg/m^3.",
    "specvol_t": "Specific volume in m^3/kg.",
    "alpha_wrt_t": "Thermal expansion coefficient in 1/K.",
    "beta_const_t": "Haline contraction coefficient in kg/g.",
    "kappa_t": "Isentropic compressibility in 1/Pa.",
    "kappa_const_t": "Isothermal compressibility in 1/Pa.",
    "sound_speed_t": "Sound speed in m/s.",
    "gibbs": "Gibbs energy in J/kg, derivatives per g/kg, K and Pa.",
    "pot_enthalpy_from_pt": "Potential enthalpy in J/kg from potential temperature.",
    "ct_from_pt": "Conservative Temperature in degrees C from potential temperature.",
    "pt_from_ct": "Potential temperature in degrees C from Conservative Temperature.",
    "ct_from_t": "Conservative Temperature in degrees C from in-situ temperature.",
    "t_from_ct": "In-situ temperature in degrees C from Conservative Temperature.",
    "rho": "Density from Conservative Temperature in kg/m^3.",
    "specvol": "Specific volume from Conservative Temperature in m^3/kg.",
    "alpha": "Thermal expansion with respect to Conservative Temperature in 1/K.",
    "beta": "Haline contraction at fixed Conservative Temperature in kg/g.",
    "sound_speed": "Sound speed from Conservative Temperature in m/s.",
    "sigma0": "Potential density anomaly at zero sea pressure in kg/m^3.",
    "entropy_t": "Specific entropy in J/(kg K).",
    "enthalpy_t": "Specific enthalpy in J/kg.",
    "internal_energy_t": "Specific internal energy in J/kg.",
    "cp_t": "Isobaric heat capacity in J/(kg K).",
    "chem_potential_water_t": "Chemical potential of water in J/g.",
    "chem_potential_relative_t": "Relative chemical potential in J/g.",
    "dilution_coefficient_t": "Dilution coefficient in J/g.",
    "t_freezing_air": "In-situ freezing with air saturation, degrees C; linear approximation.",
    "ct_freezing_air": "Conservative freezing with air, degrees C; linear approximation.",
    "t_freezing": "Air-free freezing temperature in degrees C.",
    "ct_freezing": "Conservative Temperature at air-free freezing in degrees C.",
    "rho_ice": "Ice density in kg/m^3.",
    "n_squared": "Buoyancy frequency squared of two bottles in 1/s^2.",
    "gibbs_ice": "Ice Gibbs energy in J/kg, derivatives per K and Pa.",
    "coriolis": "Coriolis parameter in 1/s from latitude in degrees.",
    "geostrophic_velocity": "Geostrophic velocity in m/s from two streamfunctions.",
    "alpha_on_beta": "Ratio alpha/beta of the CT expansion coefficients in g kg^-1 K^-1.",
    "specvol_anom_standard": "Specific volume anomaly against the standard ocean in m^3/kg.",
    "dynamic_enthalpy": "Dynamic enthalpy in J/kg.",
    "sa_from_rho": "Absolute Salinity in g/kg from in-situ density, CT and pressure.",
    "ct_maxdensity": "Conservative Temperature of maximum density in degrees C.",
    "t_freezing_dsa": "Derivative of the freezing temperature with Absolute Salinity in K kg/g.",
    "t_freezing_dp": "Derivative of the freezing temperature with pressure in K/Pa.",
    "latentheat_melting": "Latent heat of melting of ice in J/kg.",
    "melting_ice_sa_ct_ratio": "SA to CT change ratio in g/kg per K when ice melts.",
    "melting_ice_equilibrium_sa_ct_ratio": "SA to CT ratio at ice equilibrium in g/kg per K.",
    "pot_enthalpy_ice_freezing": "Potential enthalpy of ice at the freezing point in J/kg.",
    "turner_angle": "Turner angle of two bottles in degrees.",
    "stability_ratio": "Stability ratio of two bottles (dimensionless).",
    "enthalpy_ice": "Ice specific enthalpy in J/kg.",
    "entropy_ice": "Ice specific entropy in J/(kg K).",
    "internal_energy_ice": "Ice specific internal energy in J/kg.",
    "cp_ice": "Ice isobaric heat capacity in J/(kg K).",
    "specvol_ice": "Ice specific volume in m^3/kg.",
    "alpha_wrt_t_ice": "Ice thermal expansion coefficient in 1/K.",
    "kappa_t_ice": "Ice isothermal compressibility in 1/Pa.",
    "pt0_from_t_ice": "Potential temperature of ice at zero sea pressure in degrees C.",
    "kappa_ice": "Ice isentropic compressibility in 1/Pa.",
    "sound_speed_ice": "Sound speed in ice in m/s.",
    "adiabatic_lapse_rate_ice": "Adiabatic lapse rate of ice in K/Pa.",
    "pressure_coefficient_ice": "Pressure coefficient of ice in Pa/K.",
    "helmholtz_energy_ice": "Ice Helmholtz energy in J/kg.",
    "chem_potential_water_ice": "Chemical potential of water in ice in J/kg.",
    "pt_from_t_ice": "Potential temperature of ice in degrees C at a reference pressure in dbar.",
    "t_from_pt0_ice": "In-situ temperature of ice in degrees C from potential temperature at zero sea pressure.",
    "sigma1": "Potential density anomaly at 1000 dbar in kg/m^3.",
    "sigma2": "Potential density anomaly at 2000 dbar in kg/m^3.",
    "sigma3": "Potential density anomaly at 3000 dbar in kg/m^3.",
    "sigma4": "Potential density anomaly at 4000 dbar in kg/m^3.",
    "entropy_from_pt": "Specific entropy in J/(kg K) from potential temperature.",
    "entropy_from_ct": "Specific entropy in J/(kg K) from Conservative Temperature.",
    "pt_from_entropy": "Potential temperature in degrees C from specific entropy.",
    "ct_from_entropy": "Conservative Temperature in degrees C from specific entropy.",
    "ct_from_enthalpy": "Conservative Temperature in degrees C from specific enthalpy in J/kg and pressure in dbar.",
}


def check_order(name: str, value: object) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value <= _ORDER_MAX:
        msg = f"{name} must be an int from 0 to {_ORDER_MAX}, got {value!r}"
        raise ValueError(msg)
    return value


def _make(
    entry: tuple[str, tuple[str, ...], tuple[str, ...]],
    *,
    single: bool,
) -> Callable[..., float]:
    name, orders, floats = entry
    c_float = ctypes.c_float if single else ctypes.c_double
    full = f"{name}_f32" if single else name
    native = getattr(LIB, f"rm_teos10_{full}")
    native.argtypes = (
        *([ctypes.c_uint32] * len(orders)),
        *([c_float] * len(floats)),
        ctypes.POINTER(c_float),
        ctypes.POINTER(ERROR_DETAIL),
    )
    native.restype = ctypes.c_int32
    params = [
        inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=int)
        for n in orders
    ] + [
        inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
        for n in floats
    ]
    signature = inspect.Signature(params, return_annotation=float)

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs).arguments
        values = [check_order(n, bound[n]) if n in orders else bound[n] for n in (*orders, *floats)]
        out = c_float()
        detail = ERROR_DETAIL()
        code = native(*values, ctypes.byref(out), ctypes.byref(detail))
        check(code, detail)
        return float(out.value)

    function.__name__ = full
    function.__doc__ = DOCS[name]
    function.__dict__["__signature__"] = signature
    return function


def _build() -> dict[str, Callable[..., float]]:
    made: dict[str, Callable[..., float]] = {}
    for entry in TABLE:
        made[entry[0]] = _make(entry, single=False)
        made[f"{entry[0]}_f32"] = _make(entry, single=True)
    return made


FUNCTIONS = _build()
globals().update(FUNCTIONS)
