Feature: One C call for a column
  Scenario: a language over the C library
    Given a language over the C library
    When a column of 1000 rows is calculated
    Then the library is called one time, not 1000 times
    # tests/bulk_go_java_csharp.rs: java and C# have one call site of rm_teos10_bulk_call
