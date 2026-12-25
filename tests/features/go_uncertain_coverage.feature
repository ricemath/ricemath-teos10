Feature: Go uncertainty forms cover the C header
  Scenario: every C _u and _propagate function has a Go form
    Given the C headers in capi/include/ and the Go sources in go/
    When the coverage test runs (tests/go_uncertain_coverage.rs, every_c_uncertainty_form_has_a_go_form)
    Then it passes and each excluded function has a reason
  Scenario: removing one form fails the test
    Given the coverage test
    When one U or Propagate form is removed from the Go source text
    Then the test fails and names the function (removing_one_form_fails_and_names_the_function)
