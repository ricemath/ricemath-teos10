Feature: Ada uncertainty forms cover the C header
  Scenario: every C _u and _propagate function has an Ada form
    Given the C headers in capi/include/ and the Ada sources in ada/src/
    When the coverage test runs (tests/ada_uncertain_coverage.rs, every_c_uncertainty_form_has_an_ada_form)
    Then it passes and each excluded function has a reason (exclusion_reasons_are_real)
  Scenario: removing one form fails the test
    Given a temporary copy of the Ada sources
    When one Measured overload is removed from the copy
    Then the test fails and names the function (removing_one_form_fails_and_names_the_function)
