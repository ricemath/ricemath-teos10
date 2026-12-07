# Copyright (c) 2026 Kevin J. Rice
# Proved by python/tests/test_bdd_pyo3_surface.py (one pytest test per scenario).
Feature: the public functions of the pyo3 module equal those of the ctypes layer

  Scenario: same public names
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each public name of the ctypes layer exists in the pyo3 module

  Scenario: same signatures
    Given each public function
    When inspect.signature is compared between the ctypes layer and the pyo3 module
    Then the parameter names, order, kinds and defaults are equal

  Scenario: f64 and f32 forms
    Given each function that the ctypes layer has in f64 and f32 forms
    When the pyo3 module is read
    Then both forms exist with the same names

  Scenario: same error classes
    Given an invalid input for each function
    When the ctypes function and the pyo3 function are called
    Then both raise the same error class with the same status field

  Scenario: buffer protocol inputs
    Given a slice input as a memoryview, an array.array and a bytes-backed buffer
    When a slice function is called
    Then the pyo3 module reads it through the buffer protocol and returns the same values

  Scenario: buffer edge cases
    Given an empty buffer, a buffer with the wrong item type and a non-contiguous buffer
    When a slice function is called
    Then the pyo3 module raises the same error class as the ctypes layer

  Scenario: stubs match
    Given the .pyi stubs
    When they are compared with the pyo3 module signatures
    Then every public function has a stub with the same parameters and defaults
