# Copyright (c) 2026 Kevin J. Rice
# Proved by python/tests/test_bdd_pyo3_errors.py (one pytest test per scenario).
Feature: the exception classes of the pyo3 module

  Scenario: error classes match
    Given each exception class in python/pyrmathteos10/_errors.py
    When the class with the same name is read from the pyo3 module
    Then it exists with the same base classes, the same fields and the same status number

  Scenario: status maps to the same class
    Given each C status that the ctypes layer maps to an exception
    When the pyo3 module raises the error for the same Rust error
    Then the class and the status field equal the ctypes result
