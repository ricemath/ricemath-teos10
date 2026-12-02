# Copyright (c) 2026 Kevin J. Rice
"""The scalar functions of the table, made by one factory over the C library."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from ricemath_teos10._errors import check
from ricemath_teos10._native import ERROR_DETAIL, LIB

if TYPE_CHECKING:
    from collections.abc import Callable

_ORDER_MAX = 2**32 - 1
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
    ("t_freezing", (), ("sa", "p")),
    ("ct_freezing", (), ("sa", "p")),
    ("rho_ice", (), ("t", "p")),
    ("n_squared", (), ("sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav")),
    ("gibbs_ice", ("nt", "np"), ("t", "p")),
)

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
    "t_freezing": "Air-free freezing temperature in degrees C.",
    "ct_freezing": "Conservative Temperature at air-free freezing in degrees C.",
    "rho_ice": "Ice density in kg/m^3.",
    "n_squared": "Buoyancy frequency squared of two bottles in 1/s^2.",
    "gibbs_ice": "Ice Gibbs energy in J/kg, derivatives per K and Pa.",
}


def _check_order(name: str, value: object) -> int:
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
        values = [
            _check_order(n, bound[n]) if n in orders else bound[n] for n in (*orders, *floats)
        ]
        out = c_float()
        detail = ERROR_DETAIL()
        code = native(*values, ctypes.byref(out), ctypes.byref(detail))
        check(code, detail)
        return float(out.value)

    function.__name__ = function.__qualname__ = full
    function.__doc__ = DOCS[name]
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


def _build() -> dict[str, Callable[..., float]]:
    made: dict[str, Callable[..., float]] = {}
    for entry in TABLE:
        made[entry[0]] = _make(entry, single=False)
        made[f"{entry[0]}_f32"] = _make(entry, single=True)
    return made


FUNCTIONS = _build()
globals().update(FUNCTIONS)
