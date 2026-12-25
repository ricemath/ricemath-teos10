# Copyright (c) 2026 Kevin J. Rice
# Proved by python/tests/test_bdd_python_uncertain.py (one pytest test per scenario).
Feature: uncertain numbers in the Python functions

  Scenario: Plain calls do not change
    Given plain numbers
    When each in-scope Python function runs
    Then the return type, the result bits and the error messages are the same and no package of uncertain numbers is imported

  Scenario: Results agree with the reference
    Given the rows of tests/data/uncertain_reference.tsv for the in-scope functions
    When each Python function runs with uncertain inputs
    Then the value has the bits of the plain result and the std_dev agrees with the reference

  Scenario: Shared input keeps its correlation
    Given one uncertain input used in two calls
    When the results are subtracted
    Then the std_dev is that of the combined derivative and 0 when the two calls are the same

  Scenario: Correlated inputs
    Given two correlated inputs of a type that has a covariance function
    When a Python function runs
    Then the std_dev includes the covariance term

  Scenario: Near a limit or corner
    Given an input within 2 standard deviations of its limit
    When the Python function runs
    Then it returns the full result and gives a NearLimitWarning

  Scenario: Errors name their cause
    Given a std_dev that is negative, infinite or NaN
    When the Python function runs
    Then it raises the error of the binding and the message names std_dev

  Scenario: Unavailable fields and batch arrays
    Given an uncertain number in a batch array
    When the batch call runs
    Then it raises a type error

  Scenario: Stub shows the plain signature first
    Given the type stub
    When it is read
    Then each in-scope function shows its plain signature before the uncertain overload
