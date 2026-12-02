#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Compute the C example's quantities through the Python binding."""

import sys

import ricemath_teos10 as rm

sa = rm.sa_from_sp(35, 0)
sys.stdout.write(f"sa_from_sp: {sa:.15g}\n")
sys.stdout.write(f"rho_t: {rm.rho_t(sa, 10, 1000):.15g}\n")
ct = rm.ct_from_t(sa, 10, 1000)
sys.stdout.write(f"ct_from_t: {ct:.15g}\n")
sys.stdout.write(f"rho: {rm.rho(sa, ct, 1000):.15g}\n")
sys.stdout.write(f"t_freezing: {rm.t_freezing(sa, 1000):.15g}\n")
sys.stdout.write(f"n_squared: {rm.n_squared(sa, 10, 0, sa, 5, 1000, 9.81):.15g}\n")
sys.stdout.write(f"rho_t_f32: {rm.rho_t_f32(sa, 10, 1000):.7g}\n")
try:
    rm.rho_t(-1.0, 10.0, 1000.0)
except rm.InvalidInputError as error:
    sys.stdout.write(
        f"error: code={error.code} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.field}\n",
    )
