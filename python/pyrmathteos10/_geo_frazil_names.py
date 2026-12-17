# Copyright (c) 2026 Kevin J. Rice
"""Names of the geostrophic, dynamic height and frazil functions.

This module loads no C library, so the pyo3 layer can use it.
"""

_BASES = (
    "coriolis",
    "geostrophic_velocity",
    "geo_strf_dyn_height_trapz",
    "geo_strf_montgomery_trapz",
    "frazil_ratios_adiabatic",
    "frazil_properties",
    "frazil_properties_potential",
)

NAMES = tuple(f"{name}{suffix}" for name in _BASES for suffix in ("", "_f32"))
