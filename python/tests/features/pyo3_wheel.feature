# Copyright (c) 2026 Kevin J. Rice
# Proved by python/tests/test_bdd_pyo3_wheel.py and python/tests/test_replay.py (one pytest test per scenario).
Feature: the maturin wheel of pyrmathteos10 with the pyo3 module

  Scenario: installed wheel uses pyo3
    Given the wheel built from the head and installed in a fresh virtual environment
    When import pyrmathteos10 runs
    Then pyrmathteos10._native_pyo3 is the compiled module in use

  Scenario: fallback to ctypes
    Given an environment where pyrmathteos10._native_pyo3 cannot be imported
    When import pyrmathteos10 runs
    Then the ctypes layer is in use and the public names are the same

  Scenario: replay through pyo3 has equal bits
    Given the installed wheel
    When the fixture replay of python/tests/test_replay.py runs through the pyo3 module
    Then every line passes with equal bits for f64 and f32

  Scenario: maturin wheel contents
    Given python/pyproject.toml
    When it is parsed
    Then the build backend is maturin with bindings "pyo3", module-name "pyrmathteos10._native_pyo3" and abi3, and the built wheel holds the pyo3 module and the ctypes layer

  Scenario: workflow builds without publish
    Given .github/workflows/wheels.yml
    When it is parsed
    Then it builds with maturin-action for the same platforms as before and has no publish step and no secret reference

  Scenario: docs describe pyo3
    Given docs/python.md
    When it is read
    Then it states that the wheel uses the compiled pyo3 module and has a ctypes vs pyo3 call-overhead section
