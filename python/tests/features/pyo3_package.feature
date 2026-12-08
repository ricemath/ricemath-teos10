# Copyright (c) 2026 Kevin J. Rice
# Proved by python/tests/test_bdd_pyo3_package.py (one pytest test per scenario).
Feature: the pyo3 package python/pyo3

  Scenario: workspace excludes the pyo3 package
    Given the root Cargo.toml at the head
    When its [workspace] table is read
    Then exclude contains "python/pyo3" and no other line differs from the base

  Scenario: pyo3 package manifest
    Given python/pyo3/Cargo.toml
    When it is parsed
    Then crate-type is ["cdylib"], pyo3 is pinned with abi3-py311 and extension-module, the crate is a path dependency and the lint tables equal the root lint tables

  Scenario: native module imports
    Given the pyo3 module built in develop mode
    When import pyrmathteos10._native_pyo3 runs
    Then the import succeeds and the module name is pyrmathteos10._native_pyo3

  Scenario: no unsafe and no numpy crate
    Given the python/pyo3 sources
    When they are searched
    Then they contain no unsafe block and no numpy crate dependency
